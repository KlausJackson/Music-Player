<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Cover from "./components/Cover.svelte";
  import Icon from "./components/Icon.svelte";
  import { api } from "./lib/api";
  import { act, app, attempt, current, duration } from "./lib/store.svelte";
  import { theme } from "./lib/theme.svelte";
  import { artistOf } from "./lib/util";

  theme();
  const song = $derived(current());
</script>

<div class="mini" data-tauri-drag-region>
  <button class="art" aria-label="Open Music Player" onclick={() => attempt(api.showMain())}><Cover {song} name="mini" /></button>
  <div class="text" data-tauri-drag-region>
    <span class="clip title" data-tauri-drag-region>{song?.title ?? "Nothing playing"}</span>
    <span class="clip dim" data-tauri-drag-region>{song ? artistOf(song) : ""}</span>
    <div class="row">
      <button class="icon" aria-label="Previous" disabled={!song} onclick={() => act({ do: "previous" })}><Icon name="previous" size={18} /></button>
      <button class="icon" aria-label={app.player.playing ? "Pause" : "Play"} disabled={!song} onclick={() => act({ do: "toggle" })}><Icon name={app.player.playing ? "pause" : "play"} size={20} /></button>
      <button class="icon" aria-label="Next" disabled={!song} onclick={() => act({ do: "next" })}><Icon name="next" size={18} /></button>
    </div>
  </div>
  <button class="icon close" aria-label="Close mini player" onclick={() => getCurrentWindow().close()}><Icon name="close" size={14} /></button>
  <div class="bar" style:transform="scaleX({duration() ? Math.min(1, app.position / duration()) : 0})"></div>
</div>

<style>
  .mini { position: fixed; inset: 0; display: flex; gap: 12px; background: var(--raised); border: 1px solid var(--line); }
  .art { height: 100%; aspect-ratio: 1; flex: none; --r-cover: 0; }
  .text { flex: 1; min-width: 0; display: grid; align-content: center; }
  .title { font-weight: 650; padding-right: 28px; }
  .row { gap: 0; margin-left: -8px; }
  .icon { width: 36px; height: 32px; color: var(--text); }
  .close { position: absolute; top: 2px; right: 2px; width: 28px; height: 28px; color: var(--dim); }
  .bar { position: absolute; inset: auto 0 0; height: 3px; background: var(--accent); transform-origin: left; }
</style>
