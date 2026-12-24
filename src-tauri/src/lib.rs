mod decode;
mod dsp;
mod engine;
#[cfg_attr(mobile, allow(dead_code))]
mod hive;
mod library;
mod queue;
#[cfg(desktop)]
mod desktop;
#[cfg(target_os = "android")]
mod android;

use engine::{Cmd, Engine, EqSettings, Event, PlayerState};
use library::{Group, Library, Playlist, ScanResult, Song, SongPatch};
use queue::Repeat;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};
use tauri::{ipc::Response, AppHandle, Emitter, Manager, State};

type Out<T> = Result<T, String>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    folders: Vec<String>,
    eq: EqSettings,
    eq_preset: String,
    replay_gain: bool,
    theme: String,
    /// Home sections in display order.
    home: Vec<HomeSection>,
    keep_playing: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HomeSection {
    id: String,
    on: bool,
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
            home: home.map(|id| HomeSection { id: id.into(), on: true }).into(),
            keep_playing: true,
        }
    }
}

/// Saved so the next launch continues where this one stopped.
#[derive(Default, Serialize, Deserialize)]
struct Session {
    songs: Vec<String>,
    index: usize,
    position: f64,
    volume: Option<f32>,
    speed: Option<f32>,
    repeat: Repeat,
    shuffle: bool,
}

pub struct App {
    library: Mutex<Library>,
    pub engine: Engine,
    pub player: Mutex<PlayerState>,
    pub settings: Mutex<Settings>,
    scanning: Mutex<()>,
}

impl App {
    fn lib(&self) -> MutexGuard<'_, Library> {
        self.library.lock().unwrap()
    }

    pub fn current_song(&self) -> Option<Song> {
        let id = self.player.lock().unwrap().song_id()?.to_string();
        self.lib().song(&id).ok().flatten()
    }

    pub fn save_session(&self) {
        let p = self.player.lock().unwrap().clone();
        let s = Session {
            songs: p.queue.into_iter().map(|q| q.song_id).collect(),
            index: p.index,
            position: p.position,
            volume: Some(p.volume),
            speed: Some(p.speed),
            repeat: p.repeat,
            shuffle: p.shuffle,
        };
        let _ = self.lib().set("session", &s);
    }
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ---------------------------------------------------------------- library commands

#[tauri::command(async)]
fn get_songs(app: State<App>) -> Out<Vec<Song>> {
    app.lib().songs().map_err(err)
}

#[tauri::command(async)]
fn get_playlists(app: State<App>) -> Out<Vec<Playlist>> {
    app.lib().playlists().map_err(err)
}

#[tauri::command(async)]
fn scan(handle: AppHandle, app: State<App>) -> Out<ScanResult> {
    let _one_at_a_time = app.scanning.lock().unwrap();
    let folders: Vec<PathBuf> =
        app.settings.lock().unwrap().folders.iter().map(PathBuf::from).collect();
    let known = app.lib().known_files().map_err(err)?;
    let found = library::scan(&folders, &known, |n| {
        let _ = handle.emit("scan", n);
    });
    let result = app.lib().apply_scan(found).map_err(err)?;
    let _ = handle.emit("library", ());
    Ok(result)
}

#[tauri::command(async)]
fn update_songs(handle: AppHandle, app: State<App>, ids: Vec<String>, patch: SongPatch) -> Out<()> {
    app.lib().update_songs(&ids, &patch).map_err(err)?;
    let _ = handle.emit("library", ());
    media_changed(&handle);
    Ok(())
}

#[tauri::command(async)]
fn rename_group(
    handle: AppHandle,
    app: State<App>,
    group: Group,
    from: String,
    to: Option<String>,
) -> Out<()> {
    app.lib().rename_group(group, &from, to.as_deref()).map_err(err)?;
    let _ = handle.emit("library", ());
    media_changed(&handle);
    Ok(())
}

#[tauri::command(async)]
fn cover(app: State<App>, id: String) -> Out<Response> {
    let song = app.lib().song(&id).map_err(err)?.ok_or("unknown song")?;
    let bytes = library::cover(Path::new(&song.path)).ok_or("no cover")?;
    Ok(Response::new(bytes))
}

// ---------------------------------------------------------------- playlist commands

#[tauri::command(async)]
fn create_playlist(app: State<App>, name: String, songs: Vec<String>) -> Out<String> {
    app.lib().create_playlist(&name, &songs).map_err(err)
}

