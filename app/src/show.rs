//! Themes, and the effects in them that move with the music. Without such a theme, or while
//! nothing plays, nothing here runs.

use crate::{core::Core, sound::{Ear, NAMES}};
use slimui::theme::{Skin, Theme};
use slint::{Timer, TimerMode};
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc, time::Duration};

#[derive(Default)]
struct Show {
    theme: Option<Rc<Theme>>,
    /// One for every open window.
    skins: HashMap<&'static str, Rc<Skin>>,
    ear: Option<Ear>,
}

thread_local! {
    static SHOW: RefCell<Show> = RefCell::default();
    static CLOCK: Timer = Timer::default();
}

/// Loads the theme from the settings, unless there already is one.
pub fn start(core: &Core) -> Result<(), String> {
    let name = core.settings.lock().unwrap().theme_file.clone();
    if name.is_empty() || SHOW.with_borrow(|s| s.theme.is_some()) {
        return Ok(());
    }
    let theme = core.themes.load(&name)?;
    SHOW.with_borrow_mut(|s| s.theme = Some(theme));
    Ok(())
}

/// Changes the theme of all windows and remembers it. An empty name takes it off.
pub fn wear(core: &Arc<Core>, name: &str) -> Result<(), String> {
    let theme = if name.is_empty() { None } else { Some(core.themes.load(name)?) };
    core.save_settings(|s| s.theme_file = name.into());
    let skins: Vec<_> = SHOW.with_borrow_mut(|s| {
        s.theme = theme.clone();
        s.skins.values().cloned().collect()
    });
    for skin in skins {
        skin.wear(theme.as_ref());
    }
    #[cfg(not(target_os = "android"))]
    crate::desktop::restyle_mini();
    CLOCK.with(Timer::stop);
    play(core);
    Ok(())
}

/// Names in the theme that mean nothing here.
pub fn unknown() -> Vec<String> {
    let theme = SHOW.with_borrow(|s| s.theme.clone());
    theme.map_or(vec![], |t| t.unknown(NAMES).into_iter().map(Into::into).collect())
}

/// Puts the theme on a new window.
pub fn dress(window: &'static str, skin: Skin) {
    let skin = Rc::new(skin);
    let theme = SHOW.with_borrow_mut(|s| {
        s.skins.insert(window, skin.clone());
        s.theme.clone()
    });
    if theme.is_some() {
        skin.wear(theme.as_ref());
    }
}

/// Call when that window is gone.
pub fn undress(window: &str) {
    SHOW.with_borrow_mut(|s| s.skins.remove(window));
}

/// Starts the effects if there is something to show. They stop by themselves.
pub fn play(core: &Arc<Core>) {
    let fps = SHOW.with_borrow(|s| {
        let theme = s.theme.as_ref().filter(|t| t.has_effects() && !s.skins.is_empty())?;
        Some(theme.fps)
    });
    let playing = core.player.lock().unwrap().playing;
    let (Some(fps), true) = (fps, playing && core.is_visible()) else { return };
    CLOCK.with(|c| {
        if !c.running() {
            let core = core.clone();
            c.start(TimerMode::Repeated, Duration::from_micros(1_000_000 / fps as u64), move || frame(&core));
        }
    });
}

fn frame(core: &Core) {
    let (signals, still, skins) = SHOW.with_borrow_mut(|s| {
        let ear = s.ear.get_or_insert_default();
        let signals = ear.hear(core);
        (signals, ear.is_still(), s.skins.values().cloned().collect::<Vec<_>>())
    });
    // Outside the borrow: windows may call back.
    for skin in &skins {
        skin.tick(&signals);
    }
    if still || skins.is_empty() || !core.is_visible() {
        CLOCK.with(Timer::stop);
        SHOW.with_borrow_mut(|s| s.ear = None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_themes_work() {
        let mut seen = 0;
        for f in std::fs::read_dir("../themes").unwrap().flatten() {
            let theme = Theme::read(&std::fs::read(f.path()).unwrap()).unwrap_or_else(|e| panic!("{:?}: {e}", f.path()));
            assert_eq!(theme.unknown(NAMES), Vec::<&str>::new(), "{:?}", f.path());
            assert!(theme.has_effects());
            seen += 1;
        }
        assert!(seen > 0);
    }
}
