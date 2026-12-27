//! The music library: SQLite storage, folder scanning and playlists.

use crate::{engine::QueueSong, hive::OldData};
use lofty::{
    file::{AudioFile, TaggedFileExt},
    picture::PictureType,
    tag::ItemKey,
};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

type Res<T> = rusqlite::Result<T>;

pub const EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "aac", "ogg", "oga", "opus", "m4a", "m4b", "aif", "aiff",
];

#[derive(Clone, Debug, Default)]
pub struct Song {
    pub id: String,
    pub path: String,
    pub title: String,
    /// Empty when unknown.
    pub artist: String,
    pub album: String,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub duration_ms: i64,
    pub size: i64,
    pub bitrate: Option<i64>,
    pub sample_rate: Option<i64>,
    pub has_cover: bool,
    pub added: i64,
    pub last_played: Option<i64>,
    pub play_count: i64,
    pub favorite: bool,
}

#[derive(Clone, Debug)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub pinned: bool,
    pub song_ids: Vec<String>,
}

/// Changes to one or many songs. Missing fields stay as they are.
#[derive(Clone, Debug, Default)]
pub struct SongPatch {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genres: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
    pub favorite: Option<bool>,
    pub add_genre: Option<String>,
    pub remove_genre: Option<String>,
    pub add_tag: Option<String>,
    pub remove_tag: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Artist,
    Genre,
    Tag,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScanResult {
    pub total: usize,
    pub added: usize,
    pub missing: usize,
}

pub struct Imported {
    pub id: String,
    /// Entries that are not in the library.
    pub skipped: Vec<String>,
}

/// What a scan reads from a file.
struct Meta {
    title: String,
    artist: String,
    album: String,
    genres: Vec<String>,
    duration_ms: i64,
    bitrate: Option<i64>,
    sample_rate: Option<i64>,
    gain: Option<f32>,
    has_cover: bool,
}

pub struct Library {
    db: Connection,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn json(v: &[String]) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "[]".into())
}

fn clean(list: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in list {
        let s = s.trim();
        if !s.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(s)) {
            out.push(s.to_string());
        }
    }
    out
}

const SONG_COLS: &str = "id, path, title, artist, album, genres, tags, duration_ms, size, bitrate, \
     sample_rate, has_cover, added, last_played, play_count, favorite";

fn song_row(r: &Row) -> Res<Song> {
    let list = |s: String| serde_json::from_str(&s).unwrap_or_default();
    Ok(Song {
        id: r.get(0)?,
        path: r.get(1)?,
        title: r.get(2)?,
        artist: r.get(3)?,
        album: r.get(4)?,
        genres: list(r.get(5)?),
        tags: list(r.get(6)?),
        duration_ms: r.get(7)?,
        size: r.get(8)?,
        bitrate: r.get(9)?,
        sample_rate: r.get(10)?,
        has_cover: r.get(11)?,
        added: r.get(12)?,
        last_played: r.get(13)?,
        play_count: r.get(14)?,
        favorite: r.get(15)?,
    })
}

impl Library {
    pub fn open(path: &Path) -> Res<Self> {
        Self::init(Connection::open(path)?)
    }

    fn init(db: Connection) -> Res<Self> {
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA cache_size = -512;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS songs (
                id TEXT PRIMARY KEY,
                path TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                artist TEXT NOT NULL DEFAULT '',
                album TEXT NOT NULL DEFAULT '',
                genres TEXT NOT NULL DEFAULT '[]',
                tags TEXT NOT NULL DEFAULT '[]',
                duration_ms INTEGER NOT NULL DEFAULT 0,
                size INTEGER NOT NULL DEFAULT 0,
                mtime INTEGER NOT NULL DEFAULT 0,
                bitrate INTEGER,
                sample_rate INTEGER,
                gain REAL,
                has_cover INTEGER NOT NULL DEFAULT 0,
                added INTEGER NOT NULL,
                last_played INTEGER,
                play_count INTEGER NOT NULL DEFAULT 0,
                favorite INTEGER NOT NULL DEFAULT 0,
                edited INTEGER NOT NULL DEFAULT 0,
                missing INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS playlists (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                pinned INTEGER NOT NULL DEFAULT 0,
                updated INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS playlist_songs (
                playlist_id TEXT NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
                song_id TEXT NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
                pos INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, song_id)
             );
             CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )?;
        Ok(Self { db })
    }

