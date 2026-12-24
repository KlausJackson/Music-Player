import { listen } from "@tauri-apps/api/event";
import {
  api, type Action, type Group, type PlayerState, type Playlist, type Settings, type Song,
} from "./api";
import { byName, plural } from "./util";

export interface MenuItem {
  label: string;
  icon?: string;
  danger?: boolean;
  run: () => unknown;
}

export type Dialog =
  | { kind: "song"; song: Song }
  | { kind: "prompt"; title: string; value: string; action: string; done: (v: string) => unknown }
  | { kind: "confirm"; title: string; text: string; action: string; done: () => unknown }
  | { kind: "pick"; title: string; exclude: string[]; done: (ids: string[]) => unknown }
  | { kind: "playlist"; ids: string[] };

interface Overlay {
  now?: boolean;
  queue?: boolean;
}

export const app = $state({
  ready: false,
  songs: [] as Song[],
  playlists: [] as Playlist[],
  player: {
    queue: [], index: 0, playing: false, position: 0, duration: 0,
    volume: 1, speed: 1, repeat: "off", shuffle: false,
  } as PlayerState,
  position: 0,
  settings: null as Settings | null,
  /** Files seen so far, or null when idle. */
  scanning: null as number | null,
  accessDenied: false,
  route: [] as string[],
  overlay: {} as Overlay,
  menu: null as { x: number; y: number; items: MenuItem[] } | null,
  dialog: null as Dialog | null,
  toast: null as { text: string; key: number } | null,
});

const songMap = $derived(new Map(app.songs.map((s) => [s.id, s])));
export const songById = (id: string | undefined) => (id ? songMap.get(id) : undefined);
export const songsById = (ids: string[]) =>
  ids.map((id) => songMap.get(id)).filter((s): s is Song => !!s);

const now = $derived(songById(app.player.queue[app.player.index]?.songId));
export const current = () => now;
export const duration = () => app.player.duration || (now?.durationMs ?? 0) / 1000;

// ------------------------------------------------------------- groups

const groups = $derived.by(() => {
  const make = (names: (s: Song) => string[]) => {
    const m = new Map<string, Song[]>();
    for (const s of app.songs)
      for (const n of names(s)) m.set(n, [...(m.get(n) ?? []), s]);
    return [...m].map(([name, songs]) => ({ name, songs })).sort((a, b) => byName(a.name, b.name));
  };
  return {
    artist: make((s) => [s.artist]),
    genre: make((s) => s.genres),
    tag: make((s) => s.tags),
  };
});
export const groupsOf = (g: Group) => groups[g];

// ------------------------------------------------------------- actions

let toastTimer: ReturnType<typeof setTimeout>;
export function toast(text: string) {
  app.toast = { text, key: Date.now() };
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (app.toast = null), 4000);
}

/** Runs something that can fail and shows why if it does. */
export async function attempt<T>(work: Promise<T>): Promise<T | undefined> {
  try {
    return await work;
  } catch (e) {
    toast(String(e));
  }
}

export const act = (a: Action) => attempt(api.act(a));

export const playSongs = (songs: Song[], start = 0) =>
  act({ do: "play", songs: songs.map((s) => s.id), start });

export async function shuffleSongs(songs: Song[]) {
  await act({ do: "shuffle", on: true });
  await playSongs(songs, Math.floor(Math.random() * songs.length));
}

export async function enqueue(how: "append" | "playNext", songs: Song[]) {
  await act({ do: how, songs: songs.map((s) => s.id) });
  toast(how === "append" ? "Added to queue" : "Playing next");
}

export const toggleFavorite = (s: Song) =>
  attempt(api.updateSongs([s.id], { favorite: !s.favorite }));

export async function loadPlaylists() {
  app.playlists = (await attempt(api.playlists())) ?? app.playlists;
}

export async function playlistChange(work: Promise<unknown>, done?: string) {
  await attempt(work.then(() => done && toast(done)));
  await loadPlaylists();
}

export async function saveSettings(change: Partial<Settings>) {
  const next = { ...$state.snapshot(app.settings)!, ...change } as Settings;
  app.settings = next;
  app.settings = (await attempt(api.setSettings(next))) ?? app.settings;
}

export async function rescan(quiet = false) {
  if (app.scanning !== null) return;
  app.accessDenied = !(await api.requestAccess().catch(() => false));
  if (app.accessDenied) return;
  app.scanning = 0;
  const r = await attempt(api.scan());
  app.scanning = null;
  if (!r) return;
  if (!quiet || r.added || r.missing) {
    const parts = [
      r.added && `${plural(r.added, "new song")}`,
      r.missing && `${plural(r.missing, "file")} not found`,
    ].filter(Boolean);
    toast(parts.length ? parts.join(", ") : `Up to date: ${plural(r.total, "song")}`);
  }
}

// ------------------------------------------------------------- navigation

export const go = (...parts: string[]) => (location.hash = "/" + parts.map(encodeURIComponent).join("/"));

/** Overlays live in the browser history so the phone's back button closes them. */
export function openOverlay(o: Overlay) {
  const next = { ...$state.snapshot(app.overlay), ...o };
  history.pushState({ overlay: next }, "");
  app.overlay = next;
}
export const closeOverlay = () => history.back();

function readLocation() {
  app.route = location.hash.replace(/^#\/?/, "").split("/").filter((p) => p !== undefined).map(decodeURIComponent);
  app.overlay = history.state?.overlay ?? {};
  // Going back must not leave these open over a different page.
  app.menu = null;
  app.dialog = null;
}

export function openMenu(e: MouseEvent, items: MenuItem[]) {
  e.preventDefault();
  e.stopPropagation();
  let { clientX: x, clientY: y } = e;
  if (e.type === "click") {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    [x, y] = [r.right, r.bottom + 4];
  }
  app.menu = { x, y, items };
}

export function songMenu(s: Song, extra: MenuItem[] = []): MenuItem[] {
  return [
    { label: "Play next", icon: "next", run: () => enqueue("playNext", [s]) },
    { label: "Add to queue", icon: "queue", run: () => enqueue("append", [s]) },
    { label: "Add to playlist…", icon: "plus", run: () => (app.dialog = { kind: "playlist", ids: [s.id] }) },
    { label: "Go to artist", icon: "artist", run: () => go("artist", s.artist) },
    { label: "Song details…", icon: "edit", run: () => (app.dialog = { kind: "song", song: s }) },
    ...extra,
  ];
}

// ------------------------------------------------------------- startup

export async function start(mini: boolean) {
  addEventListener("popstate", readLocation);
  readLocation();

  const reload = async () => {
    app.songs = (await attempt(api.songs())) ?? app.songs;
    if (!mini) await loadPlaylists();
  };
  await Promise.all([
    listen<PlayerState>("player", ({ payload }) => {
      app.player = payload;
      app.position = payload.position;
    }),
    listen<number>("position", ({ payload }) => (app.position = payload)),
    listen("library", reload),
    listen<number>("scan", ({ payload }) => {
      if (app.scanning !== null) app.scanning = payload;
    }),
    listen<Settings>("settings", ({ payload }) => (app.settings = payload)),
    listen<string>("problem", ({ payload }) => toast(payload)),
  ]);
  app.settings = (await attempt(api.settings())) ?? null;
  app.player = (await attempt(api.player())) ?? app.player;
  app.position = app.player.position;
  await reload();
  app.ready = true;
  if (!mini) rescan(true);
}
