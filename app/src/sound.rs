//! Turns the sound that is about to be heard into a few numbers that themes can move with.

use crate::core::Core;
use slimui::effects::Signals;
use std::time::Instant;

/// What a theme can use, besides `band(p)`. All go from 0 to 1, except `since`.
pub const NAMES: &[&str] = &["level", "bass", "mid", "treble", "beat", "play", "since", "progress"];

/// Samples looked at for each picture: 43 ms at 48 kHz.
const SIZE: usize = 2048;
const BANDS: usize = 32;
const LOW: f32 = 40.0;
const HIGH: f32 = 14_000.0;

pub struct Ear {
    sound: Vec<f32>,
    last: Option<Instant>,
    song: usize,
    since: f32,
    play: f32,
    bands: [f32; BANDS],
    /// The loudest lately, so that quiet songs move as much as loud ones.
    peak: f32,
    /// Usual strength of the bass, and how long ago the last beat was.
    usual: f32,
    beat: f32,
    rest: f32,
}

impl Default for Ear {
    fn default() -> Self {
        Self {
            sound: vec![0.0; SIZE],
            last: None,
            song: 0,
            since: 0.0,
            play: 0.0,
            bands: [0.0; BANDS],
            peak: 0.0,
            usual: 0.0,
            beat: 0.0,
            rest: 1.0,
        }
    }
}

impl Ear {
    pub fn hear(&mut self, core: &Core) -> Signals {
        let (playing, index, progress) = {
            let p = core.player.lock().unwrap();
            let progress = if p.duration > 0.0 { (p.position / p.duration) as f32 } else { 0.0 };
            (p.playing, p.index, progress)
        };
        let rate = core.engine.listen(&mut self.sound);
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(0.03, |t| (now - t).as_secs_f32().min(0.2));
        if std::mem::replace(&mut self.song, index) != index {
            self.since = 0.0;
        }
        self.follow(rate as f32, playing, dt);
        self.signals(progress)
    }

    /// Paused, and everything has faded out.
    pub fn is_still(&self) -> bool {
        self.play == 0.0
    }

    fn follow(&mut self, rate: f32, playing: bool, dt: f32) {
        self.since += dt;
        let step = dt / if playing { 0.3 } else { 0.6 };
        self.play = (self.play + if playing { step } else { -step }).clamp(0.0, 1.0);

        let mut re: Vec<f32> = self.sound.iter().enumerate().map(|(i, s)| {
            // Fades both ends, or their edges would sound like noise.
            s * (0.5 - 0.5 * (i as f32 / SIZE as f32 * std::f32::consts::TAU).cos())
        }).collect();
        let mut im = vec![0.0; SIZE];
        fft(&mut re, &mut im);
        let bin = rate / SIZE as f32;
        let edge = |i: usize| LOW * (HIGH / LOW).powf(i as f32 / BANDS as f32);
        let raw: [f32; BANDS] = std::array::from_fn(|b| {
            let from = ((edge(b) / bin) as usize).max(1);
            let to = ((edge(b + 1) / bin).ceil() as usize).clamp(from + 1, SIZE / 2);
            let most = (from..to).map(|i| re[i].hypot(im[i])).fold(0.0, f32::max) / (SIZE as f32 / 4.0);
            // High notes carry less energy but are heard just as well.
            most.sqrt() * (1.0 + 1.5 * b as f32 / BANDS as f32)
        });
        let loudest = raw.iter().copied().fold(0.0, f32::max);
        self.peak = loudest.max(self.peak * (-dt / 6.0).exp());
        let scale = 1.0 / self.peak.max(0.05);
        for (b, r) in self.bands.iter_mut().zip(raw) {
            // Up at once, down slowly.
            *b = (r * scale).max(*b * (-dt * 7.0).exp()).min(1.0);
        }

        let bass = mean(&raw[..6]) * scale;
        self.rest += dt;
        if playing && bass > 0.25 && bass > self.usual * 1.18 && self.rest > 0.22 {
            self.beat = 1.0;
            self.rest = 0.0;
        } else {
            self.beat *= (-dt * 6.0).exp();
        }
        self.usual += (bass - self.usual) * (1.0 - (-dt * 5.0).exp());
    }

    fn signals(&self, progress: f32) -> Signals {
        let b = &self.bands;
        let values = [mean(b), mean(&b[..6]), mean(&b[8..20]), mean(&b[20..]), self.beat, self.play, self.since, progress];
        Signals { values: NAMES.iter().copied().zip(values).collect(), bands: b.to_vec() }
    }
}

fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len() as f32
}

/// Radix-2, in place. The length must be a power of two.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (s, c) = (-std::f32::consts::TAU / len as f32).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for a in start..start + len / 2 {
                let b = a + len / 2;
                let (tr, ti) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                (re[a], im[a]) = (re[a] + tr, im[a] + ti);
                (wr, wi) = (wr * c - wi * s, wr * s + wi * c);
            }
        }
        len *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(ear: &mut Ear, hz: f32, loud: f32) {
        for (i, s) in ear.sound.iter_mut().enumerate() {
            *s = loud * (i as f32 * hz / 48000.0 * std::f32::consts::TAU).sin();
        }
    }

    fn get(s: &Signals, name: &str) -> f32 {
        s.values.iter().find(|v| v.0 == name).unwrap().1
    }

    #[test]
    fn hears_where_a_tone_is() {
        let mut ear = Ear::default();
        tone(&mut ear, 80.0, 0.2);
        ear.follow(48000.0, true, 0.03);
        let s = ear.signals(0.0);
        assert!(get(&s, "bass") > 0.3 && get(&s, "treble") < 0.1, "{s:?}");
        let mut ear = Ear::default();
        tone(&mut ear, 8000.0, 0.2);
        ear.follow(48000.0, true, 0.03);
        let s = ear.signals(0.0);
        assert!(get(&s, "treble") > get(&s, "bass") * 3.0, "{s:?}");
    }

    #[test]
    fn finds_beats_and_comes_to_rest() {
        let (mut ear, mut beats) = (Ear::default(), 0);
        // Ten seconds with two kicks a second.
        for i in 0..300 {
            tone(&mut ear, 60.0, if i % 15 < 3 { 0.8 } else { 0.02 });
            let before = ear.beat;
            ear.follow(48000.0, true, 1.0 / 30.0);
            beats += (ear.beat == 1.0 && before < 1.0) as i32;
        }
        assert!((18..=21).contains(&beats), "{beats}");
        assert!(!ear.is_still());
        ear.sound.fill(0.0);
        (0..60).for_each(|_| ear.follow(48000.0, false, 1.0 / 30.0));
        assert!(ear.is_still() && ear.signals(0.0).bands.iter().all(|b| *b < 0.01));
    }
}
