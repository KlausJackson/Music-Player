<script lang="ts">
  import { api } from "../lib/api";
  import Collection from "../components/Collection.svelte";
  import SongList from "../components/SongList.svelte";
  import { exportPlaylist } from "../lib/files";
  import { app, go, playlistChange, songsById, type MenuItem } from "../lib/store.svelte";
  import { isPhone } from "../lib/util";

  let { id }: { id: string } = $props();
  const list = $derived(app.playlists.find((p) => p.id === id));
  const songs = $derived(songsById(list?.songIds ?? []));

  const menu = $derived<MenuItem[]>(
    !list ? [] : [
      {
        label: "Rename…", icon: "edit",
        run: () => (app.dialog = {
          kind: "prompt", title: "Rename playlist", value: list.name, action: "Rename",
          done: (name) => playlistChange(api.editPlaylist(id, { name })),
        }),
      },
      {
        label: list.pinned ? "Unpin" : "Pin to top", icon: "pin",
        run: () => playlistChange(api.editPlaylist(id, { pinned: !list.pinned })),
      },
      ...(isPhone ? [] : [{ label: "Export…", icon: "export", run: () => exportPlaylist(list) }]),
      {
        label: "Delete playlist", icon: "trash", danger: true,
        run: () => (app.dialog = {
          kind: "confirm", title: `Delete “${list.name}”?`, action: "Delete",
          text: "The songs stay in your library.",
          done: async () => {
            await playlistChange(api.deletePlaylist(id));
            go("playlists");
          },
        }),
      },
    ],
  );

  function move(from: number, to: number) {
    const ids = [...list!.songIds];
    ids.splice(to, 0, ...ids.splice(from, 1));
    list!.songIds = ids;
    playlistChange(api.orderPlaylist(id, ids));
  }
</script>

{#if list}
  <Collection name={list.name} {songs} {menu}
    onadd={() => (app.dialog = {
      kind: "pick", title: `Add songs to “${list.name}”`, exclude: list.songIds,
      done: (ids) => playlistChange(api.addToPlaylist(id, ids)),
    })}>
    {#if songs.length}
      <SongList {songs} onmove={move} extra={(s) => [
        { label: "Remove from playlist", icon: "close", run: () => playlistChange(api.removeFromPlaylist(id, [s.id])) },
      ]} />
    {:else}
      <div class="empty"><h2>This playlist is empty</h2><p>Use “Add songs” to pick from your library.</p></div>
    {/if}
  </Collection>
{:else}
  <div class="empty"><h2>Playlist not found</h2></div>
{/if}
