//! Text for people: search, sorting, lengths and dates.

use crate::library::Song;
use std::{cmp::Ordering, path::Path};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub const UNKNOWN: &str = "Unknown artist";

pub fn or_unknown(artist: &str) -> &str {
    if artist.is_empty() { UNKNOWN } else { artist }
}

/// Lowercase without accents, so "da vu" finds "Đà Vũ".
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

/// Whether a song contains every word of an already folded query.
pub fn matches(s: &Song, words: &[&str]) -> bool {
    let text = fold(&format!(
        "{} {} {} {} {}", s.title, s.artist, s.album, s.genres.join(" "), s.tags.join(" ")
    ));
    words.iter().all(|w| text.contains(w))
}

/// Sorts "Track 2" before "Track 10". Expects folded text.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    let number = |it: &mut std::iter::Peekable<std::str::Chars>| {
        let mut n = 0u64;
        while let Some(d) = it.peek().and_then(|c| c.to_digit(10)) {
            n = n.saturating_mul(10).saturating_add(d as u64);
            it.next();
        }
        n
    };
    loop {
        let order = match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (x, y) if x.is_none() || y.is_none() => return x.cmp(&y),
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                number(&mut a).cmp(&number(&mut b))
            }
            (x, y) => {
                a.next();
                b.next();
                x.cmp(&y)
            }
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

/// 3:07, or 1:02:07 for long tracks.
pub fn clock(ms: i64) -> String {
    let t = ms.max(0) / 1000;
    let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// 42 min, or 3 h 5 min.
pub fn length(ms: i64) -> String {
    let min = (ms + 30_000) / 60_000;
    if min < 60 { format!("{min} min") } else { format!("{} h {} min", min / 60, min % 60) }
}

pub fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// "12 songs, 42 min"
pub fn summary<'a>(songs: impl Iterator<Item = &'a Song>) -> String {
    let (n, ms) = songs.fold((0, 0), |(n, ms), s| (n + 1, ms + s.duration_ms));
    format!("{}, {}", plural(n, "song"), length(ms))
}

pub fn day(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|t| t.with_timezone(&chrono::Local).format("%-d %b %Y").to_string())
        .unwrap_or_default()
}

/// FNV-1a, used to give songs without a cover a look of their own.
pub fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}

/// "Artist - Title (Official Video).mp3" -> its two halves, if it looks like that.
pub fn guess_from_file(path: &str) -> Option<(String, String)> {
    let stem = Path::new(path).file_stem()?.to_str()?;
    let (artist, title) = [" - ", " – ", " — "].iter().filter_map(|d| stem.split_once(d)).min_by_key(|(a, _)| a.len())?;
    let mut clean = title.trim().to_string();
    // Drop "(Official Video)" and the like.
    let mut from = 0;
    while let Some(open) = clean[from..].find(['(', '[']).map(|i| i + from) {
        let Some(close) = clean[open..].find([')', ']']).map(|i| i + open) else { break };
        let inside = clean[open..close].to_lowercase();
        let noise = ["official", "lyric", "audio", "video", "visualizer", "visualiser", "vietsub"];
        if noise.iter().any(|w| inside.contains(w)) {
            let start = clean[..open].trim_end().len();
            clean.replace_range(start..=close, "");
            from = start;
        } else {
            from = close + 1;
        }
    }
    let clean = clean.trim();
    let title = if clean.is_empty() { title.trim() } else { clean };
    (!artist.trim().is_empty() && !title.is_empty()).then(|| (artist.trim().into(), title.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_and_sorts() {
        assert_eq!(fold("Đà Vũ"), "da vu");
        let mut v = ["track 10", "track 2", "track", "a"];
        v.sort_by(|a, b| natural(a, b));
        assert_eq!(v, ["a", "track", "track 2", "track 10"]);
    }

    #[test]
    fn times() {
        assert_eq!((clock(187_000), clock(3_727_000)), ("3:07".into(), "1:02:07".into()));
        assert_eq!((length(2_520_000), length(11_100_000)), ("42 min".into(), "3 h 5 min".into()));
    }

    #[test]
    fn guesses_names() {
        let g = |p: &str| guess_from_file(p).map(|(a, t)| format!("{a}|{t}"));
        assert_eq!(g("/m/Daya - Hide Away (Lyrics).mp3").as_deref(), Some("Daya|Hide Away"));
        assert_eq!(g("/m/A - B (Live) [Official Video].mp3").as_deref(), Some("A|B (Live)"));
        assert_eq!(g("/m/Vũ – Lạ Lùng (Vietsub).mp3").as_deref(), Some("Vũ|Lạ Lùng"));
        assert_eq!(g("/m/song.mp3"), None);
    }
}
