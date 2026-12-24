<script lang="ts">
  import { api } from "../lib/api";
  import Cover from "../components/Cover.svelte";
  import Icon from "../components/Icon.svelte";
  import { importPlaylist } from "../lib/files";
  import { app, attempt, go, loadPlaylists, songsById } from "../lib/store.svelte";
  import { isPhone, length, plural } from "../lib/util";

  const create = () =>
    (app.dialog = {
      kind: "prompt", title: "New playlist", value: "", action: "Create",
      done: async (name) => {
        const id = await attempt(api.createPlaylist(name, []));
        await loadPlaylists();
        if (id) go("playlist", id);
      },
    });
</script>

<header class="row wrap">
  <h1 class="grow">Playlists</h1>
  {#if !isPhone}<button class="btn" onclick={importPlaylist}><Icon name="import" size={16} />Import</button>{/if}
  <button class="btn main" onclick={create}><Icon name="plus" size={16} />New playlist</button>
</header>

{#if app.playlists.length}
  <div class="grid">
    {#each app.playlists as p (p.id)}
      {const songs = $derived(songsById(p.songIds))}
      <button onclick={() => go("playlist", p.id)}>
        <Cover song={songs.find((s) => s.hasCover)} name={p.name} />
        <b class="row">{#if p.pinned}<Icon name="pin" size={14} />{/if}<span class="clip">{p.name}</span></b>
        <span class="dim num">{plural(songs.length, "song")}, {length(songs)}</span>
      </button>
    {/each}
  </div>
{:else}
  <div class="empty"><h2>No playlists yet</h2><p>Create one here, or use “Add to playlist” in any song's menu.</p></div>
{/if}

<style>
  header { margin-bottom: 24px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 24px 20px; }
  .grid button { text-align: left; min-width: 0; }
  b { margin-top: 10px; gap: 6px; }
</style>
