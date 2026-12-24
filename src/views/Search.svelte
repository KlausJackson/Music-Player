<script module lang="ts">
  let query = $state("");
</script>

<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import SongList from "../components/SongList.svelte";
  import { app, go, groupsOf } from "../lib/store.svelte";
  import { fold, isPhone, plural, search, sortSongs } from "../lib/util";

  const q = $derived(fold(query.trim()));
  const songs = $derived(q ? sortSongs(search(app.songs, query), "title", false) : []);
  const artists = $derived(q ? groupsOf("artist").filter((a) => a.name && fold(a.name).includes(q)) : []);
  const lists = $derived(q ? app.playlists.filter((p) => fold(p.name).includes(q)) : []);
  const focus = (el: HTMLInputElement) => { if (!isPhone) el.select(); };
</script>

<h1>Search</h1>
<input type="search" bind:value={query} {@attach focus} placeholder="Song, artist, album, genre or tag" aria-label="Search your library" />

{#if q}
  {#if artists.length || lists.length}
    <div class="hits">
      {#each artists.slice(0, 8) as a (a.name)}
        <button onclick={() => go("artist", a.name)}>
          <span class="art"><Cover song={a.songs.find((s) => s.hasCover)} name={a.name} /></span>
          <span class="grow"><b class="clip">{a.name}</b><span class="dim">Artist, {plural(a.songs.length, "song")}</span></span>
        </button>
      {/each}
      {#each lists.slice(0, 8) as p (p.id)}
        <button onclick={() => go("playlist", p.id)}>
          <span class="art"><Cover name={p.name} /></span>
          <span class="grow"><b class="clip">{p.name}</b><span class="dim">Playlist, {plural(p.songIds.length, "song")}</span></span>
        </button>
      {/each}
    </div>
  {/if}
  {#if songs.length}
    <SongList {songs} />
  {:else if !artists.length && !lists.length}
    <div class="empty"><h2>No matches for “{query.trim()}”</h2><p>Accents don't matter: “da vu” finds “Đà Vũ”.</p></div>
  {/if}
{/if}

<style>
  input { margin: 16px 0 20px; min-height: 48px; font-size: 16px; background: var(--raised); }
  .hits { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 250px), 1fr)); gap: 4px 12px; margin: 0 -8px 20px; }
  .hits button { display: flex; align-items: center; gap: 12px; padding: 8px; text-align: left; border-radius: 4px; min-width: 0; }
  .hits button:hover { background: var(--hover); }
  .hits b { display: block; }
  .art { width: 48px; flex: none; }
</style>
