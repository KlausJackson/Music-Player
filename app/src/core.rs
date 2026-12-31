//! The player without its interface: library, audio, settings and session. It keeps running
//! while no window is open, and on Android while the activity is gone.

use crate::{
    engine::{Cmd, Engine, EqSettings, Event, PlayerState},
    library::{self, Library, ScanResult, Song},
    queue::Repeat,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, Mutex, MutexGuard, OnceLock,
    },
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub folders: Vec<String>,
    pub eq: EqSettings,
    pub eq_preset: String,
    pub replay_gain: bool,
    /// system, light or dark
    pub theme: String,
    /// Name of the imported theme in use, or empty.
    pub theme_file: String,
    /// Home sections in display order.
    pub home: Vec<HomeSection>,
    /// Stay in the tray after the window closes: while music plays, and while the mini player is open.
    pub keep_playing: bool,
    pub keep_mini: bool,
    /// Where the window was.
    pub window: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeSection {
    pub id: String,
    pub on: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let home = ["playlists", "recent", "added", "top", "favorites"];
        Self {
            folders: if cfg!(target_os = "android") {
                vec!["/storage/emulated/0/Music".into(), "/storage/emulated/0/Download".into()]
            } else {
                vec![]
            },
            eq: EqSettings::default(),
            eq_preset: "Flat".into(),
            replay_gain: false,
            theme: "system".into(),
            theme_file: String::new(),
            home: home.map(|id| HomeSection { id: id.into(), on: true }).into(),
            keep_playing: true,
            keep_mini: true,
            window: String::new(),
        }
    }
}

/// Saved so the next launch continues where this one stopped.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Session {
    songs: Vec<String>,
    index: usize,
    position: f64,
    volume: Option<f32>,
    speed: Option<f32>,
    repeat: Repeat,
    shuffle: bool,
}

/// What happened, for the interface and the system's media controls.
pub enum News {
    /// `song` is true if another song, a jump or play/pause is part of it.
    Player { song: bool },
    Position,
    /// Play count or last played of one song.
    Song(String),
    Scanned(usize),
    ScanDone(Result<ScanResult, String>),
    Problem(String),
}

pub struct Core {
    library: Mutex<Library>,
    pub engine: Engine,
    pub player: Mutex<PlayerState>,
    pub settings: Mutex<Settings>,
    pub themes: slimui::theme::Store,
    scanning: AtomicBool,
    /// Another scan was asked for while one was running.
    scan_again: AtomicBool,
    visible: AtomicBool,
    cache: PathBuf,
    news: Box<dyn Fn(News) + Send + Sync>,
}

static CORE: OnceLock<Arc<Core>> = OnceLock::new();

type Fail = Box<dyn std::error::Error>;

impl Core {
    /// Starts the player, or returns the one already running in this process.
    pub fn start(
        data: &Path,
        cache: PathBuf,
        news: impl Fn(News) + Send + Sync + 'static,
    ) -> Result<Arc<Self>, Fail> {
        if let Some(core) = CORE.get() {
            return Ok(core.clone());
        }
        std::fs::create_dir_all(data)?;
        #[cfg_attr(target_os = "android", allow(unused_mut))]
        let mut lib = Library::open(&data.join("library.db"))?;
        #[cfg_attr(target_os = "android", allow(unused_mut))]
        let mut settings: Settings = lib.get("settings").unwrap_or_default();
        let mut session: Session = lib.get("session").unwrap_or_default();
        if let Some((index, position)) = lib.get("place") {
            (session.index, session.position) = (index, position);
        }

        #[cfg(not(target_os = "android"))]
        if lib.get::<bool>("old_app_imported").is_none() {
            if let Some(docs) = dirs::document_dir() {
                let old = crate::hive::read_all(&docs);
                lib.import_old(&old)?;
                settings.folders.extend(old.folders);
                settings.folders = library::tidy_folders(&settings.folders);
                session.volume = old.volume;
                lib.set("settings", &settings)?;
            }
            lib.set("old_app_imported", &true)?;
        }
        let songs = lib.queue_songs(&session.songs)?;
        let current = session.songs.get(session.index);
        let start = songs.iter().position(|s| Some(&s.id) == current);

        let engine = Engine::spawn(|e| {
            if let Some(core) = CORE.get() {
                core.on_engine(e);
            }
        });
        let core = Arc::new(Self {
            library: Mutex::new(lib),
            engine: engine.clone(),
            player: Mutex::new(PlayerState { volume: 1.0, speed: 1.0, ..Default::default() }),
            settings: Mutex::new(settings.clone()),
            themes: slimui::theme::Store::new(data.join("themes")),
            scanning: AtomicBool::new(false),
            scan_again: AtomicBool::new(false),
            visible: AtomicBool::new(true),
            cache,
            news: Box::new(news),
        });
        let _ = CORE.set(core.clone());
        engine.send(Cmd::Volume(session.volume.unwrap_or(1.0)));
        engine.send(Cmd::Speed(session.speed.unwrap_or(1.0)));
        engine.send(Cmd::Repeat(session.repeat));
        engine.send(Cmd::Eq(settings.eq));
        engine.send(Cmd::ReplayGain(settings.replay_gain));
        engine.send(Cmd::Load {
            songs,
            start: start.unwrap_or(0),
            position: if start.is_some() { session.position } else { 0.0 },
            play: false,
        });
        if session.shuffle {
            engine.send(Cmd::Shuffle(true));
        }
        Ok(core)
    }

    pub fn get() -> Option<Arc<Self>> {
        CORE.get().cloned()
    }

