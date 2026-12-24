import { open, save } from "@tauri-apps/plugin-dialog";
import { api, type Playlist } from "./api";
import { app, attempt, go, loadPlaylists, rescan, saveSettings, toast } from "./store.svelte";
import { plural } from "./util";

export async function addFolder() {
  const dir = await attempt(open({ directory: true, title: "Choose music folder" }));
  if (!dir || !app.settings) return;
  await saveSettings({ folders: [...app.settings.folders, dir] });
  await rescan();
}

const filters = [{ name: "Playlist", extensions: ["m3u8", "m3u"] }];

export async function exportPlaylist(p: Playlist) {
  const safe = p.name.replace(/[\\/:*?"<>|]/g, "_");
  const file = await attempt(save({ defaultPath: `${safe}.m3u8`, filters }));
  if (file && (await attempt(api.exportPlaylist(p.id, file).then(() => true)))) toast("Playlist exported");
}

export async function importPlaylist() {
  const file = await attempt(open({ filters }));
  if (!file) return;
  const r = await attempt(api.importPlaylist(file));
  if (!r) return;
  await loadPlaylists();
  go("playlist", r[0]);
  if (r[1]) toast(`${plural(r[1], "entry").replace("entrys", "entries")} skipped: not in your library`);
}
