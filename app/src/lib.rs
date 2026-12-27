//! Music Player. `core` plays music, `ui` is the window on top of it.

mod art;
mod core;
mod decode;
mod dsp;
mod engine;
mod library;
mod m3u;
mod queue;
mod show;
mod sound;
mod text;
mod ui;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;
/// The Flutter version, whose data only exists on computers.
#[cfg_attr(target_os = "android", allow(dead_code))]
mod hive;

/// Generated from `ui/*.slint`.
mod gen {
    #![allow(clippy::all)]
    slint::include_modules!();
}

#[cfg(target_os = "android")]
use android as system;
#[cfg(not(target_os = "android"))]
use desktop as system;

pub(crate) use system::media_changed;

#[cfg(not(target_os = "android"))]
pub use desktop::run;

use crate::core::News;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

thread_local! {
    /// The open window, if there is one.
    static UI: RefCell<Option<Rc<ui::Ui>>> = const { RefCell::new(None) };
    /// The first scan after starting stays quiet when nothing changed.
    static QUIET: Cell<bool> = const { Cell::new(true) };
}

fn ui() -> Option<Rc<ui::Ui>> {
    UI.with_borrow(Clone::clone)
}

/// Passes on what the player reports. Called on any thread.
fn news(n: News) {
    // Without an activity there is no UI thread, but the notification must stay right.
    #[cfg(target_os = "android")]
    if let (News::Player { song: true }, Some(core)) = (&n, core::Core::get()) {
        media_changed(&core);
    }
    slimui::on_ui(move || {
        let Some(core) = core::Core::get() else { return };
        #[cfg(not(target_os = "android"))]
        if let News::Player { song: true } = n {
            media_changed(&core);
        }
        system::on_news(&core, &n);
        if let News::Player { .. } = n {
            show::play(&core);
        }
        if let News::ScanDone(_) = n {
            // Songs may have got other titles, or be gone.
            media_changed(&core);
        }
        let Some(ui) = ui() else { return };
        match n {
            News::Player { song } => ui.player_changed(song),
            News::Position => ui.position_changed(),
            News::Song(id) => ui.song_changed(&id),
            News::Scanned(n) => ui.scan_progress(n),
            News::ScanDone(r) => ui.scan_done(r, QUIET.replace(false)),
            News::Problem(text) => ui.toast(&text),
        }
    });
}

/// Opens the main window.
fn open(core: &Arc<core::Core>) -> Result<Rc<ui::Ui>, slint::PlatformError> {
    let ui = ui::Ui::new(core)?;
    UI.set(Some(ui.clone()));
    core.set_visible(true);
    show::play(core);
    Ok(ui)
}
