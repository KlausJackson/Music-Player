//! Reading M3U and M3U8 playlists, including ones made on another device.

use crate::{library::Song, text::fold};
use std::{collections::HashMap, path::Path};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Default, PartialEq)]
pub struct List {
    /// From `#PLAYLIST:`, if the file has one.
    pub name: Option<String>,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Entry {
    pub path: String,
    /// "Artist - Title" from the `#EXTINF:` line above it, or empty.
    pub label: String,
}

/// UTF-8 or UTF-16 if it is that, otherwise Western European as old players wrote it.
fn decode(bytes: &[u8]) -> String {
    let wide = |f: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|b| f([b[0], b[1]])).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, ..] => wide(u16::from_le_bytes),
        [0xfe, 0xff, ..] => wide(u16::from_be_bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
            Err(_) => bytes.iter().map(|b| *b as char).collect(),
        },
    }
}

/// `file:///C:/My%20Music/a.mp3` -> `C:/My Music/a.mp3`
fn plain_path(line: &str) -> String {
    let Some(rest) = line.strip_prefix("file://") else { return line.into() };
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let mut out = Vec::new();
    let mut bytes = rest.bytes();
    while let Some(b) = bytes.next() {
        let mut ahead = bytes.clone();
        let hex = (b == b'%')
            .then(|| Some((ahead.next()? as char).to_digit(16)? * 16 + (ahead.next()? as char).to_digit(16)?))
            .flatten();
        match hex {
            Some(h) => {
                out.push(h as u8);
                bytes = ahead;
            }
            None => out.push(b),
        }
    }
    let path = String::from_utf8_lossy(&out).into_owned();
    // "/C:/..." is a Windows path with one slash too many.
    if path.as_bytes().get(2) == Some(&b':') { path[1..].into() } else { path }
}

pub fn parse(bytes: &[u8]) -> List {
    let mut list = List::default();
    let mut label = String::new();
    for line in decode(bytes).lines().map(str::trim) {
        if let Some(n) = line.strip_prefix("#PLAYLIST:") {
            list.name = Some(n.trim().to_string()).filter(|n| !n.is_empty());
        } else if let Some(info) = line.strip_prefix("#EXTINF:") {
            label = info.split_once(',').map_or("", |(_, l)| l).trim().into();
        } else if !line.is_empty() && !line.starts_with('#') {
            list.entries.push(Entry { path: plain_path(line), label: std::mem::take(&mut label) });
        }
    }
    list
}

fn key(path: &str) -> String {
    path.replace('\\', "/").nfc().flat_map(char::to_lowercase).collect()
}

fn file_name(key: &str) -> &str {
    key.rsplit('/').next().unwrap_or(key)
}

/// Finds each entry in the library: by its path, then relative to the playlist's own folder,
/// then by file name wherever the file is now, then by "Artist - Title".
pub fn find<'a>(songs: &'a [Song], dir: Option<&Path>, entries: &[Entry]) -> Vec<Option<&'a Song>> {
    let keys: Vec<String> = songs.iter().map(|s| key(&s.path)).collect();
    let mut by_path = HashMap::new();
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_label = HashMap::new();
    for (i, s) in songs.iter().enumerate() {
        by_path.insert(keys[i].as_str(), i);
        by_name.entry(file_name(&keys[i])).or_default().push(i);
        by_label.entry(fold(&s.title)).or_insert(i);
        if !s.artist.is_empty() {
            by_label.insert(fold(&format!("{} - {}", s.artist, s.title)), i);
        }
    }
    // How many folders two paths share, counted from the file.
    let shared = |a: &str, b: &str| a.rsplit('/').zip(b.rsplit('/')).take_while(|(a, b)| a == b).count();
    entries
        .iter()
        .map(|e| {
            let k = key(&e.path);
            let k = k.strip_prefix("./").unwrap_or(&k);
            let near = || by_path.get(key(&dir?.join(k).to_string_lossy()).as_str()).copied();
            let named = || {
                let all = by_name.get(file_name(k))?;
                // The first of equals, so the result doesn't depend on chance.
                all.iter().copied().rev().max_by_key(|i| shared(&keys[*i], k))
            };
            let labelled = || (!e.label.is_empty()).then(|| by_label.get(&fold(&e.label)).copied()).flatten();
            by_path.get(k).copied().or_else(near).or_else(named).or_else(labelled).map(|i| &songs[i])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(path: &str, artist: &str, title: &str) -> Song {
        Song { path: path.into(), artist: artist.into(), title: title.into(), ..Default::default() }
    }

    #[test]
    fn reads_every_common_flavour() {
        let l = parse("\u{feff}#EXTM3U\r\n#PLAYLIST: Đi biển \r\n#EXTINF:12,Vũ - Lạ, Lùng\r\nMusic\\a.mp3\r\n\r\n# note\r\nfile:///C:/My%20Music/b%C3%A9.mp3\n".as_bytes());
        assert_eq!(l.name.as_deref(), Some("Đi biển"));
        assert_eq!(l.entries[0], Entry { path: "Music\\a.mp3".into(), label: "Vũ - Lạ, Lùng".into() });
        assert_eq!(l.entries[1], Entry { path: "C:/My Music/bé.mp3".into(), label: "".into() });
        assert_eq!(parse(b"caf\xe9.mp3").entries[0].path, "café.mp3");
        let wide: Vec<u8> = "\u{feff}ü.mp3".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(parse(&wide).entries[0].path, "ü.mp3");
        assert_eq!(parse(b"file:///m/100%.mp3").entries[0].path, "/m/100%.mp3");
    }

    #[test]
    fn finds_songs_from_another_device() {
        let songs = [
            song("/storage/emulated/0/Music/Pop/Intro.mp3", "", "Intro"),
            song("/storage/emulated/0/Music/Rock/Intro.mp3", "", "Intro"),
            song("/storage/emulated/0/Music/x.mp3", "Vũ", "Lạ Lùng"),
        ];
        let e = |path: &str, label: &str| Entry { path: path.into(), label: label.into() };
        let got = find(
            &songs,
            Some(Path::new("/storage/emulated/0/Music")),
            &[
                e("E:\\Nhạc\\Rock\\INTRO.mp3", ""),
                e("./Pop/Intro.mp3", ""),
                e("other name.flac", "Vu - La lung"),
                e("gone.mp3", "Nobody - Nothing"),
            ],
        );
        let at = |i: usize| got[i].map(|s| s.path.as_str());
        assert_eq!(at(0), Some(songs[1].path.as_str()));
        assert_eq!(at(1), Some(songs[0].path.as_str()));
        assert_eq!(at(2), Some(songs[2].path.as_str()));
        assert_eq!(at(3), None);
    }
}
