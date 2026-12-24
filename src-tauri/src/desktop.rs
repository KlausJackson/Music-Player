//! Desktop only: tray icon, media keys / system media controls, always-on-top mini player.

use crate::{engine::Cmd, App};
use souvlaki::{
    MediaControlEvent as Ev, MediaControls, MediaMetadata, MediaPlayback, MediaPosition,
    PlatformConfig, SeekDirection,
};
use std::{cell::RefCell, time::Duration};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent,
};

thread_local! {
    // The system APIs behind this must stay on the main thread.
    static CONTROLS: RefCell<Option<MediaControls>> = const { RefCell::new(None) };
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "show", "Open Music Player", true, None::<&str>)?,
            &MenuItem::with_id(app, "toggle", "Play / Pause", true, None::<&str>)?,
            &MenuItem::with_id(app, "next", "Next", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Music Player")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|h, e| match e.id.as_ref() {
            "show" => show_main(h),
            "toggle" => h.state::<App>().engine.send(Cmd::Toggle),
            "next" => h.state::<App>().engine.send(Cmd::Next),
            _ => h.exit(0),
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    #[cfg(windows)]
    let hwnd = app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map(|h| h.0 as _);
    #[cfg(not(windows))]
    let hwnd = None;
    let config = PlatformConfig { dbus_name: "music_player", display_name: "Music Player", hwnd };
    match MediaControls::new(config) {
        Ok(mut c) => {
            let h = app.handle().clone();
            if let Err(e) = c.attach(move |ev| on_media_key(&h, ev)) {
                log::warn!("media keys unavailable: {e:?}");
            }
            CONTROLS.with_borrow_mut(|slot| *slot = Some(c));
        }
        Err(e) => log::warn!("media controls unavailable: {e:?}"),
    }
    Ok(())
}

fn on_media_key(h: &AppHandle, ev: Ev) {
    let app = h.state::<App>();
    let position = || app.player.lock().unwrap().position;
    let by = |dir, d: Duration| match dir {
        SeekDirection::Forward => position() + d.as_secs_f64(),
        SeekDirection::Backward => position() - d.as_secs_f64(),
    };
    app.engine.send(match ev {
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
        Ev::Raise => return show_main(h),
        Ev::Quit => return h.exit(0),
        _ => return,
    });
}

pub fn media_changed(h: &AppHandle) {
    let app = h.state::<App>();
    let song = app.current_song();
    let (playing, position) = {
        let p = app.player.lock().unwrap();
        (p.playing, p.position)
    };
    let cover = song.as_ref().filter(|s| s.has_cover).and_then(|s| crate::cover_file(h, s))
        .map(|f| format!("file://{}", f.display()));
    let _ = h.run_on_main_thread(move || {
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
        })
    });
}

pub fn show_main(h: &AppHandle) {
    if let Some(w) = h.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn on_window_event(w: &Window, e: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = e else { return };
    if w.label() != "main" {
        return;
    }
    let app = w.state::<App>();
    let keep = app.settings.lock().unwrap().keep_playing && app.player.lock().unwrap().playing;
    if keep {
        api.prevent_close();
        let _ = w.hide();
    } else {
        w.app_handle().exit(0);
    }
}

pub fn toggle_mini(h: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = h.get_webview_window("mini") {
        return w.close();
    }
    let (width, height) = (360.0, 96.0);
    let mut b = WebviewWindowBuilder::new(h, "mini", WebviewUrl::App("index.html".into()))
        .title("Mini player")
        .inner_size(width, height)
        .resizable(false)
        .maximizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true);
    if let Some(m) = h.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()) {
        let s = m.scale_factor();
        let (pos, size) = (m.position().to_logical::<f64>(s), m.size().to_logical::<f64>(s));
        b = b.position(pos.x + size.width - width - 24.0, pos.y + size.height - height - 72.0);
    }
    b.build().map(|_| ())
}
