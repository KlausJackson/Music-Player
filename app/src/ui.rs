//! The main window. All of this is dropped when the window closes; `core` plays on without it.

use crate::{
    art,
    core::Core,
    engine::Cmd,
    gen::{self, AppWindow, Choice, MenuEntry, Section, Tile},
    library::{self, Group, Playlist, Song, SongPatch},
    queue::Repeat,
    text::{self, fold, natural, or_unknown, plural, summary},
};
use slimui::{files, images::Thumbs, list::LazyModel};
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, Timer, VecModel};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::{Path, PathBuf},
    rc::{Rc, Weak},
    sync::Arc,
    time::Duration,
};

/// Pictures kept in memory. More than fit on any screen.
const COVERS: usize = 64;
/// Songs a Home section shows before "View all".
const SHORT: usize = 5;

/// What a list shows in each place, in logical pixels.
const ROW_COVER: f32 = 48.0;
const CARD_COVER: f32 = 56.0;
const BAR_COVER: f32 = 48.0;
const HOME_COVER: f32 = 148.0;
const TILE_COVER: f32 = 160.0;
const PAGE_COVER: f32 = 200.0;

pub const PRESETS: &[(&str, [f32; 10])] = &[
    ("Flat", [0.0; 10]),
    ("Bass boost", [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Treble boost", [0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 5.0, 6.0, 6.0]),
    ("Vocal boost", [-5.0, -4.0, -2.0, 3.0, 5.0, 6.0, 5.0, 3.0, 1.0, 0.0]),
    ("Vocal cut", [4.0, 3.0, 2.0, -2.0, -4.0, -5.0, -4.0, 2.0, 3.0, 4.0]),
    ("Rock", [4.0, 3.0, 2.0, 0.0, -1.0, 0.0, 2.0, 3.0, 4.0, 4.0]),
    ("Pop", [-1.0, 0.0, 2.0, 3.0, 3.0, 2.0, 0.0, -1.0, -1.0, -1.0]),
    ("Classical", [3.0, 2.0, 1.0, 0.0, -1.0, 0.0, 1.0, 2.0, 3.0, 3.0]),
    ("Jazz", [2.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 2.0]),
    ("Hip hop", [5.0, 4.0, 2.0, 1.0, 0.0, -1.0, -1.0, 0.0, 2.0, 3.0]),
    ("Electronic", [4.0, 3.0, 2.0, 0.0, -2.0, 0.0, 2.0, 3.0, 4.0, 4.0]),
];

const GENRES: &[&str] = &[
    "Alternative", "Ambient", "Blues", "Classical", "Country", "Dance", "Electronic", "Experimental",
    "Folk", "Funk", "Gospel", "Hip Hop", "Indie", "Instrumental", "Jazz", "Latin", "Metal", "Pop",
    "Punk", "R&B", "Reggae", "Rock", "Ska", "Soul", "Soundtrack", "Vocal", "World",
];

#[derive(Clone, Debug, PartialEq)]
enum Route {
    Home,
    /// Songs, or one of the groups.
    Library(Option<Group>),
    Search,
    Playlists,
    Settings,
    Section(String),
    Group(Group, String),
    Playlist(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Title,
    Artist,
    Added,
    Plays,
    Longest,
}

const SORTS: [(Sort, &str); 5] = [
    (Sort::Title, "Title"),
    (Sort::Artist, "Artist"),
    (Sort::Added, "Recently added"),
    (Sort::Plays, "Most played"),
    (Sort::Longest, "Longest"),
];

type Act = Box<dyn FnOnce(&Rc<Ui>)>;
type Answer<T> = Box<dyn FnOnce(&Rc<Ui>, T)>;

enum Asking {
    Text(Answer<String>),
    /// Songs to add to a playlist.
    Playlist(Vec<String>),
    Songs { all: Vec<String>, shown: Rc<RefCell<Vec<String>>>, picked: Rc<RefCell<Vec<String>>>, done: Answer<Vec<String>> },
    Details { id: String, genres: Vec<String>, tags: Vec<String> },
}

/// Songs shown in one place, as positions in `Ui::songs`.
struct List {
    rows: Rc<RefCell<Vec<usize>>>,
    model: Rc<LazyModel<gen::Song>>,
}

/// A tile before its picture is needed.
struct Card {
    kind: &'static str,
    id: String,
    name: String,
    detail: String,
    pinned: bool,
    /// The first song with a cover.
    cover: Option<String>,
}

struct Cards {
    all: Rc<RefCell<Vec<Card>>>,
    model: Rc<LazyModel<Tile>>,
}

pub struct Ui {
    pub win: AppWindow,
    core: Arc<Core>,
    me: Weak<Ui>,
    songs: RefCell<Vec<Song>>,
    at: RefCell<HashMap<String, usize>>,
    playlists: RefCell<Vec<Playlist>>,
    history: RefCell<Vec<Route>>,
    sort: Cell<Sort>,
    lists: RefCell<HashMap<String, Rc<List>>>,
    cards: RefCell<HashMap<&'static str, Rc<Cards>>>,
    /// Queue entries behind the rows of the "queue" list.
    queue: RefCell<Vec<u64>>,
    thumbs: Rc<Thumbs>,
    /// The large cover of the open player. One takes as much memory as 40 in a list.
    big: Rc<Thumbs>,
    blanks: RefCell<HashMap<(String, u32), Image>>,
    menu: RefCell<Vec<Act>>,
    asking: RefCell<Option<Asking>>,
    toast: Timer,
    denied: Cell<bool>,
    scanned: Cell<usize>,
}

fn kind_name(g: Group) -> &'static str {
    match g {
        Group::Artist => "artist",
        Group::Genre => "genre",
        Group::Tag => "tag",
    }
}

fn group(kind: &str) -> Option<Group> {
    [Group::Artist, Group::Genre, Group::Tag].into_iter().find(|g| kind_name(*g) == kind)
}

fn names(s: &Song, g: Group) -> Vec<&str> {
    match g {
        Group::Artist => vec![&s.artist],
        Group::Genre => s.genres.iter().map(String::as_str).collect(),
        Group::Tag => s.tags.iter().map(String::as_str).collect(),
    }
}

fn joining(g: Group, name: &str) -> SongPatch {
    let name = Some(name.to_string());
    match g {
        Group::Artist => SongPatch { artist: name, ..Default::default() },
        Group::Genre => SongPatch { add_genre: name, ..Default::default() },
        Group::Tag => SongPatch { add_tag: name, ..Default::default() },
    }
}

fn leaving(g: Group, name: &str) -> SongPatch {
    let gone = Some(name.to_string());
    match g {
        Group::Artist => SongPatch { artist: Some(String::new()), ..Default::default() },
        Group::Genre => SongPatch { remove_genre: gone, ..Default::default() },
        Group::Tag => SongPatch { remove_tag: gone, ..Default::default() },
    }
}

fn strings<T: AsRef<str>>(list: impl IntoIterator<Item = T>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from_iter(list.into_iter().map(|s| s.as_ref().into())))
}

/// Fills in what both windows show about the current song.
pub fn show_player(to: &gen::Player, core: &Core, song: Option<&Song>) {
    let p = core.player.lock().unwrap();
    to.set_has_song(song.is_some());
    to.set_playing(p.playing);
    to.set_position(p.position as f32);
    to.set_duration(if p.duration > 0.0 {
        p.duration as f32
    } else {
        song.map_or(0.0, |s| s.duration_ms as f32 / 1000.0)
    });
    to.set_volume(p.volume);
    to.set_speed(p.speed);
    to.set_shuffle(p.shuffle);
    to.set_repeat(match p.repeat {
        Repeat::Off => 0,
        Repeat::All => 1,
        Repeat::One => 2,
    });
    if let Some(s) = song {
        to.set_title(s.title.as_str().into());
        to.set_artist(or_unknown(&s.artist).into());
        to.set_favorite(s.favorite);
    }
}

/// Buttons that work the same in both windows.
pub fn connect_player(to: &gen::Player, core: &Arc<Core>) {
    let send = |cmd: fn() -> Cmd| {
        let core = core.clone();
        move || core.engine.send(cmd())
    };
    to.on_toggle(send(|| Cmd::Toggle));
    to.on_next(send(|| Cmd::Next));
    to.on_previous(send(|| Cmd::Previous));
}

/// A song's cover right away, `px` wide.
#[cfg(not(target_os = "android"))]
pub fn cover_now(s: &Song, px: f32) -> Image {
    let bytes = if s.has_cover { library::cover(Path::new(&s.path)) } else { None };
    let found = bytes.and_then(|b| slimui::images::decode(&b, px as u32));
    found.map(Image::from_rgb8).unwrap_or_else(|| {
        let color = if s.artist.is_empty() { &s.title } else { &s.artist };
        art::draw(&format!("{}{}", s.artist, s.title), color, px as u32)
    })
}

pub fn theme_mode(core: &Core) -> i32 {
    match core.settings.lock().unwrap().theme.as_str() {
        "light" => 1,
        "dark" => 2,
        _ => 0,
    }
}

impl Ui {
    pub fn new(core: &Arc<Core>) -> Result<Rc<Self>, slint::PlatformError> {
        let win = AppWindow::new()?;
        let ui = Rc::new_cyclic(|me: &Weak<Self>| {
            let thumbs = |capacity| {
                let (reader, ready) = (core.clone(), me.clone());
                Thumbs::new(
                    capacity,
                    move |id| {
                        let path = reader.lib().song(id).ok()??.path;
                        library::cover(Path::new(&path))
                    },
                    move |id| {
                        if let Some(ui) = ready.upgrade() {
                            ui.cover_ready(id);
                        }
                    },
                )
            };
            Self {
                win,
                core: core.clone(),
                me: me.clone(),
                songs: Default::default(),
                at: Default::default(),
                playlists: Default::default(),
                history: RefCell::new(vec![Route::Home]),
                sort: Cell::new(Sort::Title),
                lists: Default::default(),
                cards: Default::default(),
                queue: Default::default(),
                thumbs: thumbs(COVERS),
                big: thumbs(1),
                blanks: Default::default(),
                menu: Default::default(),
                asking: Default::default(),
                toast: Timer::default(),
                denied: Cell::new(false),
                scanned: Cell::new(0),
            }
        });
        ui.connect();
        ui.win.global::<gen::Theme>().set_mode(theme_mode(core));
        if let Err(e) = crate::show::start(core) {
            ui.toast(&e);
        }
        crate::show::dress("main", slimui::themed!(crate::gen, ui.win));
        ui.win.global::<gen::View>().set_phone_device(cfg!(target_os = "android"));
        // The window reports only changes of its width, so tell it where it starts.
        ui.view().set_phone(cfg!(target_os = "android"));
        let me = ui.me.clone();
        Timer::single_shot(Duration::from_millis(50), move || {
            if let Some(ui) = me.upgrade() {
                ui.view().set_phone(ui.win.invoke_is_narrow());
            }
        });
        ui.reload();
        ui.player_changed(true);
        ui.show_settings();
        Ok(ui)
    }

    fn rc(&self) -> Rc<Self> {
        self.me.upgrade().expect("only called on a living window")
    }

    fn view(&self) -> gen::View<'_> {
        self.win.global()
    }

    fn ask(&self) -> gen::Ask<'_> {
        self.win.global()
    }

    /// Wraps a handler so it can be given to the window without keeping it alive.
    fn on<A>(&self, f: impl Fn(&Rc<Self>, A) + 'static) -> impl Fn(A) + 'static {
        let me = self.me.clone();
        move |a| {
            if let Some(ui) = me.upgrade() {
                f(&ui, a);
            }
        }
    }

    // ------------------------------------------------------------ connections

    fn connect(&self) {
        let v = self.view();
        let f = self.on(|ui, page: SharedString| ui.go(&page));
        v.on_go(f);
        let f = self.on(|ui, _: ()| ui.back());
        v.on_back(move || f(()));
        let f = self.on(|ui, (kind, id): (SharedString, SharedString)| ui.open(ui.route_of(&kind, &id)));
        v.on_open_tile(move |a, b| f((a, b)));
        let f = self.on(|ui, (kind, id, x, y): (SharedString, SharedString, f32, f32)| ui.tile_menu(&kind, &id, x, y));
        v.on_tile_menu(move |a, b, x, y| f((a, b, x, y)));
        let f = self.on(|ui, (list, i): (SharedString, i32)| ui.song_open(&list, i as usize));
        v.on_song_open(move |a, i| f((a, i)));
        let f = self.on(|ui, (list, i, x, y): (SharedString, i32, f32, f32)| ui.song_menu(&list, i as usize, x, y));
        v.on_song_menu(move |a, i, x, y| f((a, i, x, y)));
        let f = self.on(|ui, (list, i): (SharedString, i32)| {
            if let Some(s) = ui.song_in(&list, i as usize) {
                ui.favorite(&s);
            }
        });
        v.on_song_favorite(move |a, i| f((a, i)));
        let f = self.on(|ui, (list, from, to): (SharedString, i32, i32)| ui.song_move(&list, from as usize, to as usize));
        v.on_song_move(move |a, x, y| f((a, x, y)));
        let f = self.on(|ui, _: ()| ui.core.play(&ui.playable(), 0));
        v.on_play_all(move || f(()));
        let f = self.on(|ui, _: ()| ui.shuffle(&ui.playable()));
        v.on_shuffle_all(move || f(()));
        let f = self.on(|ui, (x, y): (f32, f32)| match ui.route() {
            Route::Group(g, name) => ui.tile_menu(kind_name(g), &name, x, y),
            Route::Playlist(id) => ui.tile_menu("playlist", &id, x, y),
            _ => {}
        });
        v.on_page_menu(move |x, y| f((x, y)));
        let f = self.on(|ui, (x, y): (f32, f32)| ui.sort_menu(x, y));
        v.on_sort_menu(move |x, y| f((x, y)));
        let f = self.on(|ui, _: ()| ui.add_songs());
        v.on_add_songs(move || f(()));
        let f = self.on(|ui, _: ()| ui.create());
        v.on_create(move || f(()));
        let f = self.on(|ui, _: ()| ui.import());
        v.on_import_playlist(move || f(()));
        let f = self.on(|ui, _: SharedString| ui.rebuild());
        v.on_search(f);
        let f = self.on(|ui, _: ()| {
            ui.view().set_now_open(true);
            ui.show_current();
        });
        v.on_open_now(move || f(()));
        let f = self.on(|ui, _: ()| ui.view().set_queue_open(true));
        v.on_open_queue(move || f(()));
        let f = self.on(|ui, _: ()| {
            ui.close_overlay();
        });
        v.on_close_overlay(move || f(()));
        let f = self.on(|ui, _: ()| {
            ui.confirm("Clear the queue?", "The songs stay in your library.", "Clear", |ui| {
                ui.core.engine.send(Cmd::Clear);
            });
        });
        v.on_clear_queue(move || f(()));
        let f = self.on(|ui, i: i32| {
            ui.view().set_menu_open(false);
            let mut all = ui.menu.take();
            if (i as usize) < all.len() {
                all.swap_remove(i as usize)(ui);
            }
            ui.win.invoke_focus_window();
        });
        v.on_menu_picked(f);
        let f = self.on(|ui, _: ()| {
            ui.view().set_menu_open(false);
            ui.menu.take();
            ui.win.invoke_focus_window();
        });
        v.on_menu_closed(move || f(()));
        let f = self.on(|ui, _: ()| ui.scan());
        v.on_scan(move || f(()));
        let f = self.on(|ui, _: ()| ui.add_folder());
        v.on_add_folder(move || f(()));
        let f = self.on(|ui, i: i32| {
            ui.core.save_settings(|s| {
                if let Some(h) = s.home.get_mut(i as usize) {
                    h.on = !h.on;
                }
            });
            ui.rebuild();
        });
        v.on_home_toggle(f);
        let f = self.on(|ui, (i, by): (i32, i32)| {
            ui.core.save_settings(|s| {
                let (a, b) = (i as usize, (i + by) as usize);
                if a < s.home.len() && b < s.home.len() {
                    s.home.swap(a, b);
                }
            });
            ui.rebuild();
        });
        v.on_home_move(move |i, by| f((i, by)));

        self.connect_playback();
        self.connect_dialogs();
        self.connect_settings();
        let f = self.me.clone();
        self.win.on_key(move |name| f.upgrade().is_some_and(|ui| ui.key(&name)));
    }

    fn connect_playback(&self) {
        let p = self.win.global::<gen::Player>();
        connect_player(&p, &self.core);
        let f = self.on(|ui, to: f32| ui.core.engine.send(Cmd::Seek(to as f64)));
        p.on_seek(f);
        let f = self.on(|ui, to: f32| ui.core.engine.send(Cmd::Volume(to)));
        p.on_set_volume(f);
        let before = Cell::new(1.0f32);
        let f = self.on(move |ui, _: ()| {
            let now = ui.core.player.lock().unwrap().volume;
            if now > 0.0 {
                before.set(now);
            }
            ui.core.engine.send(Cmd::Volume(if now > 0.0 { 0.0 } else { before.get() }));
        });
        p.on_mute(move || f(()));
        let f = self.on(|ui, to: f32| ui.core.engine.send(Cmd::Speed(to)));
        p.on_set_speed(f);
        let f = self.on(|ui, _: ()| {
            let on = ui.core.player.lock().unwrap().shuffle;
            ui.core.engine.send(Cmd::Shuffle(!on));
        });
        p.on_toggle_shuffle(move || f(()));
        let f = self.on(|ui, _: ()| {
            let next = match ui.core.player.lock().unwrap().repeat {
                Repeat::Off => Repeat::All,
                Repeat::All => Repeat::One,
                Repeat::One => Repeat::Off,
            };
            ui.core.engine.send(Cmd::Repeat(next));
        });
        p.on_cycle_repeat(move || f(()));
        let f = self.on(|ui, _: ()| {
            if let Some(s) = ui.current() {
                ui.favorite(&s);
            }
        });
        p.on_toggle_favorite(move || f(()));
        let f = self.on(|ui, (x, y): (f32, f32)| {
            if let Some(s) = ui.current() {
                let entries = ui.song_entries(&s);
                ui.show_menu(entries, x, y);
            }
        });
        p.on_menu(move |x, y| f((x, y)));
        let f = self.on(|ui, _: ()| {
            if let Some(s) = ui.current() {
                ui.open(Route::Group(Group::Artist, s.artist));
            }
        });
        p.on_open_artist(move || f(()));
        #[cfg(not(target_os = "android"))]
        p.on_toggle_mini(crate::desktop::toggle_mini);
    }

    fn connect_settings(&self) {
        let s = self.win.global::<gen::Settings>();
        let f = self.on(|ui, i: i32| {
            let Some(dir) = ui.core.settings.lock().unwrap().folders.get(i as usize).cloned() else { return };
            let title = format!("Remove “{dir}”?");
            let note = "Its songs disappear from the library. The files stay, and adding the folder again \
                        brings back edits and play counts.";
            ui.confirm(&title, note, "Remove", move |ui| {
                ui.core.save_settings(|s| s.folders.retain(|f| *f != dir));
                ui.show_settings();
                ui.scan();
            });
        });
        s.on_remove_folder(f);
        let set = |change: fn(&mut crate::core::Settings, bool)| {
            self.on(move |ui, on: bool| {
                ui.core.save_settings(|s| change(s, on));
                ui.show_settings();
            })
        };
        s.on_set_eq_on(set(|s, on| s.eq.enabled = on));
        s.on_set_replay_gain(set(|s, on| s.replay_gain = on));
        s.on_set_keep_playing(set(|s, on| s.keep_playing = on));
        s.on_set_keep_mini(set(|s, on| s.keep_mini = on));
        #[cfg(not(target_os = "android"))]
        {
            let f = self.on(|ui, on: bool| {
                ui.report(crate::desktop::set_autostart(on));
                ui.show_settings();
            });
            s.on_set_autostart(f);
        }
        let f = self.on(|ui, (i, v): (i32, f32)| {
            ui.core.save_settings(|s| {
                s.eq.enabled = true;
                s.eq.bands[i as usize % s.eq.bands.len()] = v;
                s.eq_preset = "Custom".into();
            });
            ui.show_settings();
        });
        s.on_set_band(move |i, v| f((i, v)));
        let f = self.on(|ui, name: SharedString| {
            if let Some((name, bands)) = PRESETS.iter().find(|p| name == p.0) {
                ui.core.save_settings(|s| {
                    s.eq.enabled = true;
                    s.eq.bands = *bands;
                    s.eq_preset = name.to_string();
                });
                ui.show_settings();
            }
        });
        s.on_set_preset(f);
        let f = self.on(|ui, mode: i32| {
            let name = ["system", "light", "dark"][mode.clamp(0, 2) as usize];
            ui.core.save_settings(|s| s.theme = name.into());
            ui.win.global::<gen::Theme>().set_mode(mode);
            ui.show_settings();
            #[cfg(not(target_os = "android"))]
            crate::desktop::restyle_mini();
        });
        s.on_set_theme(f);
        let f = self.on(|ui, i: i32| {
            // The first one stands for no theme.
            let name = (i as usize).checked_sub(1).and_then(|i| ui.core.themes.list().into_iter().nth(i));
            ui.use_theme(name.as_deref().unwrap_or(""));
        });
        s.on_use_theme(f);
        let f = self.on(|ui, _: ()| ui.import_theme());
        s.on_import_theme(move || f(()));
        let f = self.on(|ui, _: ()| ui.export_theme());
        s.on_export_theme(move || f(()));
        let f = self.on(|ui, _: ()| {
            let name = ui.core.settings.lock().unwrap().theme_file.clone();
            let note = "The app's own copy is deleted. The file you imported it from stays.";
            ui.confirm(&format!("Remove the theme “{name}”?"), note, "Remove", move |ui| {
                ui.report(ui.core.themes.remove(&name));
                ui.use_theme("");
            });
        });
        s.on_remove_theme(move || f(()));
    }

    fn use_theme(&self, name: &str) {
        let used = crate::show::wear(&self.core, name);
        self.report(used);
        self.show_settings();
    }

    fn import_theme(&self) {
        let me = self.me.clone();
        files::open(&self.win, "Import theme", "Theme", &["json"], move |picked| {
            let Some(ui) = me.upgrade() else { return };
            let Some(Some(file)) = ui.report(picked) else { return };
            let Some(name) = ui.report(ui.core.themes.import(&file.name, &file.bytes)) else { return };
            ui.use_theme(&name);
            let strange = crate::show::unknown();
            if !strange.is_empty() {
                ui.toast_for(&format!("The theme uses names this app doesn't know: {}", strange.join(", ")), 10);
            }
        });
    }

    fn export_theme(&self) {
        let name = self.core.settings.lock().unwrap().theme_file.clone();
        let Some(bytes) = self.report(self.core.themes.bytes(&name)) else { return };
        let me = self.me.clone();
        files::save(&self.win, "Save theme", &format!("{name}.json"), bytes, move |saved| {
            let Some(ui) = me.upgrade() else { return };
            if ui.report(saved).flatten().is_some() {
                ui.toast("Theme saved");
            }
        });
    }

    fn show_settings(&self) {
        let to = self.win.global::<gen::Settings>();
        let s = self.core.settings.lock().unwrap().clone();
        to.set_folders(strings(&s.folders));
        to.set_eq_on(s.eq.enabled);
        to.set_eq(ModelRc::new(VecModel::from(s.eq.bands.to_vec())));
        to.set_preset(s.eq_preset.into());
        if to.get_presets().row_count() == 0 {
            to.set_presets(strings(PRESETS.iter().map(|p| p.0)));
        }
        to.set_replay_gain(s.replay_gain);
        to.set_keep_playing(s.keep_playing);
        to.set_keep_mini(s.keep_mini);
        #[cfg(not(target_os = "android"))]
        to.set_autostart(crate::desktop::is_autostart());
        to.set_theme(theme_mode(&self.core));
        let themes = self.core.themes.list();
        to.set_theme_now(themes.iter().position(|n| *n == s.theme_file).map_or(0, |i| i as i32 + 1));
        to.set_themes(strings(std::iter::once("No theme".to_string()).chain(themes)));
    }

    /// Returns whether the key did something.
    fn key(&self, name: &str) -> bool {
        let seek = |by: f64| {
            let at = self.core.player.lock().unwrap().position;
            self.core.engine.send(Cmd::Seek(at + by));
            true
        };
        match name {
            "find" => self.go("search"),
            "toggle" => self.core.engine.send(Cmd::Toggle),
            "forward" => return seek(5.0),
            "backward" => return seek(-5.0),
            "escape" => return self.close_overlay(),
            "back" => {
                if !self.close_overlay() {
                    self.back();
                }
            }
            _ => return false,
        }
        true
    }

    /// Closes the topmost thing over the page, if there is one.
    fn close_overlay(&self) -> bool {
        let v = self.view();
        if v.get_queue_open() {
            v.set_queue_open(false);
        } else if v.get_now_open() {
            v.set_now_open(false);
            self.show_current();
        } else {
            return false;
        }
        true
    }

    // ------------------------------------------------------------ navigation

    fn route(&self) -> Route {
        self.history.borrow().last().cloned().unwrap_or(Route::Home)
    }

    fn route_of(&self, kind: &str, id: &str) -> Route {
        match group(kind) {
            Some(g) => Route::Group(g, id.into()),
            None => Route::Playlist(id.into()),
        }
    }

    pub fn go(&self, page: &str) {
        let (page, arg) = page.split_once('/').unwrap_or((page, ""));
        self.open(match page {
            "library" => Route::Library(group(arg)),
            "search" => Route::Search,
            "playlists" => Route::Playlists,
            "settings" => Route::Settings,
            "section" => Route::Section(arg.into()),
            _ => Route::Home,
        });
    }

    fn open(&self, to: Route) {
        while self.close_overlay() {}
        if self.route() == to {
            return;
        }
        let mut h = self.history.borrow_mut();
        if to == Route::Home {
            h.clear();
        }
        h.push(to);
        if h.len() > 50 {
            h.remove(1);
        }
        drop(h);
        self.arrive();
    }

    fn back(&self) {
        if self.history.borrow().len() > 1 {
            self.history.borrow_mut().pop();
            self.arrive();
        } else {
            #[cfg(target_os = "android")]
            slimui::android::to_background();
        }
    }

    fn arrive(&self) {
        let v = self.view();
        self.rebuild();
        v.set_visit(v.get_visit() + 1);
        // Nearly everything changes anyway, and nothing of the old page may stay behind.
        #[cfg(not(target_os = "android"))]
        slimui::window::repaint(self.win.window());
    }

    // ------------------------------------------------------------ library

    /// Reads songs and playlists again after something changed.
    pub fn reload(&self) {
        let (songs, lists) = {
            let lib = self.core.lib();
            (lib.songs(), lib.playlists())
        };
        match songs {
            Ok(s) => *self.songs.borrow_mut() = s,
            Err(e) => self.toast(&e.to_string()),
        }
        match lists {
            Ok(p) => *self.playlists.borrow_mut() = p,
            Err(e) => self.toast(&e.to_string()),
        }
        *self.at.borrow_mut() =
            self.songs.borrow().iter().enumerate().map(|(i, s)| (s.id.clone(), i)).collect();
        self.rebuild();
        self.show_queue();
        self.show_current();
    }

    fn reload_playlists(&self) {
        match self.core.lib().playlists() {
            Ok(p) => *self.playlists.borrow_mut() = p,
            Err(e) => return self.toast(&e.to_string()),
        }
        self.rebuild();
    }

    /// One song's play count or date changed.
    pub fn song_changed(&self, id: &str) {
        let Ok(Some(song)) = self.core.lib().song(id) else { return };
        let Some(i) = self.at.borrow().get(id).copied() else { return };
        self.songs.borrow_mut()[i] = song;
        match self.route() {
            // The order of these depends on what is played.
            Route::Home | Route::Section(_) => self.rebuild(),
            _ => self.refresh_song(id),
        }
    }

    fn song(&self, id: &str) -> Option<Song> {
        let i = *self.at.borrow().get(id)?;
        self.songs.borrow().get(i).cloned()
    }

    fn current(&self) -> Option<Song> {
        let id = self.core.player.lock().unwrap().song_id()?.to_string();
        self.song(&id)
    }

    fn places(&self, ids: &[String]) -> Vec<usize> {
        let at = self.at.borrow();
        ids.iter().filter_map(|id| at.get(id).copied()).collect()
    }

    fn sorted(&self, mut rows: Vec<usize>, by: Sort) -> Vec<usize> {
        let songs = self.songs.borrow();
        rows.sort_by_cached_key(|i| {
            let s = &songs[*i];
            let lead = if by == Sort::Artist { fold(&s.artist) } else { String::new() };
            // Largest first for everything that isn't text.
            let number = match by {
                Sort::Added => -s.added,
                Sort::Plays => -s.play_count,
                Sort::Longest => -s.duration_ms,
                Sort::Title | Sort::Artist => 0,
            };
            (number, Natural(lead), Natural(fold(&s.title)))
        });
        rows
    }

    /// Songs of a Home section, all of them.
    fn section(&self, id: &str) -> Vec<usize> {
        let songs = self.songs.borrow();
        let pick = |f: &dyn Fn(&Song) -> bool| (0..songs.len()).filter(|i| f(&songs[*i])).collect::<Vec<_>>();
        match id {
            "recent" => {
                let mut v = pick(&|s| s.last_played.is_some());
                v.sort_by_key(|i| -songs[*i].last_played.unwrap_or(0));
                v
            }
            "added" => self.sorted(pick(&|_| true), Sort::Added),
            "top" => self.sorted(pick(&|s| s.play_count > 0), Sort::Plays),
            _ => self.sorted(pick(&|s| s.favorite), Sort::Title),
        }
    }

    fn members(&self, g: Group, name: &str) -> Vec<usize> {
        let songs = self.songs.borrow();
        (0..songs.len()).filter(|i| names(&songs[*i], g).contains(&name)).collect()
    }

    fn groups(&self, g: Group) -> Vec<(String, Vec<usize>)> {
        let mut map: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, s) in self.songs.borrow().iter().enumerate() {
            for n in names(s, g) {
                map.entry(n.into()).or_default().push(i);
            }
        }
        let mut v: Vec<_> = map.into_iter().collect();
        v.sort_by_cached_key(|(n, _)| Natural(fold(n)));
        v
    }

    fn card(&self, kind: &'static str, id: &str, name: &str, rows: &[usize]) -> Card {
        let songs = self.songs.borrow();
        let all = || rows.iter().map(|i| &songs[*i]);
        Card {
            kind,
            id: id.into(),
            name: name.into(),
            detail: summary(all()),
            pinned: false,
            cover: all().find(|s| s.has_cover).map(|s| s.id.clone()),
        }
    }

    fn playlist_card(&self, p: &Playlist) -> Card {
        let rows = self.places(&p.song_ids);
        // The total length has no room below a cover; the playlist's own page shows it.
        let detail = plural(rows.len(), "song");
        Card { pinned: p.pinned, detail, ..self.card("playlist", &p.id, &p.name, &rows) }
    }

    // ------------------------------------------------------------ building the page

    /// Gives a named list its songs.
    fn fill(&self, name: &str, rows: Vec<usize>) -> ModelRc<gen::Song> {
        let old = self.lists.borrow().get(name).cloned();
        let list = old.unwrap_or_else(|| {
            let rows = Rc::new(RefCell::new(Vec::new()));
            let (me, r, n) = (self.me.clone(), rows.clone(), name.to_string());
            let model = LazyModel::new(0, move |i| {
                let at = r.borrow().get(i).copied();
                me.upgrade().zip(at).map(|(ui, at)| ui.row(&n, i, at)).unwrap_or_default()
            });
            let list = Rc::new(List { rows, model });
            self.lists.borrow_mut().insert(name.into(), list.clone());
            list
        });
        let n = rows.len();
        *list.rows.borrow_mut() = rows;
        list.model.reset(n);
        ModelRc::from(list.model.clone())
    }

    fn row(&self, list: &str, i: usize, at: usize) -> gen::Song {
        let songs = self.songs.borrow();
        let Some(s) = songs.get(at) else { return Default::default() };
        let current = {
            let p = self.core.player.lock().unwrap();
            if list == "queue" { p.index == i } else { p.song_id() == Some(&s.id) }
        };
        let plays = if list == "queue" || s.play_count == 0 {
            String::new()
        } else {
            plural(s.play_count as usize, "play")
        };
        gen::Song {
            title: s.title.as_str().into(),
            artist: or_unknown(&s.artist).into(),
            album: s.album.as_str().into(),
            plays: plays.into(),
            time: text::clock(s.duration_ms).into(),
            favorite: s.favorite,
            current,
            cover: self.song_cover(s, ROW_COVER),
        }
    }

    fn fill_cards(&self, name: &'static str, size: f32, cards: Vec<Card>) -> ModelRc<Tile> {
        let old = self.cards.borrow().get(name).cloned();
        let c = old.unwrap_or_else(|| {
            let all: Rc<RefCell<Vec<Card>>> = Default::default();
            let (me, a) = (self.me.clone(), all.clone());
            let model = LazyModel::new(0, move |i| {
                let a = a.borrow();
                me.upgrade().zip(a.get(i)).map(|(ui, c)| ui.tile(c, size)).unwrap_or_default()
            });
            let c = Rc::new(Cards { all, model });
            self.cards.borrow_mut().insert(name, c.clone());
            c
        });
        let n = cards.len();
        *c.all.borrow_mut() = cards;
        c.model.reset(n);
        ModelRc::from(c.model.clone())
    }

    fn tile(&self, c: &Card, size: f32) -> Tile {
        Tile {
            id: c.id.as_str().into(),
            kind: c.kind.into(),
            name: c.name.as_str().into(),
            detail: c.detail.as_str().into(),
            pinned: c.pinned,
            cover: self.cover(c.cover.as_deref(), &c.name, &c.name, size),
        }
    }

    /// Shows the current route. Called again whenever its contents may have changed.
    fn rebuild(&self) {
        let v = self.view();
        let route = self.route();
        self.show_library_state();
        let (page, tab) = match &route {
            Route::Home => ("home", "home"),
            Route::Library(_) => ("library", "library"),
            Route::Search => ("search", "search"),
            Route::Playlists => ("playlists", "playlists"),
            Route::Settings => ("settings", "settings"),
            Route::Section(_) => ("section", "home"),
            Route::Group(..) => ("group", "library"),
            Route::Playlist(_) => ("playlist", "playlists"),
        };
        v.set_can_reorder(matches!(route, Route::Playlist(_)));
        v.set_can_menu(match &route {
            Route::Playlist(_) => true,
            Route::Group(_, name) => !name.is_empty(),
            _ => false,
        });
        v.set_empty_title("".into());
        v.set_empty_text("".into());
        match route {
            Route::Home => self.build_home(),
            Route::Library(None) => {
                let sort = self.sort.get();
                let rows = self.sorted((0..self.songs.borrow().len()).collect(), sort);
                v.set_tab("songs".into());
                v.set_detail(summary(self.songs.borrow().iter()).into());
                v.set_sort(SORTS.iter().find(|s| s.0 == sort).map_or("", |s| s.1).into());
                v.set_songs(self.fill("page", rows));
            }
            Route::Library(Some(g)) => {
                let kind = kind_name(g);
                let groups = self.groups(g);
                v.set_tab(kind.into());
                v.set_detail(plural(groups.len(), kind).into());
                let cards = groups.iter().map(|(n, rows)| {
                    let shown = if g == Group::Artist { or_unknown(n) } else { n };
                    self.card(kind, n, shown, rows)
                });
                v.set_tiles(self.fill_cards("groups", CARD_COVER, cards.collect()));
            }
            Route::Search => self.build_search(),
            Route::Playlists => {
                let cards = self.playlists.borrow().iter().map(|p| self.playlist_card(p)).collect();
                v.set_tiles(self.fill_cards("playlists", TILE_COVER, cards));
            }
            Route::Settings => {}
            Route::Section(id) => {
                let rows = self.section(&id);
                self.collection(section_name(&id), rows);
            }
            Route::Group(g, name) => {
                let rows = self.sorted(self.members(g, &name), Sort::Title);
                v.set_empty_title("No songs here".into());
                v.set_empty_text(format!("Use “Add songs” to fill this {}.", kind_name(g)).into());
                self.collection(if g == Group::Artist { or_unknown(&name) } else { &name }, rows);
            }
            Route::Playlist(id) => {
                let found = self.playlists.borrow().iter().find(|p| p.id == id).cloned();
                match found {
                    Some(p) => {
                        v.set_empty_title("This playlist is empty".into());
                        v.set_empty_text("Use “Add songs” to pick from your library.".into());
                        self.collection(&p.name, self.places(&p.song_ids));
                    }
                    None => {
                        v.set_can_menu(false);
                        v.set_empty_title("Playlist not found".into());
                        self.collection("", vec![]);
                    }
                }
            }
        }
        v.set_section_tab(tab.into());
        v.set_page(page.into());
    }

    fn collection(&self, title: &str, rows: Vec<usize>) {
        let v = self.view();
        let card = self.card("", "", title, &rows);
        v.set_title(title.into());
        v.set_detail(card.detail.as_str().into());
        v.set_cover(self.cover(card.cover.as_deref(), title, title, self.page_cover()));
        v.set_songs(self.fill("page", rows));
    }

    fn build_home(&self) {
        let v = self.view();
        let layout = self.core.settings.lock().unwrap().home.clone();
        let split = layout.iter().position(|h| h.id == "playlists").unwrap_or(0);
        let build = |id: &str, on: bool, full: bool| {
            let rows = if full { self.section(id) } else { vec![] };
            let total = rows.len() as i32;
            let short = rows.into_iter().take(SHORT).collect();
            Section {
                id: id.into(),
                name: section_name(id).into(),
                on,
                total,
                songs: if full { self.fill(id, short) } else { Default::default() },
            }
        };
        let shown = |part: &[crate::core::HomeSection]| {
            let on = part.iter().filter(|h| h.on && h.id != "playlists");
            let all: Vec<_> = on.map(|h| build(&h.id, true, true)).filter(|s| s.total > 0).collect();
            ModelRc::new(VecModel::from(all))
        };
        v.set_home_above(shown(&layout[..split]));
        v.set_home_below(shown(&layout[split..]));
        let all: Vec<_> = layout.iter().map(|h| build(&h.id, h.on, false)).collect();
        v.set_home(ModelRc::new(VecModel::from(all)));
        let lists_on = layout.iter().any(|h| h.id == "playlists" && h.on);
        let cards = self.playlists.borrow().iter().take(if lists_on { 12 } else { 0 }).map(|p| self.playlist_card(p)).collect();
        v.set_home_playlists(self.fill_cards("home", HOME_COVER, cards));
    }

    fn build_search(&self) {
        let v = self.view();
        let query = v.get_query();
        let q = fold(query.trim());
        let words: Vec<&str> = q.split_whitespace().collect();
        let (mut rows, mut cards) = (vec![], vec![]);
        if !words.is_empty() {
            let hits = {
                let songs = self.songs.borrow();
                (0..songs.len()).filter(|i| text::matches(&songs[*i], &words)).collect()
            };
            rows = self.sorted(hits, Sort::Title);
            for (n, songs) in self.groups(Group::Artist) {
                if !n.is_empty() && fold(&n).contains(&q) && cards.len() < 8 {
                    let c = self.card("artist", &n, &n, &songs);
                    cards.push(Card { detail: format!("Artist, {}", plural(songs.len(), "song")), ..c });
                }
            }
            for p in self.playlists.borrow().iter().filter(|p| fold(&p.name).contains(&q)).take(8) {
                let c = self.playlist_card(p);
                cards.push(Card { detail: format!("Playlist, {}", plural(p.song_ids.len(), "song")), ..c });
            }
            if rows.is_empty() && cards.is_empty() {
                v.set_empty_title(format!("No matches for “{}”", query.trim()).into());
                v.set_empty_text("Accents don't matter: “da vu” finds “Đà Vũ”.".into());
            }
        }
        v.set_hits(self.fill_cards("hits", CARD_COVER, cards));
        v.set_songs(self.fill("page", rows));
    }

    fn show_library_state(&self) {
        let v = self.view();
        v.set_scanning(self.core.is_scanning());
        v.set_scanned(self.scanned.get() as i32);
        v.set_library(
            if !self.songs.borrow().is_empty() {
                "ok"
            } else if self.denied.get() {
                "denied"
            } else if self.core.is_scanning() {
                "scanning"
            } else {
                "empty"
            }
            .into(),
        );
    }

    // ------------------------------------------------------------ covers

    fn pixels(&self, logical: f32) -> u32 {
        (logical * self.win.window().scale_factor()).round() as u32
    }

    fn page_cover(&self) -> f32 {
        if self.view().get_phone() { 120.0 } else { PAGE_COVER }
    }

    /// As laid out by NowPlaying in player.slint. Covers are drawn without scaling, so the
    /// size has to be right.
    fn big_cover(&self) -> f32 {
        let size = self.win.window().size().to_logical(self.win.window().scale_factor());
        let (width, height) = (size.width, size.height);
        if self.view().get_phone() { (width - 48.0).min(height * 0.42) } else { (width * 0.42).min(height - 150.0) }
    }

    /// The cover of `song`, or a drawn one while it loads and if there is none.
    fn cover(&self, song: Option<&str>, shape: &str, color: &str, size: f32) -> Image {
        let px = self.pixels(size);
        let big = size > PAGE_COVER;
        if let Some(img) = song.and_then(|id| if big { self.big.get(id, px) } else { self.thumbs.get(id, px) }) {
            return img;
        }
        if big {
            return art::draw(shape, color, px);
        }
        let mut blanks = self.blanks.borrow_mut();
        if blanks.len() > COVERS {
            blanks.clear();
        }
        blanks.entry((format!("{color}\0{shape}"), px)).or_insert_with(|| art::draw(shape, color, px)).clone()
    }

    fn song_cover(&self, s: &Song, size: f32) -> Image {
        let color = if s.artist.is_empty() { &s.title } else { &s.artist };
        self.cover(s.has_cover.then_some(s.id.as_str()), &format!("{}{}", s.artist, s.title), color, size)
    }

    fn cover_ready(&self, id: &str) {
        self.refresh_song(id);
        for c in self.cards.borrow().values() {
            for (i, card) in c.all.borrow().iter().enumerate() {
                if card.cover.as_deref() == Some(id) {
                    c.model.changed(i);
                }
            }
        }
        if self.current().is_some_and(|s| s.id == id) {
            self.show_current();
        }
        // The large cover of an open collection.
        if matches!(self.route(), Route::Section(_) | Route::Group(..) | Route::Playlist(_)) {
            let v = self.view();
            let first = self.lists.borrow().get("page").and_then(|l| {
                let songs = self.songs.borrow();
                let rows = l.rows.borrow();
                rows.iter().map(|i| &songs[*i]).find(|s| s.has_cover).map(|s| s.id.clone())
            });
            if first.as_deref() == Some(id) {
                let title = v.get_title();
                v.set_cover(self.cover(Some(id), &title, &title, self.page_cover()));
            }
        }
        if let Some(Asking::Details { id: open, .. }) = &*self.asking.borrow() {
            if open == id {
                if let Some(s) = self.song(id) {
                    self.ask().set_cover(self.song_cover(&s, 84.0));
                }
            }
        }
    }

    /// Redraws a song wherever it is listed.
    fn refresh_song(&self, id: &str) {
        let Some(at) = self.at.borrow().get(id).copied() else { return };
        for l in self.lists.borrow().values() {
            for (i, r) in l.rows.borrow().iter().enumerate() {
                if *r == at {
                    l.model.changed(i);
                }
            }
        }
    }

    // ------------------------------------------------------------ player

    pub fn position_changed(&self) {
        let t = self.core.player.lock().unwrap().position;
        self.win.global::<gen::Player>().set_position(t as f32);
    }

    /// `song` is false when only something like the volume changed.
    pub fn player_changed(&self, song: bool) {
        let old = self.win.global::<gen::Player>().get_has_song();
        let now = self.current();
        show_player(&self.win.global(), &self.core, now.as_ref());
        if old && now.is_none() {
            self.view().set_now_open(false);
        }
        if song {
            self.show_current();
            for l in self.lists.borrow().values() {
                l.model.refresh();
            }
        }
        let same = {
            let p = self.core.player.lock().unwrap();
            let q = self.queue.borrow();
            p.queue.len() == q.len() && p.queue.iter().zip(q.iter()).all(|(a, b)| a.uid == *b)
        };
        if !same {
            self.show_queue();
        }
    }

    fn show_current(&self) {
        let p = self.win.global::<gen::Player>();
        let Some(s) = self.current() else { return };
        p.set_title(s.title.as_str().into());
        p.set_artist(or_unknown(&s.artist).into());
        p.set_favorite(s.favorite);
        p.set_cover(self.song_cover(&s, BAR_COVER));
        // Loaded only while it is on screen.
        let open = self.view().get_now_open();
        p.set_big_cover(if open { self.song_cover(&s, self.big_cover()) } else { Image::default() });
    }

    fn show_queue(&self) {
        let items = self.core.player.lock().unwrap().queue.clone();
        *self.queue.borrow_mut() = items.iter().map(|q| q.uid).collect();
        // A song that was hidden since keeps its place, so rows and queue entries stay in step.
        let rows: Vec<usize> = {
            let at = self.at.borrow();
            items.iter().map(|q| at.get(&q.song_id).copied().unwrap_or(usize::MAX)).collect()
        };
        let v = self.view();
        {
            let songs = self.songs.borrow();
            v.set_queue_detail(summary(rows.iter().filter_map(|i| songs.get(*i))).into());
        }
        v.set_queue(self.fill("queue", rows));
    }

    fn song_in(&self, list: &str, i: usize) -> Option<Song> {
        let at = *self.lists.borrow().get(list)?.rows.borrow().get(i)?;
        self.songs.borrow().get(at).cloned()
    }

    fn ids(&self, rows: &[usize]) -> Vec<String> {
        let songs = self.songs.borrow();
        rows.iter().filter_map(|i| songs.get(*i)).map(|s| s.id.clone()).collect()
    }

    /// What Play and Shuffle on this page refer to.
    fn playable(&self) -> Vec<String> {
        match self.route() {
            Route::Home => self.songs.borrow().iter().map(|s| s.id.clone()).collect(),
            _ => {
                let rows = self.lists.borrow().get("page").map(|l| l.rows.borrow().clone());
                self.ids(&rows.unwrap_or_default())
            }
        }
    }

    fn shuffle(&self, ids: &[String]) {
        if !ids.is_empty() {
            self.core.engine.send(Cmd::Shuffle(true));
            self.core.play(ids, rand::random_range(0..ids.len()));
        }
    }

    fn song_open(&self, list: &str, i: usize) {
        let Some(song) = self.song_in(list, i) else { return };
        let (index, id) = {
            let p = self.core.player.lock().unwrap();
            (p.index, p.song_id().map(String::from))
        };
        if list == "queue" {
            if index == i {
                self.core.engine.send(Cmd::Toggle);
            } else if let Some(uid) = self.queue.borrow().get(i) {
                self.core.engine.send(Cmd::Jump(*uid));
            }
        } else if id.as_deref() == Some(&song.id) {
            self.core.engine.send(Cmd::Toggle);
        } else {
            // A short Home section plays on into the songs behind "View all".
            let rows = match list {
                "page" => self.lists.borrow().get(list).map(|l| l.rows.borrow().clone()).unwrap_or_default(),
                section => self.section(section),
            };
            self.core.play(&self.ids(&rows), i);
        }
    }

    fn song_move(&self, list: &str, from: usize, to: usize) {
        if list == "queue" {
            if let Some(uid) = self.queue.borrow().get(from) {
                self.core.engine.send(Cmd::Move(*uid, to));
            }
            return;
        }
        let Route::Playlist(id) = self.route() else { return };
        let mut ids = self.playable();
        if from < ids.len() && to < ids.len() {
            let moved = ids.remove(from);
            ids.insert(to, moved);
            let done = self.core.lib().order_playlist(&id, &ids);
            self.report(done);
            self.reload_playlists();
        }
    }

    fn favorite(&self, s: &Song) {
        self.patch(&[s.id.clone()], &SongPatch { favorite: Some(!s.favorite), ..Default::default() });
    }

    /// Changes songs and shows the result everywhere.
    fn patch(&self, ids: &[String], p: &SongPatch) {
        let done = self.core.lib().update_songs(ids, p);
        self.report(done);
        self.reload();
        crate::media_changed(&self.core);
    }

    fn report<T, E: std::fmt::Display>(&self, r: Result<T, E>) -> Option<T> {
        r.map_err(|e| self.toast(&e.to_string())).ok()
    }

    // ------------------------------------------------------------ menus

    fn show_menu(&self, entries: Vec<(&str, &str, Act)>, x: f32, y: f32) {
        let icons = self.win.global::<gen::Icons>();
        let mut acts = vec![];
        let mut shown = vec![];
        for (label, icon, act) in entries {
            shown.push(MenuEntry { text: label.into(), icon: icons.invoke_get(icon.into()), danger: icon == "trash" });
            acts.push(act);
        }
        *self.menu.borrow_mut() = acts;
        let v = self.view();
        v.set_menu_entries(ModelRc::new(VecModel::from(shown)));
        v.set_menu_x(x);
        v.set_menu_y(y);
        v.set_menu_open(true);
    }

    fn song_entries(&self, s: &Song) -> Vec<(&'static str, &'static str, Act)> {
        let ids = vec![s.id.clone()];
        let (a, b, c, artist, id) = (ids.clone(), ids.clone(), ids, s.artist.clone(), s.id.clone());
        vec![
            ("Play next", "next", Box::new(move |ui| ui.enqueue(&a, true))),
            ("Add to queue", "queue", Box::new(move |ui| ui.enqueue(&b, false))),
            ("Add to playlist…", "plus", Box::new(move |ui| ui.ask_playlist(c))),
            ("Go to artist", "artist", Box::new(move |ui| ui.open(Route::Group(Group::Artist, artist)))),
            ("Song details…", "edit", Box::new(move |ui| ui.ask_details(&id))),
        ]
    }

    fn song_menu(&self, list: &str, i: usize, x: f32, y: f32) {
        let Some(s) = self.song_in(list, i) else { return };
        let mut entries = self.song_entries(&s);
        let (id, title) = (s.id.clone(), s.title.clone());
        if list == "queue" {
            let Some(uid) = self.queue.borrow().get(i).copied() else { return };
            entries.push(("Remove from queue", "close", Box::new(move |ui| {
                ui.confirm("Remove from queue?", &title, "Remove", move |ui| {
                    ui.core.engine.send(Cmd::Remove(uid));
                });
            })));
        } else if list == "page" {
            match self.route() {
                Route::Playlist(p) => entries.push((
                    "Remove from playlist",
                    "close",
                    Box::new(move |ui| {
                        ui.confirm("Remove from playlist?", &title, "Remove", move |ui| {
                            let done = ui.core.lib().remove_from_playlist(&p, &[id]);
                            ui.report(done);
                            ui.reload_playlists();
                        });
                    }),
                )),
                Route::Group(g, name) if !name.is_empty() => entries.push((
                    match g {
                        Group::Artist => "Remove from artist",
                        Group::Genre => "Remove from genre",
                        Group::Tag => "Remove from tag",
                    },
                    "close",
                    Box::new(move |ui| {
                        ui.confirm(&format!("Remove from “{name}”?"), &title, "Remove", move |ui| {
                            ui.patch(&[id], &leaving(g, &name));
                        });
                    }),
                )),
                _ => {}
            }
        }
        self.show_menu(entries, x, y);
    }

    /// The menu of a playlist, artist, genre or tag, from its tile or its own page.
    fn tile_menu(&self, kind: &str, id: &str, x: f32, y: f32) {
        let ids = match group(kind) {
            Some(g) => self.ids(&self.sorted(self.members(g, id), Sort::Title)),
            None => {
                let lists = self.playlists.borrow();
                let ids = lists.iter().find(|p| p.id == id).map(|p| p.song_ids.clone());
                ids.unwrap_or_default()
            }
        };
        let mut entries: Vec<(&str, &str, Act)> = vec![];
        if !ids.is_empty() {
            let (a, b, c) = (ids.clone(), ids.clone(), ids);
            entries.push(("Play", "play", Box::new(move |ui| ui.core.play(&a, 0))));
            entries.push(("Shuffle", "shuffle", Box::new(move |ui| ui.shuffle(&b))));
            entries.push(("Add to queue", "queue", Box::new(move |ui| ui.enqueue(&c, false))));
        }
        match group(kind) {
            Some(_) if id.is_empty() => {}
            Some(g) => self.group_entries(g, id, &mut entries),
            None => self.playlist_entries(id, &mut entries),
        }
        if !entries.is_empty() {
            self.show_menu(entries, x, y);
        }
    }

    fn playlist_entries(&self, id: &str, entries: &mut Vec<(&str, &str, Act)>) {
        let Some(p) = self.playlists.borrow().iter().find(|p| p.id == id).cloned() else { return };
        let (a, b, c, d) = (p.clone(), p.clone(), p.clone(), p.clone());
        entries.push(("Rename…", "edit", Box::new(move |ui| {
            ui.prompt("Rename playlist", &a.name, "Rename", move |ui, name| {
                let done = ui.core.lib().edit_playlist(&a.id, Some(&name), None);
                ui.report(done);
                ui.reload_playlists();
            });
        })));
        entries.push((if p.pinned { "Unpin" } else { "Pin to top" }, "pin", Box::new(move |ui| {
            let done = ui.core.lib().edit_playlist(&b.id, None, Some(!b.pinned));
            ui.report(done);
            ui.reload_playlists();
        })));
        entries.push(("Export…", "export", Box::new(move |ui| ui.export(&c))));
        entries.push(("Delete playlist", "trash", Box::new(move |ui| {
            ui.confirm(&format!("Delete “{}”?", d.name), "The songs stay in your library.", "Delete", move |ui| {
                let done = ui.core.lib().delete_playlist(&d.id);
                ui.report(done);
                ui.forget(|r| *r == Route::Playlist(d.id.clone()));
                ui.reload_playlists();
            });
        })));
    }

    fn group_entries(&self, g: Group, name: &str, entries: &mut Vec<(&str, &str, Act)>) {
        let (a, b) = (name.to_string(), name.to_string());
        let kind = kind_name(g);
        entries.push(("Rename…", "edit", Box::new(move |ui| {
            ui.prompt(&format!("Rename {kind}"), &a.clone(), "Rename", move |ui, to| {
                let done = ui.core.lib().rename_group(g, &a, Some(&to));
                ui.report(done);
                for r in ui.history.borrow_mut().iter_mut() {
                    if *r == Route::Group(g, a.clone()) {
                        *r = Route::Group(g, to.clone());
                    }
                }
                ui.reload();
                crate::media_changed(&ui.core);
            });
        })));
        let label = match g {
            Group::Artist => "Delete artist",
            Group::Genre => "Delete genre",
            Group::Tag => "Delete tag",
        };
        entries.push((label, "trash", Box::new(move |ui| {
            let note = if g == Group::Artist {
                "Its songs stay in your library and move to “Unknown artist”.".to_string()
            } else {
                format!("The {kind} is removed from its songs. The songs stay in your library.")
            };
            ui.confirm(&format!("Delete “{b}”?"), &note, "Delete", move |ui| {
                let done = ui.core.lib().rename_group(g, &b, None);
                ui.report(done);
                ui.forget(|r| *r == Route::Group(g, b.clone()));
                ui.reload();
                crate::media_changed(&ui.core);
            });
        })));
    }

    /// Drops pages that no longer exist, leaving the one open now if it is among them.
    fn forget(&self, gone: impl Fn(&Route) -> bool) {
        let here = gone(&self.route());
        self.history.borrow_mut().retain(|r| !gone(r));
        if here {
            self.arrive();
        }
    }

    fn sort_menu(&self, x: f32, y: f32) {
        let entries = SORTS.map(|(sort, label)| {
            let icon = if self.sort.get() == sort { "check" } else { "" };
            let act: Act = Box::new(move |ui| {
                ui.sort.set(sort);
                ui.rebuild();
            });
            (label, icon, act)
        });
        self.show_menu(entries.into(), x, y);
    }

    fn enqueue(&self, ids: &[String], next: bool) {
        self.core.enqueue(ids, next);
        self.toast(if next { "Playing next" } else { "Added to queue" });
    }

    // ------------------------------------------------------------ dialogs

    fn connect_dialogs(&self) {
        let a = self.ask();
        let f = self.on(|ui, _: ()| ui.close_dialog());
        a.on_closed(move || f(()));
        let f = self.on(|ui, value: SharedString| ui.answer(value.trim()));
        a.on_done(f);
        let f = self.on(|ui, id: SharedString| {
            let Some(Asking::Playlist(ids)) = ui.asking.take() else { return };
            ui.close_dialog();
            let done = ui.core.lib().add_to_playlist(&id, &ids);
            if ui.report(done).is_some() {
                ui.toast("Added to playlist");
            }
            ui.reload_playlists();
        });
        a.on_choose_playlist(f);
        let f = self.on(|ui, q: SharedString| {
            if let Some(Asking::Songs { all, shown, .. }) = &*ui.asking.borrow() {
                let q = fold(&q);
                let words: Vec<&str> = q.split_whitespace().collect();
                let hit = |id: &&String| ui.song(id).is_some_and(|s| text::matches(&s, &words));
                *shown.borrow_mut() = all.iter().filter(hit).cloned().collect();
            }
            ui.show_choices();
        });
        a.on_filter(f);
        let f = self.on(|ui, i: i32| {
            if let Some(Asking::Songs { shown, picked, .. }) = &*ui.asking.borrow() {
                let Some(id) = shown.borrow().get(i as usize).cloned() else { return };
                let mut picked = picked.borrow_mut();
                match picked.iter().position(|p| *p == id) {
                    Some(at) => {
                        picked.remove(at);
                    }
                    None => picked.push(id),
                }
                ui.ask().set_picked(picked.len() as i32);
            }
            if let Some(m) = ui.ask().get_choices().as_any().downcast_ref::<LazyModel<Choice>>() {
                m.changed(i as usize);
            }
        });
        a.on_toggle(f);
        let f = self.on(|ui, _: ()| {
            let a = ui.ask();
            if let Some((artist, title)) = text::guess_from_file(&a.get_path()) {
                a.set_song_artist(artist.into());
                a.set_song_title(title.into());
                a.set_guess("".into());
            }
        });
        a.on_use_guess(move || f(()));
        let f = self.on(|ui, (field, typed): (SharedString, SharedString)| ui.hint(&field, &typed));
        a.on_hint(move |x, y| f((x, y)));
        let f = self.on(|ui, (field, name): (SharedString, SharedString)| {
            ui.add_value(&field, &name);
            ui.hint("", "");
        });
        a.on_add(move |x, y| f((x, y)));
        let f = self.on(|ui, (field, i): (SharedString, i32)| {
            if let Some(Asking::Details { genres, tags, .. }) = &mut *ui.asking.borrow_mut() {
                let list = if field == "genre" { genres } else { tags };
                if (i as usize) < list.len() {
                    list.remove(i as usize);
                }
            }
            ui.show_values();
        });
        a.on_remove(move |x, i| f((x, i)));
    }

    fn close_dialog(&self) {
        self.asking.take();
        self.ask().set_kind("".into());
        self.win.invoke_focus_window();
    }

    fn open_dialog(&self, kind: &str, title: &str, what: Asking) {
        *self.asking.borrow_mut() = Some(what);
        let a = self.ask();
        a.set_title(title.into());
        a.set_kind(kind.into());
    }

    fn answer(&self, value: &str) {
        let Some(asked) = self.asking.take() else { return };
        let a = self.ask();
        // Read the form before closing, because closing empties it.
        let (title, artist, album) = (a.get_song_title(), a.get_song_artist(), a.get_song_album());
        self.close_dialog();
        let ui = self.rc();
        match asked {
            Asking::Text(done) => done(&ui, value.into()),
            Asking::Playlist(ids) => {
                let made = self.core.lib().create_playlist(value, &ids);
                if self.report(made).is_some() {
                    self.toast(&format!("Created “{value}”"));
                }
                self.reload_playlists();
            }
            Asking::Songs { picked, done, .. } => done(&ui, picked.take()),
            Asking::Details { id, genres, tags } => self.patch(
                &[id],
                &SongPatch {
                    title: Some(title.into()),
                    artist: Some(artist.into()),
                    album: Some(album.into()),
                    genres: Some(genres),
                    tags: Some(tags),
                    ..Default::default()
                },
            ),
        }
    }

    fn prompt(&self, title: &str, value: &str, action: &str, done: impl FnOnce(&Rc<Ui>, String) + 'static) {
        self.ask().set_value(value.into());
        self.ask().set_action(action.into());
        self.open_dialog("prompt", title, Asking::Text(Box::new(done)));
    }

    fn confirm(&self, title: &str, note: &str, action: &str, done: impl FnOnce(&Rc<Ui>) + 'static) {
        self.ask().set_text(note.into());
        self.ask().set_action(action.into());
        self.open_dialog("confirm", title, Asking::Text(Box::new(move |ui, _| done(ui))));
    }

    fn ask_playlist(&self, ids: Vec<String>) {
        let a = self.ask();
        let tile = |p: &Playlist| Tile {
            id: p.id.as_str().into(),
            name: p.name.as_str().into(),
            detail: plural(p.song_ids.len(), "song").into(),
            // In this dialog: already has all of them.
            pinned: ids.iter().all(|id| p.song_ids.contains(id)),
            ..Default::default()
        };
        let tiles: Vec<_> = self.playlists.borrow().iter().map(tile).collect();
        a.set_playlists(ModelRc::new(VecModel::from(tiles)));
        a.set_value("".into());
        self.open_dialog("playlist", "", Asking::Playlist(ids));
    }

    fn ask_songs(&self, title: &str, except: &[String], done: impl FnOnce(&Rc<Ui>, Vec<String>) + 'static) {
        let rows = self.sorted((0..self.songs.borrow().len()).collect(), Sort::Title);
        let skip: std::collections::HashSet<&String> = except.iter().collect();
        let all: Vec<String> = self.ids(&rows).into_iter().filter(|id| !skip.contains(id)).collect();
        let shown = Rc::new(RefCell::new(all.clone()));
        let picked: Rc<RefCell<Vec<String>>> = Default::default();
        self.ask().set_picked(0);
        self.open_dialog("pick", title, Asking::Songs { all, shown, picked, done: Box::new(done) });
        self.show_choices();
    }

    fn show_choices(&self) {
        let Some(Asking::Songs { all, shown, picked, .. }) = &*self.asking.borrow() else { return };
        let (me, s, p) = (self.me.clone(), shown.clone(), picked.clone());
        let n = shown.borrow().len();
        let model = LazyModel::new(n, move |i| {
            let id = s.borrow().get(i).cloned();
            let found = me.upgrade().zip(id).and_then(|(ui, id)| ui.song(&id));
            found.map_or_else(Default::default, |song| Choice {
                title: song.title.as_str().into(),
                artist: or_unknown(&song.artist).into(),
                on: p.borrow().contains(&song.id),
            })
        });
        self.ask().set_choices(model.into());
        self.ask().set_text(if all.is_empty() { "Every song is already here." } else { "No songs match." }.into());
    }

    fn ask_details(&self, id: &str) {
        let Some(s) = self.song(id) else { return };
        let a = self.ask();
        let facts = [
            Some(text::clock(s.duration_ms)),
            Some(format!("{:.1} MB", s.size as f64 / 1048576.0)),
            s.bitrate.map(|b| format!("{b} kbps")),
            s.sample_rate.map(|r| format!("{} kHz", r as f64 / 1000.0)),
            Some(plural(s.play_count as usize, "play")),
            Some(format!("added {}", text::day(s.added))),
            s.last_played.map(|t| format!("last played {}", text::day(t))),
        ];
        let guess = text::guess_from_file(&s.path).filter(|_| s.artist.is_empty());
        a.set_facts(facts.into_iter().flatten().collect::<Vec<_>>().join(" · ").into());
        a.set_guess(guess.map_or(String::new(), |(a, t)| format!("Use file name: {a}, {t}")).into());
        a.set_song_title(s.title.as_str().into());
        a.set_song_artist(s.artist.as_str().into());
        a.set_song_album(s.album.as_str().into());
        a.set_path(s.path.as_str().into());
        a.set_cover(self.song_cover(&s, 84.0));
        self.hint("", "");
        self.open_dialog("song", "", Asking::Details { id: s.id, genres: s.genres, tags: s.tags });
        self.show_values();
    }

    fn show_values(&self) {
        if let Some(Asking::Details { genres, tags, .. }) = &*self.asking.borrow() {
            self.ask().set_genres(strings(genres));
            self.ask().set_tags(strings(tags));
        }
    }

    fn known(&self, field: &str) -> Vec<String> {
        let Some(g) = group(field) else { return vec![] };
        let mut all: Vec<String> = self.groups(g).into_iter().map(|(n, _)| n).filter(|n| !n.is_empty()).collect();
        if g == Group::Genre {
            all.extend(GENRES.iter().map(|g| g.to_string()));
        }
        all
    }

    fn hint(&self, field: &str, typed: &str) {
        let q = fold(typed.trim());
        let mut hits: Vec<String> = vec![];
        if !q.is_empty() {
            for n in self.known(field) {
                let f = fold(&n);
                if f.contains(&q) && f != q && hits.len() < 6 && !hits.contains(&n) {
                    hits.push(n);
                }
            }
        }
        self.ask().set_hint_for(field.into());
        self.ask().set_hints(strings(hits));
    }

    fn add_value(&self, field: &str, typed: &str) {
        let typed = typed.trim();
        if typed.is_empty() {
            return;
        }
        // Reuse the spelling that is already in the library.
        let known = self.known(field).into_iter().find(|n| n.to_lowercase() == typed.to_lowercase());
        let name = known.unwrap_or_else(|| typed.into());
        if let Some(Asking::Details { genres, tags, .. }) = &mut *self.asking.borrow_mut() {
            let list = if field == "genre" { genres } else { tags };
            if !list.contains(&name) {
                list.push(name);
            }
        }
        self.show_values();
    }

    fn create(&self) {
        match self.route() {
            Route::Library(Some(g)) => {
                self.prompt(&format!("New {}", kind_name(g)), "", "Choose songs", move |ui, name| {
                    ui.ask_songs(&format!("Add songs to “{name}”"), &[], move |ui, ids| {
                        ui.patch(&ids, &joining(g, &name));
                        ui.open(Route::Group(g, name));
                    });
                });
            }
            _ => self.prompt("New playlist", "", "Create", |ui, name| {
                let made = ui.core.lib().create_playlist(&name, &[]);
                if let Some(id) = ui.report(made) {
                    ui.reload_playlists();
                    ui.open(Route::Playlist(id));
                }
            }),
        }
    }

    fn add_songs(&self) {
        let title = format!("Add songs to “{}”", self.view().get_title());
        match self.route() {
            Route::Playlist(id) => {
                let has = self.playable();
                self.ask_songs(&title, &has, move |ui, ids| {
                    let done = ui.core.lib().add_to_playlist(&id, &ids);
                    ui.report(done);
                    ui.reload_playlists();
                });
            }
            Route::Group(g, name) => {
                let has = self.playable();
                self.ask_songs(&title, &has, move |ui, ids| ui.patch(&ids, &joining(g, &name)));
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ files

    fn import(&self) {
        let me = self.me.clone();
        files::open(&self.win, "Import playlist", "Playlist", &["m3u8", "m3u"], move |picked| {
            let Some(ui) = me.upgrade() else { return };
            let Some(Some(file)) = ui.report(picked) else { return };
            let dir: Option<PathBuf> = file.path.as_deref().and_then(Path::parent).map(Into::into);
            let made = ui.core.lib().import_m3u(&file.name, dir.as_deref(), &file.bytes);
            let Some(made) = ui.report(made) else { return };
            ui.reload_playlists();
            ui.open(Route::Playlist(made.id));
            if !made.skipped.is_empty() {
                let n = made.skipped.len();
                let first = made.skipped.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
                let more = if n > 3 { format!(" and {} more", n - 3) } else { String::new() };
                ui.toast_for(&format!("{} not in your library: {first}{more}", plural(n, "song")), 10);
            }
        });
    }

    fn export(&self, p: &Playlist) {
        let text = self.core.lib().export_m3u(&p.id);
        let Some(text) = self.report(text) else { return };
        let safe: String = p.name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect();
        let me = self.me.clone();
        files::save(&self.win, "Export playlist", &format!("{safe}.m3u8"), text.into_bytes(), move |saved| {
            let Some(ui) = me.upgrade() else { return };
            if ui.report(saved).flatten().is_some() {
                ui.toast("Playlist exported");
            }
        });
    }

    fn add_folder(&self) {
        let me = self.me.clone();
        files::folder(&self.win, "Choose music folder", move |dir| {
            let Some(ui) = me.upgrade() else { return };
            if let Some(dir) = ui.report(dir).flatten() {
                ui.core.save_settings(|s| s.folders.push(dir.to_string_lossy().into_owned()));
                ui.show_settings();
                ui.scan();
            }
        });
    }

    /// Looks for songs, asking for access first where the system wants that.
    pub fn scan(&self) {
        #[cfg(not(target_os = "android"))]
        self.scan_now(true);
        #[cfg(target_os = "android")]
        {
            let me = self.me.clone();
            crate::android::request_access(move |ok| {
                if let Some(ui) = me.upgrade() {
                    ui.scan_now(ok);
                }
            });
        }
    }

    fn scan_now(&self, allowed: bool) {
        self.denied.set(!allowed);
        self.scanned.set(0);
        if allowed {
            self.core.scan();
        }
        self.show_library_state();
    }

    pub fn scan_progress(&self, n: usize) {
        self.scanned.set(n);
        self.show_library_state();
    }

    /// `quiet` says nothing if nothing changed.
    pub fn scan_done(&self, result: Result<library::ScanResult, String>, quiet: bool) {
        let Some(r) = self.report(result) else { return self.show_library_state() };
        self.reload();
        let mut parts = vec![];
        if r.added > 0 {
            parts.push(plural(r.added, "new song"));
        }
        if r.missing > 0 {
            parts.push(format!("{} not found", plural(r.missing, "file")));
        }
        if !parts.is_empty() {
            self.toast(&parts.join(", "));
        } else if !quiet {
            self.toast(&format!("Up to date: {}", plural(r.total, "song")));
        }
    }

    pub fn toast(&self, text: &str) {
        self.toast_for(text, 4);
    }

    fn toast_for(&self, text: &str, secs: u64) {
        self.view().set_toast(text.into());
        let me = self.me.clone();
        self.toast.start(slint::TimerMode::SingleShot, Duration::from_secs(secs), move || {
            if let Some(ui) = me.upgrade() {
                ui.view().set_toast("".into());
            }
        });
    }
}

fn section_name(id: &str) -> &'static str {
    match id {
        "playlists" => "Playlists",
        "recent" => "Recently played",
        "added" => "Recently added",
        "top" => "Most played",
        _ => "Favorites",
    }
}

/// Folded text that sorts numbers by value.
#[derive(PartialEq, Eq)]
struct Natural(String);

impl Ord for Natural {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        natural(&self.0, &o.0)
    }
}

impl PartialOrd for Natural {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