#[tauri::command(async)]
fn edit_playlist(app: State<App>, id: String, name: Option<String>, pinned: Option<bool>) -> Out<()> {
    app.lib().edit_playlist(&id, name.as_deref(), pinned).map_err(err)
}

#[tauri::command(async)]
fn delete_playlist(app: State<App>, id: String) -> Out<()> {
    app.lib().delete_playlist(&id).map_err(err)
}

#[tauri::command(async)]
fn add_to_playlist(app: State<App>, id: String, songs: Vec<String>) -> Out<()> {
    app.lib().add_to_playlist(&id, &songs).map_err(err)
}

#[tauri::command(async)]
fn remove_from_playlist(app: State<App>, id: String, songs: Vec<String>) -> Out<()> {
    app.lib().remove_from_playlist(&id, &songs).map_err(err)
}

#[tauri::command(async)]
fn order_playlist(app: State<App>, id: String, songs: Vec<String>) -> Out<()> {
    app.lib().order_playlist(&id, &songs).map_err(err)
}

#[tauri::command(async)]
fn export_playlist(app: State<App>, id: String, file: PathBuf) -> Out<()> {
    let text = app.lib().export_m3u(&id).map_err(err)?;
    std::fs::write(file, text).map_err(err)
}

#[tauri::command(async)]
fn import_playlist(app: State<App>, file: PathBuf) -> Out<(String, usize)> {
    let bytes = std::fs::read(&file).map_err(err)?;
    app.lib().import_m3u(&file, &String::from_utf8_lossy(&bytes)).map_err(err)
}

// ---------------------------------------------------------------- player commands

