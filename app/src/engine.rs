//! The player: one thread that owns the queue, the decoder and the output device.

use crate::{
    decode::Decoder,
    dsp::{soft_limit, Equalizer, Frame, Resampler, Stretcher, BANDS},
    queue::{Queue, Repeat},
};
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    ErrorKind, FromSample, SampleFormat, SizedSample,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

/// Audio decoded ahead. With a window open it is short, so the equalizer and speed react at
/// once. Without one it is long, so the processor can sleep through most of the song.
const AHEAD_OPEN: f64 = 0.3;
const AHEAD_HIDDEN: f64 = 2.0;
/// How often the position is reported.
const TICK: f64 = 1.0;

#[derive(Clone, Debug)]
pub struct QueueSong {
    pub id: String,
    pub path: PathBuf,
    /// ReplayGain in dB, if the file has one.
    pub gain: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EqSettings {
    pub enabled: bool,
    pub bands: [f32; BANDS],
}

impl Default for EqSettings {
    fn default() -> Self {
        Self { enabled: false, bands: [0.0; BANDS] }
    }
}

pub enum Cmd {
    Load { songs: Vec<QueueSong>, start: usize, position: f64, play: bool },
    Append(Vec<QueueSong>),
    PlayNext(Vec<QueueSong>),
    Remove(u64),
    Move(u64, usize),
    Jump(u64),
    Clear,
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Seek(f64),
    Volume(f32),
    Speed(f32),
    Repeat(Repeat),
    Shuffle(bool),
    Eq(EqSettings),
    ReplayGain(bool),
    /// Whether anything on screen shows the player.
    Visible(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct QueueItem {
    pub uid: u64,
    pub song_id: String,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerState {
    /// Shared, because long queues are sent around with every change.
    pub queue: Arc<Vec<QueueItem>>,
    pub index: usize,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub speed: f32,
    pub repeat: Repeat,
    pub shuffle: bool,
}

impl PlayerState {
    pub fn song_id(&self) -> Option<&str> {
        self.queue.get(self.index).map(|q| q.song_id.as_str())
    }
}

pub enum Event {
    State(PlayerState),
    Position(f64),
    /// A song began playing.
    Started(String),
    /// Heard for 30 s or half its length, which is what counts as a play.
    Played(String),
    Error { song_id: Option<String>, message: String },
}

#[derive(Clone)]
pub struct Engine {
    orders: Sender<Cmd>,
    shared: Arc<Shared>,
}

impl Engine {
    pub fn spawn(on_event: impl FnMut(Event) + Send + 'static) -> Self {
        let (orders, rx) = mpsc::channel();
        let shared = Arc::new(Shared::new());
        let own = shared.clone();
        std::thread::Builder::new()
            .name("audio-engine".into())
            .spawn(move || Player::new(Box::new(on_event), own).run(rx))
            .expect("cannot start audio thread");
        Self { orders, shared }
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.orders.send(cmd);
    }

    /// Copies what is about to be heard, mixed to one channel, and returns its sample rate.
    /// Quick, because the sound card waits meanwhile.
    pub fn listen(&self, into: &mut [f32]) -> u32 {
        into.fill(0.0);
        if self.shared.playing.load(Relaxed) {
            let ring = self.shared.ring.lock().unwrap();
            for (to, f) in into.iter_mut().zip(ring.iter()) {
                *to = (f[0] + f[1]) * 0.5;
            }
        }
        self.shared.rate.load(Relaxed)
    }
}

// ---------------------------------------------------------------- output device

struct Shared {
    ring: Mutex<VecDeque<Frame>>,
    playing: AtomicBool,
    volume: AtomicU32,
    lost: AtomicBool,
    rate: AtomicU32,
}

impl Shared {
    fn new() -> Self {
        Self {
            ring: Mutex::new(VecDeque::new()),
            playing: AtomicBool::new(false),
            volume: AtomicU32::new(1f32.to_bits()),
            lost: AtomicBool::new(false),
            rate: AtomicU32::new(48000),
        }
    }
}

struct Output {
    stream: cpal::Stream,
    rate: u32,
    running: bool,
}

impl Output {
    fn open(shared: &Arc<Shared>) -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No audio output device found")?;
        let cfg = device.default_output_config().map_err(|e| e.to_string())?;
        let rate = cfg.sample_rate();
        let fmt = cfg.sample_format();
        shared.lost.store(false, Relaxed);
        shared.rate.store(rate, Relaxed);
        let stream = match fmt {
            SampleFormat::F32 => Self::build::<f32>(&device, cfg.into(), shared),
            SampleFormat::I16 => Self::build::<i16>(&device, cfg.into(), shared),
            SampleFormat::I32 => Self::build::<i32>(&device, cfg.into(), shared),
            SampleFormat::U16 => Self::build::<u16>(&device, cfg.into(), shared),
            f => return Err(format!("Unsupported output format {f}")),
        }
        .map_err(|e| e.to_string())?;
        Ok(Self { stream, rate, running: false })
    }

    fn build<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        cfg: cpal::StreamConfig,
        shared: &Arc<Shared>,
    ) -> Result<cpal::Stream, cpal::Error> {
        let channels = cfg.channels as usize;
        // Ramp every gain change over ~10 ms; jumps are audible as clicks.
        let step = 100.0 / cfg.sample_rate as f32;
        let (data, errs) = (shared.clone(), shared.clone());
        let mut gain = 0.0f32;
        device.build_output_stream(
            cfg,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                let target = if data.playing.load(Relaxed) {
                    f32::from_bits(data.volume.load(Relaxed))
                } else {
                    0.0
                };
                let mut ring = data.ring.lock().unwrap();
                for frame in out.chunks_mut(channels) {
                    gain += (target - gain).clamp(-step, step);
                    let paused = gain == 0.0 && !data.playing.load(Relaxed);
                    let f = if paused { None } else { ring.pop_front() }.unwrap_or([0.0; 2]);
                    let f = [soft_limit(f[0]) * gain, soft_limit(f[1]) * gain];
                    if channels == 1 {
                        frame[0] = T::from_sample((f[0] + f[1]) * 0.5);
                    } else {
                        for (i, s) in frame.iter_mut().enumerate() {
                            *s = T::from_sample(f.get(i).copied().unwrap_or(0.0));
                        }
                    }
                }
            },
            move |e| match e.kind() {
                ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied => {
                    log::debug!("audio: {e}")
                }
                _ => {
                    log::warn!("audio output lost: {e}");
                    errs.lost.store(true, Relaxed);
                }
            },
            None,
        )
    }

