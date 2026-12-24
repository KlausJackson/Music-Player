//! One-time import from the old Flutter version, which stored its data in Hive boxes
//! (`songs.hive`, `playlists.hive`, `settings.hive`). Read-only.

use std::{collections::HashMap, path::Path};

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Null,
    Num(f64),
    Bool(bool),
    Str(String),
    List(Vec<Val>),
    Obj(u8, HashMap<u8, Val>),
}

impl Val {
    pub fn str(&self) -> Option<&str> {
        if let Val::Str(s) = self { Some(s) } else { None }
    }
    pub fn num(&self) -> Option<f64> {
        if let Val::Num(n) = self { Some(*n) } else { None }
    }
    pub fn bool(&self) -> Option<bool> {
        if let Val::Bool(b) = self { Some(*b) } else { None }
    }
    pub fn list(&self) -> &[Val] {
        if let Val::List(l) = self { l } else { &[] }
    }
    pub fn strings(&self) -> Vec<String> {
        self.list().iter().filter_map(|v| v.str().map(String::from)).collect()
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u32(&mut self) -> Option<usize> {
        self.take(4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
    }
    fn f64(&mut self) -> Option<f64> {
        self.take(8).map(|b| f64::from_le_bytes(b.try_into().unwrap()))
    }
    fn string(&mut self) -> Option<String> {
        let n = self.u32()?;
        self.take(n).map(|b| String::from_utf8_lossy(b).into_owned())
    }
    fn many(&mut self, mut f: impl FnMut(&mut Self) -> Option<Val>) -> Option<Val> {
        let n = self.u32()?;
        (0..n).map(|_| f(self)).collect::<Option<Vec<_>>>().map(Val::List)
    }

    fn value(&mut self) -> Option<Val> {
        Some(match self.u8()? {
            0 => Val::Null,
            1 | 2 => Val::Num(self.f64()?),
            3 => Val::Bool(self.u8()? != 0),
            4 => Val::Str(self.string()?),
            5 => self.many(|r| r.u8().map(|b| Val::Num(b as f64)))?,
            6 | 7 => self.many(|r| r.f64().map(Val::Num))?,
            8 => self.many(|r| r.u8().map(|b| Val::Bool(b != 0)))?,
            9 => self.many(|r| r.string().map(Val::Str))?,
            10 => self.many(|r| r.value())?,
            16 => Val::Num(self.f64()?),
            18 => {
                let ms = self.f64()?;
                self.u8()?;
                Val::Num(ms)
            }
            t @ 32.. => {
                let n = self.u8()?;
                let mut fields = HashMap::new();
                for _ in 0..n {
                    fields.insert(self.u8()?, self.value()?);
                }
                Val::Obj(t - 32, fields)
            }
            _ => return None,
        })
    }
}

/// Every write ever made to the box, oldest first. `None` is a deletion.
pub fn read_log(path: &Path) -> Vec<(String, Option<Val>)> {
    let bytes = std::fs::read(path).unwrap_or_default();
    let mut file = Reader(&bytes);
    let mut log = Vec::new();
    while let Some(len) = file.u32() {
        let Some(frame) = len.checked_sub(8).and_then(|n| file.take(n)) else { break };
        file.take(4); // checksum
        let mut r = Reader(frame);
        let key = match r.u8() {
            Some(0) => r.u32().map(|n| n.to_string()),
            Some(1) => r
                .u8()
                .and_then(|n| r.take(n as usize))
                .map(|b| String::from_utf8_lossy(b).into_owned()),
            _ => None,
        };
        let Some(key) = key else { break };
        if r.0.is_empty() {
            log.push((key, None));
        } else if let Some(v) = r.value() {
            log.push((key, Some(v)));
        }
    }
    log
}

#[derive(Debug, Default, Clone)]
pub struct OldSong {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub path: String,
    pub added: i64,
    pub last_played: Option<i64>,
    pub play_count: i64,
    pub favorite: bool,
    /// Title or artist was typed in by the user.
    pub edited: bool,
}

#[derive(Debug, Default)]
pub struct OldData {
    pub songs: Vec<OldSong>,
    /// name, pinned, song ids
    pub playlists: Vec<(String, bool, Vec<String>)>,
    pub folders: Vec<String>,
    pub volume: Option<f32>,
}

pub fn read_all(dir: &Path) -> OldData {
    let null = Val::Null;
    let mut data = OldData::default();

    let mut songs: Vec<OldSong> = Vec::new();
    for (id, v) in read_log(&dir.join("songs.hive")) {
        let old = songs.iter().position(|s| s.id == id);
        let Some(Val::Obj(0, f)) = v else {
            if let (None, Some(i)) = (v, old) {
                songs.remove(i);
            }
            continue;
        };
        let get = |i: u8| f.get(&i).unwrap_or(&null);
        let text = |i: u8| get(i).str().unwrap_or_default().to_string();
        let mut s = OldSong {
            id,
            title: text(1),
            artist: text(2),
            genres: get(3).strings(),
            path: text(5),
            added: get(10).num().unwrap_or(0.0) as i64,
            last_played: get(11).num().map(|n| n as i64),
            play_count: get(12).num().unwrap_or(0.0) as i64,
            favorite: get(13).bool().unwrap_or(false),
            tags: get(14).strings(),
            edited: false,
        };
        if s.artist == "Unknown Artist" {
            s.artist.clear();
        }
        let file = s.path.rsplit(['/', '\\']).next().unwrap_or_default();
        let stem = file.rsplit_once('.').map_or(file, |x| x.0);
        s.edited = s.title != stem || !s.artist.is_empty();
        match old {
            // The old app's startup scan reset edited titles and artists. A reset looks like
            // the plain file name with no artist, so keep the edit that came before it.
            Some(i) => {
                if !s.edited && songs[i].edited {
                    s.title = songs[i].title.clone();
                    s.artist = songs[i].artist.clone();
                    s.edited = true;
                }
                songs[i] = s;
            }
            None => songs.push(s),
        }
    }
    data.songs = songs;

    let latest = |file: &str| -> Vec<(String, Val)> {
        let mut out: Vec<(String, Val)> = Vec::new();
        for (k, v) in read_log(&dir.join(file)) {
            out.retain(|(k2, _)| *k2 != k);
            out.extend(v.map(|v| (k, v)));
        }
        out
    };
    for (_, v) in latest("playlists.hive") {
        if let Val::Obj(2, f) = v {
            let get = |i: u8| f.get(&i).unwrap_or(&null);
            data.playlists.push((
                get(1).str().unwrap_or("Playlist").to_string(),
                get(10).bool().unwrap_or(false),
                get(12).strings(),
            ));
        }
    }
    for (k, v) in latest("settings.hive") {
        match k.as_str() {
            "music_folders" => data.folders = v.strings(),
            "volume" => data.volume = v.num().map(|n| n as f32),
            _ => {}
        }
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Vec<u8> {
        let mut b = vec![4];
        b.extend((v.len() as u32).to_le_bytes());
        b.extend(v.as_bytes());
        b
    }
    fn n(v: f64) -> Vec<u8> {
        let mut b = vec![1];
        b.extend(v.to_le_bytes());
        b
    }
    fn frame(key: &str, val: Option<Vec<u8>>) -> Vec<u8> {
        let mut body = vec![1, key.len() as u8];
        body.extend(key.as_bytes());
        body.extend(val.unwrap_or_default());
        let mut b = ((body.len() + 8) as u32).to_le_bytes().to_vec();
        b.extend(body);
        b.extend([0; 4]);
        b
    }
    fn song(title: &str, artist: &str, plays: f64) -> Vec<u8> {
        let mut b = vec![32, 6];
        for (i, v) in [
            (1, s(title)),
            (2, s(artist)),
            (3, [vec![9, 1, 0, 0, 0], s("Pop")[1..].to_vec()].concat()),
            (5, s("E:\\m\\Track.mp3")),
            (12, n(plays)),
            (13, vec![3, 1]),
        ] {
            b.push(i);
            b.extend(v);
        }
        b
    }

    #[test]
    fn recovers_edits_the_old_scan_overwrote() {
        let dir = tempfile::tempdir().unwrap();
        let log = [
            frame("a", Some(song("Track", "Unknown Artist", 0.0))),
            frame("a", Some(song("Real Name", "Someone", 1.0))),
            frame("a", Some(song("Track", "Unknown Artist", 7.0))),
            frame("gone", Some(song("X", "Y", 0.0))),
            frame("gone", None),
            vec![200, 0, 0, 0, 1], // truncated write
        ]
        .concat();
        std::fs::write(dir.path().join("songs.hive"), log).unwrap();
        let d = read_all(dir.path());
        assert_eq!(d.songs.len(), 1);
        let s = &d.songs[0];
        assert_eq!((s.title.as_str(), s.artist.as_str()), ("Real Name", "Someone"));
        assert_eq!((s.play_count, s.favorite, s.genres.clone()), (7, true, vec!["Pop".into()]));
    }

    #[test]
    fn missing_files_are_fine() {
        assert!(read_all(Path::new("/nope")).songs.is_empty());
    }
}
