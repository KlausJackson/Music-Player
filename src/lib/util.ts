import type { Song } from "./api";

export const UNKNOWN = "Unknown artist";
export const isPhone = /Android|iPhone|iPad/.test(navigator.userAgent);

export const artistOf = (s: Song) => s.artist || UNKNOWN;

/** 3:07, or 1:02:07 for long tracks. */
export function clock(secs: number): string {
  const t = Math.max(0, Math.floor(secs || 0));
  const h = Math.floor(t / 3600);
  const m = Math.floor((t % 3600) / 60);
  const s = String(t % 60).padStart(2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}

/** 42 min, or 3 h 5 min. */
export function length(songs: Song[]): string {
  const min = Math.round(songs.reduce((n, s) => n + s.durationMs, 0) / 60000);
  return min < 60 ? `${min} min` : `${Math.floor(min / 60)} h ${min % 60} min`;
}

export const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

/** Lowercase without accents, so "da vu" finds "Đà Vũ". */
export const fold = (s: string) =>
  s
    .toLowerCase()
    .replace(/đ/g, "d")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");

export function search(songs: Song[], query: string): Song[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (!words.length) return songs;
  return songs.filter((s) => {
    const text = fold(`${s.title} ${s.artist} ${s.album} ${s.genres.join(" ")} ${s.tags.join(" ")}`);
    return words.every((w) => text.includes(w));
  });
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

export type SortKey = "title" | "artist" | "added" | "playCount" | "durationMs";

export function sortSongs(songs: Song[], key: SortKey, desc: boolean): Song[] {
  const text = key === "title" || key === "artist";
  const cmp = (a: Song, b: Song) =>
    (text ? collator.compare(String(a[key]), String(b[key])) : Number(a[key]) - Number(b[key])) ||
    collator.compare(a.title, b.title);
  return [...songs].sort((a, b) => (desc ? cmp(b, a) : cmp(a, b)));
}

export const byName = (a: string, b: string) => collator.compare(a, b);

export function hash(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
  return h >>> 0;
}

/** "Artist - Title (Official Video).mp3" -> its two halves, if it looks like that. */
export function guessFromFile(path: string): { artist: string; title: string } | null {
  const stem = (path.split(/[\\/]/).pop() ?? "").replace(/\.[^.]+$/, "");
  const m = stem.match(/^(.+?)\s+[-–—]\s+(.+)$/);
  if (!m) return null;
  const title = m[2]
    .replace(/\s*[([][^)\]]*(official|lyric|audio|video|visuali[sz]er|vietsub)[^)\]]*[)\]]/gi, "")
    .trim();
  return { artist: m[1].trim(), title: title || m[2].trim() };
}