    fn set_running(&mut self, on: bool) {
        if on != self.running {
            let _ = if on { self.stream.play() } else { self.stream.pause() };
            self.running = on;
        }
    }
}

// ---------------------------------------------------------------- one playing file

struct Track {
    decoder: Decoder,
    rate: u32,
    stretch: Stretcher,
    resample: Resampler,
    eq: Equalizer,
    /// Media time at the point the decoder has reached.
    decoded: f64,
    ended: bool,
    gain: f32,
}

impl Track {
    fn open(song: &QueueSong, out_rate: u32, at: f64) -> Result<Self, String> {
        let mut decoder = Decoder::open(&song.path)?;
        let mut decoded = 0.0;
        if at > 0.0 && decoder.seek(at).is_ok() {
            decoded = at;
        }
        let rate = decoder.rate;
        Ok(Self {
            decoder,
            rate,
            stretch: Stretcher::new(rate),
            resample: Resampler::new(rate, out_rate),
            eq: Equalizer::new(out_rate),
            decoded,
            ended: false,
            gain: 1.0,
        })
    }

    /// Decodes one block and returns it ready for the output.
    fn render(&mut self, speed: f32, out_rate: u32) -> Vec<Frame> {
        let (mut raw, mut stretched, mut out) = (Vec::new(), Vec::new(), Vec::new());
        if self.decoder.next(&mut raw) {
            if self.decoder.rate != self.rate {
                self.rate = self.decoder.rate;
                self.stretch = Stretcher::new(self.rate);
                self.resample = Resampler::new(self.rate, out_rate);
            }
            self.decoded += raw.len() as f64 / self.rate as f64;
            self.stretch.process(&raw, speed, &mut stretched);
            self.resample.process(&stretched, &mut out);
        } else {
            self.ended = true;
            self.stretch.flush(&mut stretched);
            self.resample.process(&stretched, &mut out);
            self.resample.flush(&mut out);
        }
        self.eq.process(&mut out);
        for f in &mut out {
            f[0] *= self.gain;
            f[1] *= self.gain;
        }
        out
    }
}

// ---------------------------------------------------------------- player thread

struct Player {
    on_event: Box<dyn FnMut(Event) + Send>,
    queue: Queue<QueueSong>,
    /// What `queue` looked like when it last changed.
    listed: Arc<Vec<QueueItem>>,
    relist: bool,
    visible: bool,
    track: Option<Track>,
    output: Option<Output>,
    shared: Arc<Shared>,
    playing: bool,
    /// Position to resume from when the track is not open yet.
    resume_at: f64,
    speed: f32,
    eq: EqSettings,
    replay_gain: bool,
    heard: f64,
    counted: bool,
    last_tick: Instant,
    paused_at: Instant,
}

impl Player {
    fn new(on_event: Box<dyn FnMut(Event) + Send>, shared: Arc<Shared>) -> Self {
        Self {
            on_event,
            queue: Queue::default(),
            listed: Default::default(),
            relist: false,
            visible: true,
            track: None,
            output: None,
            shared,
            playing: false,
            resume_at: 0.0,
            speed: 1.0,
            eq: EqSettings::default(),
            replay_gain: false,
            heard: 0.0,
            counted: false,
            last_tick: Instant::now(),
            paused_at: Instant::now(),
        }
    }

