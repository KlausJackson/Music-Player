<script lang="ts">
  import type { Song } from "../lib/api";
  import Cover from "../components/Cover.svelte";
  import Empty from "../components/Empty.svelte";
  import Icon from "../components/Icon.svelte";
  import SongList from "../components/SongList.svelte";
  import { HOME_SECTIONS } from "../lib/constants";
  import { app, go, saveSettings, shuffleSongs, songsById } from "../lib/store.svelte";
  import { plural, sortSongs } from "../lib/util";

  const LIMIT = 5;
  let editing = $state(false);
  let expanded = $state<string | null>(null);
  const layout = $derived(app.settings?.home ?? []);

  const lists = $derived<Record<string, Song[]>>({
    recent: app.songs.filter((s) => s.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!),
    added: sortSongs(app.songs, "added", true),
    top: sortSongs(app.songs.filter((s) => s.playCount), "playCount", true),
    favorites: sortSongs(app.songs.filter((s) => s.favorite), "title", false),
  });

  function move(i: number, by: number) {
    const home = $state.snapshot(layout);
    [home[i], home[i + by]] = [home[i + by], home[i]];
    saveSettings({ home });
  }
  const toggle = (i: number) =>
    saveSettings({ home: $state.snapshot(layout).map((h, j) => (i === j ? { ...h, on: !h.on } : h)) });
</script>

<header class="row wrap">
  <h1 class="grow">Home</h1>
  {#if app.songs.length}
    <button class="btn main" onclick={() => shuffleSongs(app.songs)}><Icon name="shuffle" size={18} />Shuffle all</button>
    <button class="btn" aria-pressed={editing} onclick={() => (editing = !editing)}>{editing ? "Done" : "Customize"}</button>
  {/if}
</header>

{#if !app.songs.length}
  <Empty />
{:else if editing}
  <p class="dim">Choose what Home shows, and in which order.</p>
  <ul>
    {#each layout as h, i (h.id)}
      <li class="row">
        <label class="grow row"><input type="checkbox" checked={h.on} onchange={() => toggle(i)} />{HOME_SECTIONS[h.id]}</label>
        <button class="icon up" aria-label="Move {HOME_SECTIONS[h.id]} up" disabled={i === 0} onclick={() => move(i, -1)}><Icon name="down" /></button>
        <button class="icon" aria-label="Move {HOME_SECTIONS[h.id]} down" disabled={i === layout.length - 1} onclick={() => move(i, 1)}><Icon name="down" /></button>
      </li>
    {/each}
  </ul>
{:else}
  <div class="sections">
    {#each layout.filter((h) => h.on) as { id } (id)}
      {#if id === "playlists"}
        {#if app.playlists.length}
          <section class="wide">
            <div class="row head"><h2 class="grow">Playlists</h2><button class="more" onclick={() => go("playlists")}>View all</button></div>
            <div class="tiles">
              {#each app.playlists.slice(0, 12) as p (p.id)}
                <button class="tile" onclick={() => go("playlist", p.id)}>
                  <Cover song={songsById(p.songIds).find((s) => s.hasCover)} name={p.name} />
                  <b class="clip">{p.name}</b><span class="dim num">{plural(p.songIds.length, "song")}</span>
                </button>
              {/each}
            </div>
          </section>
        {/if}
      {:else if lists[id]?.length}
        {const all = $derived(lists[id])}
        {const open = $derived(expanded === id)}
        <section class={[open && "wide"]}>
          <div class="row head">
            <h2 class="grow">{HOME_SECTIONS[id]}</h2>
            {#if all.length > LIMIT}
              <button class="more" onclick={() => (expanded = open ? null : id)}>{open ? "Show less" : `View all ${all.length}`}</button>
            {/if}
          </div>
          <SongList songs={open ? all : all.slice(0, LIMIT)} compact={!open} />
        </section>
      {/if}
    {/each}
  </div>
{/if}

<style>
  header { margin-bottom: 24px; }
  .sections { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr)); gap: 36px 40px; }
  .wide { grid-column: 1 / -1; }
  .head { margin-bottom: 8px; }
  .more { color: var(--dim); font-weight: 600; min-height: 32px; }
  .more:hover { color: var(--text); }
  .tiles { display: grid; grid-auto-flow: column; grid-auto-columns: 132px; gap: 16px; overflow-x: auto; scrollbar-width: none; }
  .tile { display: grid; text-align: left; min-width: 0; }
  .tile b { margin-top: 8px; }
  ul { list-style: none; padding: 0; margin: 12px 0; max-width: 520px; }
  li { min-height: 52px; border-bottom: 1px solid var(--line); }
  label { gap: 14px; min-height: 44px; font-weight: 600; }
  input { width: 18px; height: 18px; accent-color: var(--accent); }
  .up { rotate: 180deg; }
</style>