    pub fn lib(&self) -> MutexGuard<'_, Library> {
        self.library.lock().unwrap()
    }

    /// The song playing now, straight from the database.
    pub fn current_song(&self) -> Option<Song> {
        let id = self.player.lock().unwrap().song_id()?.to_string();
        self.lib().song(&id).ok().flatten()
    }

    /// Tells the player whether anyone can see it. Out of sight it does less.
    pub fn set_visible(&self, on: bool) {
        if self.visible.swap(on, Relaxed) != on {
            self.engine.send(Cmd::Visible(on));
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Relaxed)
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning.load(Relaxed)
    }

    pub fn play(&self, ids: &[String], start: usize) {
        let songs = self.lib().queue_songs(ids).unwrap_or_default();
        // Hidden songs are dropped, so find the start again by id.
        let at = ids.get(start).and_then(|id| songs.iter().position(|s| s.id == *id));
        self.engine.send(Cmd::Load { songs, start: at.unwrap_or(0), position: 0.0, play: true });
    }

    pub fn enqueue(&self, ids: &[String], next: bool) {
        let songs = self.lib().queue_songs(ids).unwrap_or_default();
        self.engine.send(if next { Cmd::PlayNext(songs) } else { Cmd::Append(songs) });
    }

    pub fn save_settings(&self, change: impl FnOnce(&mut Settings)) {
        let now = {
            let mut s = self.settings.lock().unwrap();
            change(&mut s);
            s.folders = library::tidy_folders(&s.folders);
            s.clone()
        };
        self.engine.send(Cmd::Eq(now.eq));
        self.engine.send(Cmd::ReplayGain(now.replay_gain));
        if let Err(e) = self.lib().set("settings", &now) {
            (self.news)(News::Problem(format!("Settings were not saved: {e}")));
        }
    }

    /// Looks for new, changed and missing files in the background.
    pub fn scan(self: &Arc<Self>) {
        if self.scanning.swap(true, Relaxed) {
            // The folders may have changed since that one started.
            self.scan_again.store(true, Relaxed);
            return;
        }
        let core = self.clone();
        std::thread::spawn(move || {
            let folders: Vec<PathBuf> =
                core.settings.lock().unwrap().folders.iter().map(PathBuf::from).collect();
            let known = core.lib().known_files();
            let result = known.and_then(|known| {
                let found = library::scan(&folders, &known, |n| (core.news)(News::Scanned(n)));
                core.lib().apply_scan(found)
            });
            core.scanning.store(false, Relaxed);
            if core.scan_again.swap(false, Relaxed) {
                core.scan();
            }
            (core.news)(News::ScanDone(result.map_err(|e| e.to_string())));
        });
    }

    pub fn save_session(&self) {
        let p = self.player.lock().unwrap().clone();
        let s = Session {
            songs: p.queue.iter().map(|q| q.song_id.clone()).collect(),
            index: p.index,
            position: p.position,
            volume: Some(p.volume),
            speed: Some(p.speed),
            repeat: p.repeat,
            shuffle: p.shuffle,
        };
        let _ = self.lib().set("session", &s);
        self.save_place(p.index, p.position);
    }

    /// Only where we are, which is all that changes while a song plays.
    fn save_place(&self, index: usize, position: f64) {
        let _ = self.lib().set("place", &(index, position));
    }

    /// Writes the song's cover to a file, because system media controls want one.
    pub fn cover_file(&self, song: &Song) -> Option<PathBuf> {
        let dir = self.cache.join("now-playing");
        let file = dir.join(format!("{}.img", song.id));
        if song.has_cover && !file.exists() {
            let bytes = library::cover(Path::new(&song.path))?;
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).ok()?;
            std::fs::write(&file, bytes).ok()?;
        }
        song.has_cover.then_some(file)
    }

    fn on_engine(&self, event: Event) {
        match event {
            Event::State(s) => {
                let (song, queue) = {
                    let mut p = self.player.lock().unwrap();
                    let song = p.song_id() != s.song_id()
                        || p.playing != s.playing
                        || (p.position - s.position).abs() > 1.5
                        || p.speed != s.speed;
                    let queue = !Arc::ptr_eq(&p.queue, &s.queue);
                    *p = s;
                    (song, queue)
                };
                if queue {
                    self.save_session();
                } else if song {
                    let (index, position) = {
                        let p = self.player.lock().unwrap();
                        (p.index, p.position)
                    };
                    self.save_place(index, position);
                }
                (self.news)(News::Player { song });
            }
            Event::Position(t) => {
                let (index, before) = {
                    let mut p = self.player.lock().unwrap();
                    (p.index, std::mem::replace(&mut p.position, t))
                };
                if self.visible.load(Relaxed) {
                    (self.news)(News::Position);
                }
                // Phones can end the app at any time, so don't wait for a clean exit.
                if (before / 10.0).floor() != (t / 10.0).floor() {
                    self.save_place(index, t);
                }
            }
            Event::Started(id) => {
                let _ = self.lib().mark_started(&id);
                (self.news)(News::Song(id));
            }
            Event::Played(id) => {
                let _ = self.lib().mark_played(&id);
                (self.news)(News::Song(id));
            }
            Event::Error { song_id, message } => {
                let title = song_id.and_then(|id| self.lib().song(&id).ok().flatten()).map(|s| s.title);
                log::warn!("playback: {title:?}: {message}");
                let text = title.map_or(message.clone(), |t| format!("Can't play “{t}”: {message}"));
                (self.news)(News::Problem(text));
            }
        }
    }
}
