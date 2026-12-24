<script lang="ts">
  import { act, app, closeOverlay, songById } from "../lib/store.svelte";
  import type { Song } from "../lib/api";
  import { length, plural } from "../lib/util";
  import Icon from "./Icon.svelte";
  import SongList from "./SongList.svelte";

  const entries = $derived(
    app.player.queue
      .map((q) => ({ uid: q.uid, song: songById(q.songId) }))
      .filter((q): q is { uid: number; song: Song } => !!q.song),
  );
  const songs = $derived(entries.map((e) => e.song));
  const uids = $derived(entries.map((e) => e.uid));
</script>

<button class="shade" aria-label="Close queue" onclick={closeOverlay}></button>
<aside class="queue" aria-label="Queue">
  <header class="row">
    <div class="grow">
      <h2>Queue</h2>
      <span class="dim num">{plural(songs.length, "song")}, {length(songs)}</span>
    </div>
    <button class="btn" disabled={!songs.length} onclick={() => act({ do: "clear" })}>Clear</button>
    <button class="icon" aria-label="Close" onclick={closeOverlay}><Icon name="close" /></button>
  </header>
  <div class="scroll">
    {#if songs.length}
      <SongList {songs} {uids} compact
        onmove={(from, to) => act({ do: "move", uid: uids[from], to })}
        extra={(_, i) => [{ label: "Remove from queue", icon: "close", run: () => act({ do: "remove", uid: uids[i] }) }]} />
    {:else}
      <div class="empty"><p>Nothing queued. Play a song, or use its menu to add it here.</p></div>
    {/if}
  </div>
</aside>

<style>
  .shade { position: fixed; inset: 0; background: #0006; z-index: 30; }
  .queue {
    position: fixed; z-index: 31; inset: 0 0 0 auto; width: min(420px, 100%); background: var(--raised);
    display: flex; flex-direction: column; animation: in 0.18s ease-out;
    padding: env(safe-area-inset-top) 0 max(env(safe-area-inset-bottom), var(--bottom, 0px));
  }
  header { padding: 16px 12px 12px 20px; }
  .scroll { flex: 1; overflow-y: auto; padding: 0 16px 16px; }
  @keyframes in { from { transform: translateX(40px); opacity: 0; } }
</style>
