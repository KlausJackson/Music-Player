<script lang="ts">
  import { api, type Group, type SongPatch } from "../lib/api";
  import Collection from "../components/Collection.svelte";
  import SongList from "../components/SongList.svelte";
  import { app, attempt, go, groupsOf, type MenuItem } from "../lib/store.svelte";
  import { sortSongs, UNKNOWN } from "../lib/util";

  let { group, name }: { group: Group; name: string } = $props();

  const songs = $derived(sortSongs(groupsOf(group).find((g) => g.name === name)?.songs ?? [], "title", false));
  const label = $derived(name || UNKNOWN);

  const add = (): SongPatch =>
    group === "artist" ? { artist: name } : group === "genre" ? { addGenre: name } : { addTag: name };
  const remove = (): SongPatch =>
    group === "artist" ? { artist: "" } : group === "genre" ? { removeGenre: name } : { removeTag: name };

  const menu = $derived<MenuItem[]>(
    name === "" ? [] : [
      {
        label: "Rename…", icon: "edit",
        run: () => (app.dialog = {
          kind: "prompt", title: `Rename ${group}`, value: name, action: "Rename",
          done: async (to) => {
            await attempt(api.renameGroup(group, name, to));
            location.replace(`#/${group}/${encodeURIComponent(to)}`);
          },
        }),
      },
      {
        label: `Delete ${group}`, icon: "trash", danger: true,
        run: () => (app.dialog = {
          kind: "confirm", title: `Delete “${name}”?`, action: "Delete",
          text: group === "artist"
            ? "Its songs stay in your library and move to “Unknown artist”."
            : `The ${group} is removed from its songs. The songs stay in your library.`,
          done: async () => {
            await attempt(api.renameGroup(group, name, null));
            go("library", group);
          },
        }),
      },
    ],
  );
</script>

<Collection name={label} {songs} {menu}
  onadd={() => (app.dialog = {
    kind: "pick", title: `Add songs to “${label}”`, exclude: songs.map((s) => s.id),
    done: (ids) => attempt(api.updateSongs(ids, add())),
  })}>
  {#if songs.length}
    <SongList {songs} extra={name === "" ? undefined : (s) => [
      { label: `Remove from ${group}`, icon: "close", run: () => attempt(api.updateSongs([s.id], remove())) },
    ]} />
  {:else}
    <div class="empty"><h2>No songs here</h2><p>Use “Add songs” to fill this {group}.</p></div>
  {/if}
</Collection>
