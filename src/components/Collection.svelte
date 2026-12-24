<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Song } from "../lib/api";
  import { openMenu, playSongs, shuffleSongs, type MenuItem } from "../lib/store.svelte";
  import { length, plural } from "../lib/util";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  /** Header shared by artist, genre, tag and playlist pages. */
  interface Props {
    name: string; songs: Song[]; menu: MenuItem[]; onadd: () => void; children: Snippet;
  }
  let { name, songs, menu, onadd, children }: Props = $props();
</script>

<button class="back dim row" onclick={() => history.back()}><Icon name="back" size={16} />Back</button>
<header>
  <div class="art"><Cover song={songs.find((s) => s.hasCover)} {name} /></div>
  <div class="grow">
    <h1>{name}</h1>
    <p class="total num">{plural(songs.length, "song")} · {length(songs)}</p>
    <div class="row wrap">
      <button class="btn main" disabled={!songs.length} onclick={() => playSongs(songs)}><Icon name="play" size={16} />Play</button>
      <button class="btn" disabled={!songs.length} onclick={() => shuffleSongs(songs)}><Icon name="shuffle" size={16} />Shuffle</button>
      <button class="btn" onclick={onadd}><Icon name="plus" size={16} />Add songs</button>
      {#if menu.length}<button class="icon" aria-label="More for {name}" onclick={(e) => openMenu(e, menu)}><Icon name="more" /></button>{/if}
    </div>
  </div>
</header>
{@render children()}

<style>
  .back { margin: -8px 0 16px; font-weight: 600; min-height: 32px; }
  .back:hover { color: var(--text); }
  header { display: flex; gap: 28px; align-items: flex-end; margin-bottom: 24px; }
  .art { width: clamp(96px, 20vw, 200px); flex: none; }
  .total { font-size: 18px; margin: 8px 0 16px; }
  @media (max-width: 560px) { header { flex-direction: column; align-items: stretch; gap: 16px; } }
</style>
