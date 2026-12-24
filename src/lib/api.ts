import { invoke } from "@tauri-apps/api/core";

export interface Song {
  id: string;
  path: string;
  title: string;
  artist: string;
  album: string;
  genres: string[];
  tags: string[];
  durationMs: number;
  size: number;
  bitrate: number | null;
  sampleRate: number | null;
  hasCover: boolean;
  added: number;
  lastPlayed: number | null;
  playCount: number;
  favorite: boolean;
}

export interface Playlist {
  id: string;
  name: string;
  pinned: boolean;
  updated: number;
  songIds: string[];
}

export type Repeat = "off" | "all" | "one";

export interface PlayerState {
  queue: { uid: number; songId: string }[];
  index: number;
  playing: boolean;
  position: number;
  duration: number;
  volume: number;
  speed: number;
  repeat: Repeat;
  shuffle: boolean;
}

export interface Settings {
  folders: string[];
  eq: { enabled: boolean; bands: number[] };
  eqPreset: string;
  replayGain: boolean;
  theme: "system" | "light" | "dark";
  home: { id: string; on: boolean }[];
  keepPlaying: boolean;
}

export type Group = "artist" | "genre" | "tag";

export type SongPatch = Partial<
  Pick<Song, "title" | "artist" | "album" | "genres" | "tags" | "favorite"> & {
    addGenre: string;
    removeGenre: string;
    addTag: string;
    removeTag: string;
  }
>;

export type Action =
  | { do: "play"; songs: string[]; start: number }
  | { do: "append" | "playNext"; songs: string[] }
  | { do: "remove" | "jump"; uid: number }
  | { do: "move"; uid: number; to: number }
  | { do: "seek" | "volume" | "speed"; to: number }
  | { do: "repeat"; to: Repeat }
  | { do: "shuffle"; on: boolean }
  | { do: "clear" | "pause" | "toggle" | "next" | "previous" };

export interface ScanResult {
  total: number;
  added: number;
  missing: number;
}

export const api = {
  songs: () => invoke<Song[]>("get_songs"),
  playlists: () => invoke<Playlist[]>("get_playlists"),
  scan: () => invoke<ScanResult>("scan"),
  updateSongs: (ids: string[], patch: SongPatch) => invoke<void>("update_songs", { ids, patch }),
  renameGroup: (group: Group, from: string, to: string | null) =>
    invoke<void>("rename_group", { group, from, to }),
  cover: (id: string) => invoke<ArrayBuffer>("cover", { id }),
  createPlaylist: (name: string, songs: string[]) =>
    invoke<string>("create_playlist", { name, songs }),
  editPlaylist: (id: string, change: { name?: string; pinned?: boolean }) =>
    invoke<void>("edit_playlist", { id, ...change }),
  deletePlaylist: (id: string) => invoke<void>("delete_playlist", { id }),
  addToPlaylist: (id: string, songs: string[]) => invoke<void>("add_to_playlist", { id, songs }),
  removeFromPlaylist: (id: string, songs: string[]) =>
    invoke<void>("remove_from_playlist", { id, songs }),
  orderPlaylist: (id: string, songs: string[]) => invoke<void>("order_playlist", { id, songs }),
  exportPlaylist: (id: string, file: string) => invoke<void>("export_playlist", { id, file }),
  importPlaylist: (file: string) => invoke<[string, number]>("import_playlist", { file }),
  player: () => invoke<PlayerState>("get_player"),
  act: (action: Action) => invoke<void>("player", { action }),
  settings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  toggleMini: () => invoke<void>("toggle_mini"),
  showMain: () => invoke<void>("show_main"),
  requestAccess: () => invoke<boolean>("request_access"),
};