    fn run(mut self, rx: Receiver<Cmd>) {
        loop {
            let first = match self.nap() {
                Some(wait) => match rx.recv_timeout(wait) {
                    Ok(cmd) => Some(cmd),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                },
                None => match rx.recv() {
                    Ok(cmd) => Some(cmd),
                    Err(_) => return,
                },
            };
            if let Some(cmd) = first {
                self.handle(cmd);
                while let Ok(cmd) = rx.try_recv() {
                    self.handle(cmd);
                }
                self.emit_state();
            }
            self.step();
        }
    }

    /// How long nothing needs doing. `None` means until the next command.
    fn nap(&self) -> Option<Duration> {
        if !self.playing {
            let running = self.output.as_ref().is_some_and(|o| o.running);
            return running.then_some(Duration::from_millis(600));
        }
        let rate = self.output.as_ref().map_or(48000, |o| o.rate);
        let left = self.shared.ring.lock().unwrap().len() as f64 / rate as f64;
        // At the end of a song wake up exactly when it runs out, so the next one follows.
        let ended = self.track.as_ref().is_none_or(|t| t.ended);
        let refill = if ended { left } else { left * 0.6 };
        let tick = TICK - self.last_tick.elapsed().as_secs_f64();
        let secs = if self.visible { refill.min(tick) } else { refill };
        Some(Duration::from_secs_f64(secs.clamp(0.005, 2.0)))
    }