    // -------------------------------------------------------- key/value

    pub fn get<T: for<'a> Deserialize<'a>>(&self, key: &str) -> Option<T> {
        self.db
            .query_row("SELECT value FROM kv WHERE key = ?1", [key], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn set<T: Serialize>(&self, key: &str, value: &T) -> Res<()> {
        let v = serde_json::to_string(value).unwrap_or_default();
        self.db.execute("INSERT OR REPLACE INTO kv VALUES (?1, ?2)", [key, &v])?;
        Ok(())
    }

    // -------------------------------------------------------- songs

    pub fn songs(&self) -> Res<Vec<Song>> {
        self.db
            .prepare(&format!("SELECT {SONG_COLS} FROM songs WHERE missing = 0"))?
            .query_map([], song_row)?
            .collect()
    }

    pub fn song(&self, id: &str) -> Res<Option<Song>> {
        self.db
            .query_row(&format!("SELECT {SONG_COLS} FROM songs WHERE id = ?1"), [id], song_row)
            .optional()
    }

    /// Resolves ids for the player, keeping their order and dropping unknown ones.
    pub fn queue_songs(&self, ids: &[String]) -> Res<Vec<QueueSong>> {
        let mut q = self.db.prepare("SELECT path, gain FROM songs WHERE id = ?1 AND missing = 0")?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let row = q.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get(1)?))).optional()?;
            if let Some((path, gain)) = row {
                out.push(QueueSong { id: id.clone(), path: path.into(), gain });
            }
        }
        Ok(out)
    }

    pub fn update_songs(&mut self, ids: &[String], p: &SongPatch) -> Res<()> {
        let tx = self.db.transaction()?;
        for id in ids {
            let Some(mut s) = tx
                .query_row(&format!("SELECT {SONG_COLS} FROM songs WHERE id = ?1"), [id], song_row)
                .optional()?
            else {
                continue;
            };
            let before = (s.title.clone(), s.artist.clone(), s.album.clone(), s.genres.clone());
            if let Some(t) = p.title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                s.title = t.into();
            }
            if let Some(a) = &p.artist {
                s.artist = a.trim().into();
            }
            if let Some(a) = &p.album {
                s.album = a.trim().into();
            }
            if let Some(g) = &p.genres {
                s.genres = g.clone();
            }
            if let Some(t) = &p.tags {
                s.tags = t.clone();
            }
            s.genres.extend(p.add_genre.clone());
            s.tags.extend(p.add_tag.clone());
            s.genres.retain(|g| Some(g) != p.remove_genre.as_ref());
            s.tags.retain(|t| Some(t) != p.remove_tag.as_ref());
            s.favorite = p.favorite.unwrap_or(s.favorite);
            s.genres = clean(s.genres);
            s.tags = clean(s.tags);
            // `edited` stops a rescan from putting the file's own metadata back.
            let edited = before != (s.title.clone(), s.artist.clone(), s.album.clone(), s.genres.clone());
            tx.execute(
                "UPDATE songs SET title = ?2, artist = ?3, album = ?4, genres = ?5, tags = ?6,
                    favorite = ?7, edited = edited OR ?8 WHERE id = ?1",
                params![id, s.title, s.artist, s.album, json(&s.genres), json(&s.tags), s.favorite, edited],
            )?;
        }
        tx.commit()
    }

    /// Renames an artist, genre or tag everywhere; `to: None` removes it from its songs.
    /// Never deletes songs.
    pub fn rename_group(&mut self, group: Group, from: &str, to: Option<&str>) -> Res<()> {
        let ids: Vec<String> = self
            .songs()?
            .into_iter()
            .filter(|s| match group {
                Group::Artist => s.artist == from,
                Group::Genre => s.genres.iter().any(|g| g == from),
                Group::Tag => s.tags.iter().any(|t| t == from),
            })
            .map(|s| s.id)
            .collect();
        let (from, to) = (Some(from.to_string()), to.map(|t| t.trim().to_string()));
        let patch = match group {
            Group::Artist => SongPatch { artist: Some(to.unwrap_or_default()), ..Default::default() },
            Group::Genre if to == from => return Ok(()),
            Group::Tag if to == from => return Ok(()),
            Group::Genre => SongPatch { remove_genre: from, add_genre: to, ..Default::default() },
            Group::Tag => SongPatch { remove_tag: from, add_tag: to, ..Default::default() },
        };
        self.update_songs(&ids, &patch)
    }

    pub fn mark_started(&self, id: &str) -> Res<()> {
        self.db.execute("UPDATE songs SET last_played = ?2 WHERE id = ?1", params![id, now()])?;
        Ok(())
    }

    pub fn mark_played(&self, id: &str) -> Res<()> {
        self.db.execute("UPDATE songs SET play_count = play_count + 1 WHERE id = ?1", [id])?;
        Ok(())
    }

    // -------------------------------------------------------- scanning

    /// path -> (size, mtime) for files whose metadata is already known.
    pub fn known_files(&self) -> Res<HashMap<String, (i64, i64)>> {
        self.db
            .prepare("SELECT path, size, mtime FROM songs WHERE mtime > 0")?
            .query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?
            .collect()
    }

    pub fn apply_scan(&mut self, scan: Scan) -> Res<ScanResult> {
        let tx = self.db.transaction()?;
        let mut added = 0;
        let count = |tx: &Connection, w: &str| -> Res<usize> {
            tx.query_row(&format!("SELECT COUNT(*) FROM songs WHERE {w}"), [], |r| r.get::<_, u32>(0)).map(|n| n as usize)
        };
        let missing_before = count(&tx, "missing = 1")?;
        for (path, size, mtime, m) in scan.changed {
            let exists = tx
                .query_row("SELECT 1 FROM songs WHERE path = ?1", [&path], |_| Ok(()))
                .optional()?
                .is_some();
            added += !exists as usize;
            tx.execute(
                "INSERT INTO songs (id, path, title, artist, album, genres, duration_ms, size, mtime,
                    bitrate, sample_rate, gain, has_cover, added)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                 ON CONFLICT(path) DO UPDATE SET
                    title = CASE WHEN edited THEN title ELSE excluded.title END,
                    artist = CASE WHEN edited THEN artist ELSE excluded.artist END,
                    album = CASE WHEN edited AND album <> '' THEN album ELSE excluded.album END,
                    genres = CASE WHEN edited OR excluded.genres = '[]' THEN genres ELSE excluded.genres END,
                    duration_ms = excluded.duration_ms, size = excluded.size, mtime = excluded.mtime,
                    bitrate = excluded.bitrate, sample_rate = excluded.sample_rate,
                    gain = excluded.gain, has_cover = excluded.has_cover",
                params![
                    new_id(), path, m.title, m.artist, m.album, json(&m.genres), m.duration_ms, size,
                    mtime, m.bitrate, m.sample_rate, m.gain, m.has_cover, now()
                ],
            )?;
        }
        // Files that are gone are hidden, not deleted: an unplugged drive must not cost
        // anyone their play counts, tags and playlists.
        tx.execute("UPDATE songs SET missing = 1", [])?;
        {
            let mut q = tx.prepare("UPDATE songs SET missing = 0 WHERE path = ?1")?;
            for p in &scan.seen {
                q.execute([p])?;
            }
        }
        let result = ScanResult {
            total: count(&tx, "missing = 0")?,
            added,
            missing: count(&tx, "missing = 1")?.saturating_sub(missing_before),
        };
        tx.commit()?;
        Ok(result)
    }

    // -------------------------------------------------------- playlists

    pub fn playlists(&self) -> Res<Vec<Playlist>> {
        let mut lists: Vec<Playlist> = self
            .db
            .prepare(
                "SELECT id, name, pinned FROM playlists
                 ORDER BY pinned DESC, name COLLATE NOCASE",
            )?
            .query_map([], |r| {
                Ok(Playlist {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    pinned: r.get(2)?,
                    song_ids: vec![],
                })
            })?
            .collect::<Res<_>>()?;
        let mut q = self.db.prepare(
            "SELECT song_id FROM playlist_songs JOIN songs ON songs.id = song_id
             WHERE playlist_id = ?1 AND missing = 0 ORDER BY pos",
        )?;
        for p in &mut lists {
            p.song_ids = q.query_map([&p.id], |r| r.get(0))?.collect::<Res<_>>()?;
        }
        Ok(lists)
    }

    pub fn create_playlist(&mut self, name: &str, songs: &[String]) -> Res<String> {
        let id = new_id();
        self.db.execute(
            "INSERT INTO playlists VALUES (?1, ?2, 0, ?3)",
            params![id, name.trim(), now()],
        )?;
        self.add_to_playlist(&id, songs)?;
        Ok(id)
    }

    pub fn edit_playlist(&self, id: &str, name: Option<&str>, pinned: Option<bool>) -> Res<()> {
        self.db.execute(
            "UPDATE playlists SET name = COALESCE(?2, name), pinned = COALESCE(?3, pinned) WHERE id = ?1",
            params![id, name.map(str::trim).filter(|n| !n.is_empty()), pinned],
        )?;
        Ok(())
    }

    pub fn delete_playlist(&self, id: &str) -> Res<()> {
        self.db.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn add_to_playlist(&mut self, id: &str, songs: &[String]) -> Res<()> {
        let tx = self.db.transaction()?;
        for s in songs {
            tx.execute(
                "INSERT OR IGNORE INTO playlist_songs
                 SELECT ?1, id, (SELECT COALESCE(MAX(pos), 0) + 1 FROM playlist_songs WHERE playlist_id = ?1)
                 FROM songs WHERE id = ?2",
                [id, s],
            )?;
        }
        tx.execute("UPDATE playlists SET updated = ?2 WHERE id = ?1", params![id, now()])?;
        tx.commit()
    }

    pub fn remove_from_playlist(&mut self, id: &str, songs: &[String]) -> Res<()> {
        let tx = self.db.transaction()?;
        for s in songs {
            tx.execute(
                "DELETE FROM playlist_songs WHERE playlist_id = ?1 AND song_id = ?2",
                [id, s],
            )?;
        }
        tx.commit()
    }

    /// Reorders to match `songs`. Hidden songs not in the list keep their old position numbers.
    pub fn order_playlist(&mut self, id: &str, songs: &[String]) -> Res<()> {
        let tx = self.db.transaction()?;
        for (i, s) in songs.iter().enumerate() {
            tx.execute(
                "UPDATE playlist_songs SET pos = ?3 WHERE playlist_id = ?1 AND song_id = ?2",
                params![id, s, i as i64 + 1],
            )?;
        }
        tx.commit()
    }

    pub fn export_m3u(&self, id: &str) -> Res<String> {
        let name: String =
            self.db.query_row("SELECT name FROM playlists WHERE id = ?1", [id], |r| r.get(0))?;
        let mut out = format!("#EXTM3U\n#PLAYLIST:{name}\n");
        let mut q = self.db.prepare(
            "SELECT duration_ms / 1000, artist, title, path FROM playlist_songs
             JOIN songs ON songs.id = song_id WHERE playlist_id = ?1 ORDER BY pos",
        )?;
        let mut rows = q.query([id])?;
        while let Some(r) = rows.next()? {
            let (secs, artist, title, path): (i64, String, String, String) =
                (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
            let label = if artist.is_empty() { title } else { format!("{artist} - {title}") };
            out += &format!("#EXTINF:{secs},{label}\n{path}\n");
        }
        Ok(out)
    }

    /// Makes a playlist from an M3U file. `dir` is the folder the file is in, if known.
    pub fn import_m3u(&mut self, file: &str, dir: Option<&Path>, bytes: &[u8]) -> Result<Imported, String> {
        let list = crate::m3u::parse(bytes);
        if list.entries.is_empty() {
            return Err(format!("“{file}” has no songs in it"));
        }
        let songs = self.songs().map_err(|e| e.to_string())?;
        let found = crate::m3u::find(&songs, dir, &list.entries);
        let ids: Vec<String> = found.iter().flatten().map(|s| s.id.clone()).collect();
        let skipped = list.entries.iter().zip(&found).filter(|(_, f)| f.is_none());
        let skipped: Vec<String> =
            skipped.map(|(e, _)| if e.label.is_empty() { e.path.clone() } else { e.label.clone() }).collect();
        if ids.is_empty() {
            return Err(format!("None of the songs in “{file}” are in your library"));
        }
        let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
        let id = self.create_playlist(list.name.as_deref().unwrap_or(stem), &ids).map_err(|e| e.to_string())?;
        Ok(Imported { id, skipped })
    }

    // -------------------------------------------------------- old app

    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub fn import_old(&mut self, old: &OldData) -> Res<()> {
        let tx = self.db.transaction()?;
        for s in &old.songs {
            tx.execute(
                "INSERT OR IGNORE INTO songs (id, path, title, artist, genres, tags, added, last_played,
                    play_count, favorite, edited, missing)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1)",
                params![
                    s.id, s.path, s.title, s.artist, json(&s.genres), json(&s.tags), s.added,
                    s.last_played, s.play_count, s.favorite, s.edited
                ],
            )?;
        }
        tx.commit()?;
        for (name, pinned, songs) in &old.playlists {
            let id = self.create_playlist(name, songs)?;
            self.edit_playlist(&id, None, Some(*pinned))?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------ reading files

#[derive(Default)]
pub struct Scan {
    seen: HashSet<String>,
    changed: Vec<(String, i64, i64, Meta)>,
}

/// Walks the folders and reads new or modified files. Holds no database lock.
pub fn scan(
    folders: &[PathBuf],
    known: &HashMap<String, (i64, i64)>,
    mut progress: impl FnMut(usize),
) -> Scan {
    let mut out = Scan::default();
    for folder in folders {
        for entry in walkdir::WalkDir::new(folder).into_iter().filter_map(Result::ok) {
            let ext = entry.path().extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if !entry.file_type().is_file() || !EXTENSIONS.contains(&ext.as_str()) {
                continue;
            }
            let path = entry.path().to_string_lossy().into_owned();
            if !out.seen.insert(path.clone()) {
                continue;
            }
            if out.seen.len() % 25 == 0 {
                progress(out.seen.len());
            }
            let Ok(md) = entry.metadata() else { continue };
            let size = md.len() as i64;
            let mtime = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(1, |d| d.as_secs().max(1) as i64);
            if known.get(&path) != Some(&(size, mtime)) {
                out.changed.push((path, size, mtime, read_meta(entry.path())));
            }
        }
    }
    out
}

fn read_meta(path: &Path) -> Meta {
    let mut m = Meta {
        title: path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
        artist: String::new(),
        album: String::new(),
        genres: vec![],
        duration_ms: 0,
        bitrate: None,
        sample_rate: None,
        gain: None,
        has_cover: folder_cover(path).is_some(),
    };
    if let Ok(file) = lofty::read_from_path(path) {
        let props = file.properties();
        m.duration_ms = props.duration().as_millis() as i64;
        m.bitrate = props.audio_bitrate().map(i64::from);
        m.sample_rate = props.sample_rate().map(i64::from);
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            let text = |k| tag.get_string(k).map(str::trim).filter(|s| !s.is_empty());
            if let Some(t) = text(ItemKey::TrackTitle) {
                m.title = t.into();
            }
            m.artist = text(ItemKey::TrackArtist).unwrap_or_default().into();
            m.album = text(ItemKey::AlbumTitle).unwrap_or_default().into();
            m.genres = clean(
                tag.get_strings(ItemKey::Genre)
                    .flat_map(|g| g.split([';', '\0']))
                    .map(String::from)
                    .collect(),
            );
            m.gain = text(ItemKey::ReplayGainTrackGain)
                .and_then(|g| g.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse().ok());
            m.has_cover |= !tag.pictures().is_empty();
        }
    }
    if m.duration_ms == 0 {
        if let Some(d) = crate::decode::Decoder::open(path).ok().and_then(|d| d.duration) {
            m.duration_ms = (d * 1000.0) as i64;
        }
    }
    m
}

fn folder_cover(song: &Path) -> Option<PathBuf> {
    ["cover.jpg", "cover.png", "folder.jpg", "folder.png"]
        .iter()
        .map(|n| song.with_file_name(n))
        .find(|p| p.is_file())
}

/// Cover art: embedded first, then an image next to the file.
pub fn cover(song: &Path) -> Option<Vec<u8>> {
    if let Ok(file) = lofty::read_from_path(song) {
        let tag = file.primary_tag().or_else(|| file.first_tag());
        let pic = tag.and_then(|t| {
            t.get_picture_type(PictureType::CoverFront).or_else(|| t.pictures().first())
        });
        if let Some(p) = pic {
            return Some(p.data().to_vec());
        }
    }
    std::fs::read(folder_cover(song)?).ok()
}

/// Drops duplicates and folders that sit inside another one in the list.
pub fn tidy_folders(folders: &[String]) -> Vec<String> {
    let key = |s: &str| {
        let s = s.replace('\\', "/");
        let s = s.trim_end_matches('/').to_string() + "/";
        if cfg!(windows) { s.to_lowercase() } else { s }
    };
    let mut out: Vec<String> = Vec::new();
    for f in folders {
        if out.iter().any(|o| key(f).starts_with(&key(o))) {
            continue;
        }
        out.retain(|o| !key(o).starts_with(&key(f)));
        out.push(f.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{decode::tests::write_wav, hive::OldSong};

    struct Fixture {
        dir: tempfile::TempDir,
        lib: Library,
    }

    impl Fixture {
        fn new(files: &[&str]) -> Self {
            let dir = tempfile::tempdir().unwrap();
            for f in files {
                write_wav(&dir.path().join(f), 8000, 0.5);
            }
            let lib = Library::init(Connection::open_in_memory().unwrap()).unwrap();
            let mut f = Self { dir, lib };
            f.scan();
            f
        }
        fn scan(&mut self) -> ScanResult {
            let known = self.lib.known_files().unwrap();
            let s = scan(&[self.dir.path().into()], &known, |_| {});
            self.lib.apply_scan(s).unwrap()
        }
        fn id(&self, title: &str) -> String {
            self.lib.songs().unwrap().into_iter().find(|s| s.title == title).unwrap().id
        }
    }

    #[test]
    fn rescan_adds_nothing_twice_and_keeps_edits() {
        let mut f = Fixture::new(&["a.wav", "b.wav"]);
        std::fs::write(f.dir.path().join("notes.txt"), "x").unwrap();
        let id = f.id("a");
        assert_eq!(f.lib.song(&id).unwrap().unwrap().duration_ms, 500);
        let patch = SongPatch { title: Some("Song".into()), artist: Some("Me".into()), ..Default::default() };
        f.lib.update_songs(&[id.clone()], &patch).unwrap();
        // Rewriting the file forces its metadata to be read again.
        write_wav(&f.dir.path().join("a.wav"), 8000, 1.0);
        assert_eq!(f.scan(), ScanResult { total: 2, added: 0, missing: 0 });
        let s = f.lib.song(&id).unwrap().unwrap();
        assert_eq!((s.title.as_str(), s.artist.as_str(), s.duration_ms), ("Song", "Me", 1000));
    }

    #[test]
    fn missing_files_hide_and_come_back_intact() {
        let mut f = Fixture::new(&["a.wav"]);
        let id = f.id("a");
        f.lib.mark_played(&id).unwrap();
        let list = f.lib.create_playlist("P", &[id.clone()]).unwrap();
        let p = f.dir.path().join("a.wav");
        std::fs::rename(&p, f.dir.path().join("a.bak")).unwrap();
        assert_eq!(f.scan(), ScanResult { total: 0, added: 0, missing: 1 });
        assert!(f.lib.playlists().unwrap()[0].song_ids.is_empty());
        std::fs::rename(f.dir.path().join("a.bak"), &p).unwrap();
        assert_eq!(f.scan().added, 0);
        assert_eq!(f.lib.song(&id).unwrap().unwrap().play_count, 1);
        assert_eq!(f.lib.playlists().unwrap()[0].id, list);
        assert_eq!(f.lib.playlists().unwrap()[0].song_ids, [id]);
    }

    #[test]
    fn groups_rename_merge_and_delete_without_touching_songs() {
        let mut f = Fixture::new(&["a.wav", "b.wav"]);
        let (a, b) = (f.id("a"), f.id("b"));
        let tag = |t: &str| SongPatch { add_tag: Some(t.into()), artist: Some("X".into()), ..Default::default() };
        f.lib.update_songs(&[a.clone()], &tag("chill")).unwrap();
        f.lib.update_songs(&[a.clone(), b], &tag("calm")).unwrap();
        f.lib.rename_group(Group::Tag, "chill", Some("calm")).unwrap();
        assert!(f.lib.songs().unwrap().iter().all(|s| s.tags == ["calm"]));
        f.lib.rename_group(Group::Tag, "calm", Some("calm")).unwrap();
        assert!(f.lib.songs().unwrap().iter().all(|s| s.tags == ["calm"]));
        f.lib.rename_group(Group::Tag, "calm", None).unwrap();
        f.lib.rename_group(Group::Artist, "X", None).unwrap();
        let songs = f.lib.songs().unwrap();
        assert_eq!(songs.len(), 2);
        assert!(songs.iter().all(|s| s.tags.is_empty() && s.artist.is_empty()));
    }

    #[test]
    fn playlists_reorder_and_round_trip_m3u() {
        let mut f = Fixture::new(&["a.wav", "b.wav", "c.wav"]);
        let ids = [f.id("a"), f.id("b"), f.id("c")];
        let p = f.lib.create_playlist("Mix", &ids).unwrap();
        f.lib.add_to_playlist(&p, &ids).unwrap();
        let order = vec![ids[2].clone(), ids[0].clone(), ids[1].clone()];
        f.lib.order_playlist(&p, &order).unwrap();
        assert_eq!(f.lib.playlists().unwrap()[0].song_ids, order);

        let text = f.lib.export_m3u(&p).unwrap() + "a.wav\nnope.mp3\n";
        f.lib.delete_playlist(&p).unwrap();
        let dir = f.dir.path().to_path_buf();
        let done = f.lib.import_m3u("x.m3u", Some(&dir), text.as_bytes()).unwrap();
        assert_eq!(done.skipped, ["nope.mp3"]);
        assert!(f.lib.import_m3u("x.m3u", None, b"nope.mp3").is_err(), "no empty playlists");
        let got = &f.lib.playlists().unwrap()[0];
        assert_eq!((got.name.as_str(), &got.song_ids), ("Mix", &order));
    }

    #[test]
    fn old_library_is_matched_to_files() {
        let mut f = Fixture::new(&[]);
        write_wav(&f.dir.path().join("a.wav"), 8000, 0.5);
        let old = OldData {
            songs: vec![OldSong {
                id: "old".into(),
                path: f.dir.path().join("a.wav").to_string_lossy().into(),
                title: "Mine".into(),
                play_count: 9,
                edited: true,
                ..Default::default()
            }],
            playlists: vec![("L".into(), true, vec!["old".into(), "unknown".into()])],
            ..Default::default()
        };
        f.lib.import_old(&old).unwrap();
        assert_eq!(f.scan(), ScanResult { total: 1, added: 0, missing: 0 });
        let s = f.lib.song("old").unwrap().unwrap();
        assert_eq!((s.title.as_str(), s.play_count, s.duration_ms), ("Mine", 9, 500));
        let p = &f.lib.playlists().unwrap()[0];
        assert_eq!((p.pinned, p.song_ids.len()), (true, 1));
    }

    #[test]
    fn nested_folders_collapse() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(tidy_folders(&v(&["/m/a", "/m", "/m/b", "/music"])), v(&["/m", "/music"]));
    }
}