#[tauri::command]
fn get_player(app: State<App>) -> PlayerState {
    app.player.lock().unwrap().clone()
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
enum Action {
    Play { songs: Vec<String>, start: usize },
    Append { songs: Vec<String> },
    PlayNext { songs: Vec<String> },
    Remove { uid: u64 },
    Move { uid: u64, to: usize },
    Jump { uid: u64 },
    Clear,
    Pause,
    Toggle,
    Next,
    Previous,
    Seek { to: f64 },
    Volume { to: f32 },
    Speed { to: f32 },
    Repeat { to: Repeat },
    Shuffle { on: bool },
}

#[tauri::command(async)]
fn player(app: State<App>, action: Action) -> Out<()> {
    let songs = |ids: &[String]| app.lib().queue_songs(ids).map_err(err);
    app.engine.send(match action {
        Action::Play { songs: ids, start } => {
            // Hidden songs are dropped, so find the start again by id.
            let songs = songs(&ids)?;
            let start = ids.get(start).and_then(|id| songs.iter().position(|s| s.id == *id));
            Cmd::Load { songs, start: start.unwrap_or(0), position: 0.0, play: true }
        }
        Action::Append { songs: ids } => Cmd::Append(songs(&ids)?),
        Action::PlayNext { songs: ids } => Cmd::PlayNext(songs(&ids)?),
        Action::Remove { uid } => Cmd::Remove(uid),
        Action::Move { uid, to } => Cmd::Move(uid, to),
        Action::Jump { uid } => Cmd::Jump(uid),
        Action::Clear => Cmd::Clear,
        Action::Pause => Cmd::Pause,
        Action::Toggle => Cmd::Toggle,
        Action::Next => Cmd::Next,
        Action::Previous => Cmd::Previous,
        Action::Seek { to } => Cmd::Seek(to),
        Action::Volume { to } => Cmd::Volume(to),
        Action::Speed { to } => Cmd::Speed(to),
        Action::Repeat { to } => Cmd::Repeat(to),
        Action::Shuffle { on } => Cmd::Shuffle(on),
    });
    Ok(())
}

// ---------------------------------------------------------------- settings commands

#[tauri::command]
fn get_settings(app: State<App>) -> Settings {
    app.settings.lock().unwrap().clone()
}

#[tauri::command(async)]
fn set_settings(handle: AppHandle, app: State<App>, mut settings: Settings) -> Out<Settings> {
    settings.folders = library::tidy_folders(&settings.folders);
    app.engine.send(Cmd::Eq(settings.eq));
    app.engine.send(Cmd::ReplayGain(settings.replay_gain));
    app.lib().set("settings", &settings).map_err(err)?;
    *app.settings.lock().unwrap() = settings.clone();
    let _ = handle.emit("settings", &settings);
    Ok(settings)
}

#[tauri::command(async)]
fn toggle_mini(_handle: AppHandle) -> Out<()> {
    #[cfg(desktop)]
    desktop::toggle_mini(&_handle).map_err(err)?;
    Ok(())
}

#[tauri::command(async)]
fn show_main(_handle: AppHandle) {
    #[cfg(desktop)]
    desktop::show_main(&_handle);
}

/// Android asks for access to music at runtime; everywhere else this is always granted.
#[tauri::command(async)]
fn request_access(_handle: AppHandle) -> bool {
    #[cfg(target_os = "android")]
    return android::request_access(&_handle);
    #[cfg(not(target_os = "android"))]
    true
}

// ---------------------------------------------------------------- wiring

/// Tells the system's media controls about the current song and state.
fn media_changed(_handle: &AppHandle) {
    #[cfg(desktop)]
    desktop::media_changed(_handle);
    #[cfg(target_os = "android")]
    android::media_changed(_handle);
}

/// Writes the song's cover to the cache folder, because system media controls want a file.
fn cover_file(handle: &AppHandle, song: &Song) -> Option<PathBuf> {
    let dir = handle.path().app_cache_dir().ok()?.join("now-playing");
    let file = dir.join(format!("{}.img", song.id));
    if song.has_cover && !file.exists() {
        let bytes = library::cover(Path::new(&song.path))?;
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::write(&file, bytes).ok()?;
    }
    song.has_cover.then_some(file)
}

fn on_engine_event(handle: &AppHandle, event: Event) {
    let Some(app) = handle.try_state::<App>() else { return };
    match event {
        Event::State(s) => {
            let changed = {
                let mut p = app.player.lock().unwrap();
                let changed = p.song_id() != s.song_id()
                    || p.playing != s.playing
                    || (p.position - s.position).abs() > 1.0
                    || p.speed != s.speed;
                *p = s.clone();
                changed
            };
            let _ = handle.emit("player", s);
            if changed {
                media_changed(handle);
                app.save_session();
            }
        }
        Event::Position(t) => {
            let before = std::mem::replace(&mut app.player.lock().unwrap().position, t);
            let _ = handle.emit("position", t);
            // Phones can end the app at any time, so don't wait for a clean exit.
            if (before / 10.0).floor() != (t / 10.0).floor() {
                app.save_session();
            }
        }
        Event::Started(id) => {
            let _ = app.lib().mark_started(&id);
            let _ = handle.emit("library", ());
        }
        Event::Played(id) => {
            let _ = app.lib().mark_played(&id);
            let _ = handle.emit("library", ());
        }
        Event::Error { song_id, message } => {
            let title = song_id.and_then(|id| app.lib().song(&id).ok().flatten()).map(|s| s.title);
            log::warn!("playback: {title:?}: {message}");
            let text = title.map_or(message.clone(), |t| format!("Can't play “{t}”: {message}"));
            let _ = handle.emit("problem", text);
        }
    }
}

#[cfg_attr(mobile, allow(unused_mut))] // changed only by the desktop import
fn setup(handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let dir = handle.path().app_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    let mut lib = Library::open(&dir.join("library.db"))?;
    let mut settings: Settings = lib.get("settings").unwrap_or_default();
    let mut session: Session = lib.get("session").unwrap_or_default();

    #[cfg(desktop)]
    if lib.get::<bool>("old_app_imported").is_none() {
        if let Ok(docs) = handle.path().document_dir() {
            let old = hive::read_all(&docs);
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

    let h = handle.clone();
    let engine = Engine::spawn(move |e| on_engine_event(&h, e));
    handle.manage(App {
        library: Mutex::new(lib),
        engine: engine.clone(),
        player: Mutex::new(PlayerState { volume: 1.0, speed: 1.0, ..Default::default() }),
        settings: Mutex::new(settings.clone()),
        scanning: Mutex::new(()),
    });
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
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|h, _, _| desktop::show_main(h)))
        .on_window_event(desktop::on_window_event);
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android::plugin());
    builder
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            setup(app.handle())?;
            #[cfg(desktop)]
            desktop::setup(app)?;
            #[cfg(target_os = "android")]
            android::setup(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_songs, get_playlists, scan, update_songs, rename_group, cover, create_playlist,
            edit_playlist, delete_playlist, add_to_playlist, remove_from_playlist, order_playlist,
            export_playlist, import_playlist, get_player, player, get_settings, set_settings,
            toggle_mini, show_main, request_access
        ])
        .build(tauri::generate_context!())
        .expect("error while starting")
        .run(|handle, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(app) = handle.try_state::<App>() {
                    app.save_session();
                }
            }
        });
}