    fn handle(&mut self, cmd: Cmd) {
        self.relist |= matches!(
            cmd,
            Cmd::Load { .. } | Cmd::Append(_) | Cmd::PlayNext(_) | Cmd::Remove(_) | Cmd::Move(..)
                | Cmd::Clear | Cmd::Shuffle(_)
        );
        match cmd {
            Cmd::Load { songs, start, position, play } => {
                self.queue.set(songs, start);
                self.begin(position, play);
            }
            Cmd::Append(songs) => self.queue.append(songs),
            Cmd::PlayNext(songs) => self.queue.play_next(songs),
            Cmd::Remove(uid) => {
                if self.queue.remove(uid) {
                    let play = self.playing;
                    self.begin(0.0, play);
                }
            }
            Cmd::Move(uid, to) => self.queue.move_to(uid, to),
            Cmd::Jump(uid) => {
                if self.queue.jump(uid) {
                    self.begin(0.0, true);
                }
            }
            Cmd::Clear => {
                self.queue.set(vec![], 0);
                self.begin(0.0, false);
            }
            Cmd::Play => self.set_playing(true),
            Cmd::Pause => self.set_playing(false),
            Cmd::Toggle => self.set_playing(!self.playing),
            Cmd::Next => {
                if self.queue.advance(false) {
                    let play = self.playing;
                    self.begin(0.0, play);
                }
            }
            Cmd::Previous => {
                if self.position() > 3.0 {
                    self.seek(0.0);
                } else {
                    self.queue.back();
                    let play = self.playing;
                    self.begin(0.0, play);
                }
            }
            Cmd::Seek(t) => self.seek(t),
            Cmd::Volume(v) => self.shared.volume.store(v.clamp(0.0, 1.0).to_bits(), Relaxed),
            Cmd::Speed(s) => self.speed = s.clamp(0.25, 3.0),
            Cmd::Repeat(r) => self.queue.repeat = r,
            Cmd::Shuffle(on) => self.queue.set_shuffle(on),
            Cmd::Eq(eq) => {
                self.eq = eq;
                self.apply_tone();
            }
            Cmd::Visible(on) => self.visible = on,
            Cmd::ReplayGain(on) => {
                self.replay_gain = on;
                self.apply_tone();
            }
        }
    }

    fn apply_tone(&mut self) {
        let gain = match self.queue.current().and_then(|s| s.gain) {
            Some(db) if self.replay_gain => 10f32.powf(db.clamp(-20.0, 12.0) / 20.0),
            _ => 1.0,
        };
        if let Some(t) = &mut self.track {
            t.gain = gain;
            t.eq.set_gains(if self.eq.enabled { self.eq.bands } else { [0.0; BANDS] });
        }
    }

    fn set_playing(&mut self, on: bool) {
        let on = on && self.queue.current().is_some();
        if on && self.track.is_none() {
            // Also covers pressing play again after the queue finished.
            return self.begin(self.resume_at, true);
        }
        if self.playing && !on {
            self.paused_at = Instant::now();
        }
        self.playing = on;
        self.last_tick = Instant::now();
        self.shared.playing.store(on, Relaxed);
        if let (true, Some(o)) = (on, &mut self.output) {
            o.set_running(true);
        }
    }

    /// Starts the current queue entry, skipping over files that cannot be opened.
    fn begin(&mut self, at: f64, play: bool) {
        self.track = None;
        self.shared.ring.lock().unwrap().clear();
        self.heard = 0.0;
        self.counted = false;
        self.resume_at = at;
        if !play {
            // Opened on demand, so restoring a session does not wake the audio device.
            return self.set_playing(false);
        }
        if !self.ensure_output() {
            return self.set_playing(false);
        }
        let rate = self.output.as_ref().map_or(48000, |o| o.rate);
        for _ in 0..self.queue.len() {
            let Some(song) = self.queue.current().cloned() else { break };
            match Track::open(&song, rate, self.resume_at) {
                Ok(t) => {
                    self.track = Some(t);
                    self.apply_tone();
                    self.set_playing(true);
                    (self.on_event)(Event::Started(song.id));
                    return;
                }
                Err(message) => {
                    (self.on_event)(Event::Error { song_id: Some(song.id), message });
                    self.resume_at = 0.0;
                    // `false` so a broken song on repeat-one cannot loop.
                    if !self.queue.advance(false) {
                        break;
                    }
                }
            }
        }
        self.set_playing(false);
    }

