//! Desktop only: windows, tray icon, media keys and the mini player. Closing a window frees
//! everything it used; the player and the tray icon stay.

use crate::{
    core::{Core, News},
    engine::Cmd,
    gen,
};
use slint::{CloseRequestResponse, ComponentHandle, Timer};
use slimui::{autostart, instance, memory, place, window};
use souvlaki::{
    MediaControlEvent as Ev, MediaControls, MediaMetadata, MediaPlayback, MediaPosition,
    PlatformConfig, SeekDirection,
};
use std::{cell::RefCell, path::PathBuf, sync::Arc, time::Duration};

const ID: &str = "com.musicplayer";
/// The name in the list of programs that Windows starts.
const NAME: &str = "Music Player";
/// Passed when Windows starts the app: stay in the tray.
const MINIMIZED: &str = "--minimized";
/// Of the window when it opens for the first time.
const SIZE: (f32, f32) = (1120.0, 740.0);

thread_local! {
    // The system APIs behind this must stay on the main thread.
    static CONTROLS: RefCell<Option<MediaControls>> = const { RefCell::new(None) };
    static TRAY: RefCell<Option<gen::Tray>> = const { RefCell::new(None) };
    static MINI: RefCell<Option<gen::MiniWindow>> = const { RefCell::new(None) };
    /// The song whose cover the mini player shows.
    static COVER_OF: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn run() {
    let own = std::env::var_os("MUSIC_PLAYER_DATA").map(PathBuf::from);
    // With data of its own a second copy doesn't get in the way.
    if own.is_none() && !instance::single(ID, || slimui::on_ui(show_main)) {
        return;
    }
    let data = own.clone().or_else(|| Some(dirs::data_dir()?.join(ID))).expect("a home folder");
    let cache = own.or_else(|| Some(dirs::cache_dir()?.join(ID))).unwrap_or_else(|| data.clone());
    if let Err(e) = start(data, cache) {
        fail(&e.to_string());
    }
}

fn start(data: PathBuf, cache: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    slimui::init()?;
    let core = Core::start(&data, cache, crate::news)?;
    start_media_keys(&core);
    // Without a tray (some Linux desktops) the app simply ends with its window.
    match start_tray(&core) {
        Ok(tray) => TRAY.set(Some(tray)),
        Err(e) => log::warn!("tray icon unavailable: {e}"),
    }
    let quiet = std::env::args().any(|a| a == MINIMIZED) && TRAY.with_borrow(Option::is_some);
    if quiet {
        Timer::single_shot(Duration::from_secs(5), memory::trim);
    } else {
        show_main();
    }
    core.scan();
    slint::run_event_loop_until_quit()?;
    core.save_session();
    Ok(())
}

/// Release builds have no console, so a failed start needs a message of its own.
fn fail(why: &str) {
    eprintln!("Music Player can't start: {why}");
    slimui::alert("Music Player can't start", why);
    std::process::exit(1);
}

fn start_tray(core: &Arc<Core>) -> Result<gen::Tray, slint::PlatformError> {
    let tray = gen::Tray::new()?;
    tray.on_open(show_main);
    let c = core.clone();
    tray.on_toggle(move || c.engine.send(Cmd::Toggle));
    let c = core.clone();
    tray.on_next(move || c.engine.send(Cmd::Next));
    tray.on_quit(quit);
    tray.show()?;
    Ok(tray)
}

fn quit() {
    if let Some(core) = Core::get() {
        remember_place(&core);
    }
    let _ = slint::quit_event_loop();
}

pub fn show_main() {
    if let Some(ui) = crate::ui() {
        return window::bring_to_front(ui.win.window());
    }
    let Some(core) = Core::get() else { return };
    let shown = crate::open(&core).and_then(|ui| {
        ui.win.window().on_close_requested(close_main);
        place::open(ui.win.window(), &core.settings.lock().unwrap().window, SIZE);
        ui.win.show()
    });
    if let Err(e) = shown {
        fail(&e.to_string());
    }
    // Much of the memory was only needed to start up and draw the first picture.
    Timer::single_shot(Duration::from_secs(5), memory::trim);
}

pub fn is_autostart() -> bool {
    autostart::is_on(NAME)
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    autostart::set(NAME, on, MINIMIZED).map_err(|e| format!("Windows did not accept the change: {e}"))
}

/// Whether the app goes on without its main window.
fn stays(core: &Core, mini_open: bool) -> bool {
    let playing = core.player.lock().unwrap().playing;
    let s = core.settings.lock().unwrap();
    // Without a tray icon only the mini player leads back to the window.
    (s.keep_playing && playing && TRAY.with_borrow(Option::is_some)) || (s.keep_mini && mini_open)
}

fn remember_place(core: &Core) {
    let Some(at) = crate::ui().and_then(|ui| place::now(ui.win.window())) else { return };
    if core.settings.lock().unwrap().window != at {
        core.save_settings(|s| s.window = at);
    }
}

fn close_main() -> CloseRequestResponse {
    let Some(core) = Core::get() else { return CloseRequestResponse::HideWindow };
    remember_place(&core);
    if !stays(&core, MINI.with_borrow(Option::is_some)) {
        quit();
        return CloseRequestResponse::HideWindow;
    }
    // Not inside this callback: the window is still in use here.
    Timer::single_shot(Duration::ZERO, move || {
        crate::UI.take();
        crate::show::undress("main");
        core.set_visible(MINI.with_borrow(Option::is_some));
        Timer::single_shot(Duration::from_secs(1), memory::trim);
    });
    CloseRequestResponse::HideWindow
}

pub fn on_news(core: &Arc<Core>, news: &News) {
    match news {
        News::Player { .. } | News::Song(_) | News::ScanDone(_) => {
            let playing = core.player.lock().unwrap().playing;
            TRAY.with_borrow(|t| {
                if let Some(t) = t {
                    t.set_playing(playing);
                }
            });
            update_mini(core);
        }
        News::Position => MINI.with_borrow(|m| {
            if let Some(m) = m {
                let t = core.player.lock().unwrap().position;
                m.global::<gen::Player>().set_position(t as f32);
            }
        }),
        _ => {}
    }
}

// ---------------------------------------------------------------- mini player

fn update_mini(core: &Core) {
    MINI.with_borrow(|m| {
        let Some(m) = m else { return };
        let song = core.current_song();
        let p = m.global::<gen::Player>();
        crate::ui::show_player(&p, core, song.as_ref());
        if let Some(s) = song.filter(|s| COVER_OF.replace(s.id.clone()) != s.id) {
            let size = 93.0 - 2.0 * m.global::<gen::Theme>().get_gap();
            p.set_cover(crate::ui::cover_now(&s, size.max(1.0) * m.window().scale_factor()));
        }
    });
}

pub fn restyle_mini() {
    let Some(core) = Core::get() else { return };
    MINI.with_borrow(|m| {
        if let Some(m) = m {
            m.global::<gen::Theme>().set_mode(crate::ui::theme_mode(&core));
        }
    });
    // A theme may want the cover in another size.
    COVER_OF.take();
    update_mini(&core);
}

pub fn toggle_mini() {
    if MINI.with_borrow(Option::is_some) {
        return close_mini();
    }
    let Some(core) = Core::get() else { return };
    let mini = match gen::MiniWindow::new() {
        Ok(m) => m,
        Err(e) => return log::warn!("mini player: {e}"),
    };
    mini.global::<gen::Theme>().set_mode(crate::ui::theme_mode(&core));
    crate::show::dress("mini", slimui::themed!(crate::gen, mini));
    let p = mini.global::<gen::Player>();
    crate::ui::connect_player(&p, &core);
    p.on_show_main(show_main);
    mini.on_dismissed(close_mini);
    mini.window().on_close_requested(|| {
        close_mini();
        CloseRequestResponse::HideWindow
    });
    if let Err(e) = mini.show() {
        return log::warn!("mini player: {e}");
    }
    MINI.set(Some(mini));
    COVER_OF.take();
    core.set_visible(true);
    update_mini(&core);
    crate::show::play(&core);
    // The window exists only after the event loop has run once.
    Timer::single_shot(Duration::ZERO, || {
        MINI.with_borrow(|m| {
            if let Some(m) = m {
                window::skip_taskbar(m.window());
                window::to_corner(m.window(), 24.0, 48.0);
            }
        });
    });
}

fn close_mini() {
    // Not inside a callback of the window itself.
    Timer::single_shot(Duration::ZERO, || {
        let Some(m) = MINI.take() else { return };
        let _ = m.hide();
        crate::show::undress("mini");
        if let Some(core) = Core::get() {
            let main_open = crate::ui().is_some();
            core.set_visible(main_open);
            if !main_open && !stays(&core, false) {
                quit();
            }
        }
    });
}

// ---------------------------------------------------------------- media keys

fn start_media_keys(core: &Arc<Core>) {
    #[cfg(windows)]
    let hwnd = Some(slimui::windows::hidden_window() as *mut std::ffi::c_void);
    #[cfg(not(windows))]
    let hwnd = None;
    let config = PlatformConfig { dbus_name: "music_player", display_name: "Music Player", hwnd };
    let made = MediaControls::new(config).and_then(|mut c| {
        let core = core.clone();
        c.attach(move |ev| on_media_key(&core, ev))?;
        Ok(c)
    });
    match made {
        Ok(c) => CONTROLS.set(Some(c)),
        Err(e) => log::warn!("media keys unavailable: {e:?}"),
    }
}

fn on_media_key(core: &Core, ev: Ev) {
    let position = || core.player.lock().unwrap().position;
    let by = |dir, d: Duration| match dir {
        SeekDirection::Forward => position() + d.as_secs_f64(),
        SeekDirection::Backward => position() - d.as_secs_f64(),
    };
    core.engine.send(match ev {
        Ev::Play => Cmd::Play,
        Ev::Pause | Ev::Stop => Cmd::Pause,
        Ev::Toggle => Cmd::Toggle,
        Ev::Next => Cmd::Next,
        Ev::Previous => Cmd::Previous,
        Ev::Seek(dir) => Cmd::Seek(by(dir, Duration::from_secs(10))),
        Ev::SeekBy(dir, d) => Cmd::Seek(by(dir, d)),
        Ev::SetPosition(p) => Cmd::Seek(p.0.as_secs_f64()),
        Ev::SetVolume(v) => Cmd::Volume(v as f32),
        Ev::SetShuffle(on) => Cmd::Shuffle(on),
        Ev::Raise => return slimui::on_ui(show_main),
        Ev::Quit => return slimui::on_ui(quit),
        _ => return,
    });
}

/// Tells the system what is playing. Call on the UI thread.
pub fn media_changed(core: &Core) {
    let song = core.current_song();
    let (playing, position) = {
        let p = core.player.lock().unwrap();
        (p.playing, p.position)
    };
    let cover = song.as_ref().and_then(|s| core.cover_file(s)).map(|f| format!("file://{}", f.display()));
    CONTROLS.with_borrow_mut(|c| {
        let Some(c) = c else { return };
        let Some(s) = song else {
            let _ = c.set_playback(MediaPlayback::Stopped);
            return;
        };
        let _ = c.set_metadata(MediaMetadata {
            title: Some(&s.title),
            artist: Some(&s.artist),
            album: Some(&s.album),
            cover_url: cover.as_deref(),
            duration: Some(Duration::from_millis(s.duration_ms.max(0) as u64)),
        });
        let progress = Some(MediaPosition(Duration::from_secs_f64(position.max(0.0))));
        let _ = c.set_playback(if playing {
            MediaPlayback::Playing { progress }
        } else {
            MediaPlayback::Paused { progress }
        });
    });
}
