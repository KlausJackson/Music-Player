<script module lang="ts">
  import { api } from "../lib/api";

  // Object URLs of loaded covers, oldest first; capped so big libraries stay light.
  const cache = new Map<string, Promise<string>>();

  function load(id: string): Promise<string> {
    let url = cache.get(id);
    if (!url) {
      url = api.cover(id).then((b) => URL.createObjectURL(new Blob([b])));
      cache.set(id, url);
      url.catch(() => {});
      if (cache.size > 150) {
        const [old, u] = cache.entries().next().value!;
        cache.delete(old);
        u.then((x) => setTimeout(() => URL.revokeObjectURL(x), 5000)).catch(() => {});
      }
    }
    return url;
  }
</script>

<script lang="ts">
  import type { Song } from "../lib/api";
  import { hash } from "../lib/util";

  /** Pass a song, or a name to draw a tile for an artist, genre, tag or playlist. */
  let { song, name = "" }: { song?: Song; name?: string } = $props();

  let url = $state<string>();
  $effect(() => {
    url = undefined;
    if (!song?.hasCover) return;
    let live = true;
    load(song.id).then((u) => live && (url = u), () => {});
    return () => (live = false);
  });

  // No artwork: cut the logo's stem and diagonals into a tile that is unique per song.
  const h = $derived(hash(song ? song.artist + song.title : name));
  const hue = $derived(hash(song ? song.artist || song.title : name) % 360);
  const stem = $derived(12 + (h % 4) * 6);
  const mid = $derived(34 + ((h >> 4) % 5) * 8);
  const flip = $derived((h >> 8) % 2 ? "translate(100 0) scale(-1 1)" : "");
</script>

<div class="cover">
  {#if url}
    <img src={url} alt="" draggable="false" onerror={() => (url = undefined)} />
  {:else}
    <svg viewBox="0 0 100 100" style:--h={hue} aria-hidden="true">
      <rect width="100" height="100" class="ground" />
      <g transform={flip}>
        <path d="M{stem + 116} {mid - 96} L{stem + 20} {mid} l96 96" class="arms" />
        <rect x={stem} width="16" height="100" class="mark" />
      </g>
    </svg>
  {/if}
</div>

<style>
  .cover { width: 100%; aspect-ratio: 1; overflow: hidden; flex: none; border-radius: var(--r-cover, 4px); }
  img, svg { width: 100%; height: 100%; object-fit: cover; display: block; }
  .ground { fill: oklch(0.36 0.05 var(--h)); }
  .mark { fill: oklch(0.72 0.07 var(--h)); }
  .arms { fill: none; stroke: oklch(0.55 0.06 var(--h)); stroke-width: 22; }
</style>