    fn ensure_output(&mut self) -> bool {
        if self.output.is_none() {
            match Output::open(&self.shared) {
                Ok(o) => self.output = Some(o),
                Err(message) => {
                    (self.on_event)(Event::Error { song_id: None, message });
                    return false;
                }
            }
        }
        true
    }

    fn position(&self) -> f64 {
        let (Some(t), Some(o)) = (&self.track, &self.output) else {
            return self.resume_at;
        };
        let queued = self.shared.ring.lock().unwrap().len() as f64 / o.rate as f64;
        let held = t.stretch.pending() as f64 / t.rate as f64;
        (t.decoded - held - queued * self.speed as f64).max(0.0)
    }

    fn duration(&self) -> f64 {
        self.track.as_ref().and_then(|t| t.decoder.duration).unwrap_or(0.0)
    }

    fn seek(&mut self, secs: f64) {
        let end = self.duration();
        let secs = if end > 0.0 { secs.clamp(0.0, (end - 0.2).max(0.0)) } else { secs.max(0.0) };
        self.resume_at = secs;
        if let Some(t) = &mut self.track {
            if t.decoder.seek(secs).is_ok() {
                t.stretch.reset();
                t.resample.reset();
                t.decoded = secs;
                t.ended = false;
                self.shared.ring.lock().unwrap().clear();
            }
        }
    }

    fn step(&mut self) {
        if self.shared.lost.load(Relaxed) {
            // Headphones unplugged, device removed: continue on the new default device.
            let (at, play) = (self.position(), self.playing);
            self.output = None;
            let (heard, counted) = (self.heard, self.counted);
            self.begin(at, play);
            (self.heard, self.counted) = (heard, counted);
            self.emit_state();
        }
        if !self.playing {
            if self.paused_at.elapsed() > Duration::from_millis(500) {
                if let Some(o) = &mut self.output {
                    o.set_running(false);
                }
            }
            return;
        }
        let (Some(track), Some(out)) = (&mut self.track, &self.output) else { return };
        let ahead = if self.visible { AHEAD_OPEN } else { AHEAD_HIDDEN };
        let want = (out.rate as f64 * ahead) as usize;
        while !track.ended && self.shared.ring.lock().unwrap().len() < want {
            let block = track.render(self.speed, out.rate);
            self.shared.ring.lock().unwrap().extend(block);
        }
        let finished = track.ended && self.shared.ring.lock().unwrap().is_empty();

        let dt = self.last_tick.elapsed().as_secs_f64();
        if dt >= TICK || finished {
            self.last_tick = Instant::now();
            self.heard += dt * self.speed as f64;
            let len = self.duration();
            if !self.counted && (self.heard >= 30.0 || (len > 0.0 && self.heard >= len / 2.0)) {
                self.counted = true;
                if let Some(id) = self.queue.current().map(|s| s.id.clone()) {
                    (self.on_event)(Event::Played(id));
                }
            }
            let pos = self.position();
            (self.on_event)(Event::Position(pos));
        }
        if finished {
            if self.queue.advance(true) {
                self.begin(0.0, true);
            } else {
                self.begin(0.0, false);
            }
            self.emit_state();
        }
    }

    fn emit_state(&mut self) {
        if std::mem::take(&mut self.relist) {
            let item = |e: &crate::queue::Entry<QueueSong>| QueueItem { uid: e.uid, song_id: e.item.id.clone() };
            self.listed = Arc::new(self.queue.entries().iter().map(item).collect());
        }
        let state = PlayerState {
            queue: self.listed.clone(),
            index: self.queue.index(),
            playing: self.playing,
            position: self.position(),
            duration: self.duration(),
            volume: f32::from_bits(self.shared.volume.load(Relaxed)),
            speed: self.speed,
            repeat: self.queue.repeat,
            shuffle: self.queue.shuffle,
        };
        (self.on_event)(Event::State(state));
    }
}
