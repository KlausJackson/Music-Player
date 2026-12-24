<script module lang="ts">
  import type { SortKey } from "../lib/util";
  // Remembered while the app is open.
  let sort = $state<{ key: SortKey; desc: boolean }>({ key: "title", desc: false });
</script>

<script lang="ts">
  import { api, type Group } from "../lib/api";
  import Cover from "../components/Cover.svelte";
  import Empty from "../components/Empty.svelte";
  import Icon from "../components/Icon.svelte";
  import SongList from "../components/SongList.svelte";
  import { app, attempt, go, groupsOf, openMenu, playSongs, shuffleSongs } from "../lib/store.svelte";
  import { length, plural, sortSongs, UNKNOWN } from "../lib/util";

  let { tab }: { tab: string } = $props();

  const tabs = [["songs", "Songs"], ["artist", "Artists"], ["genre", "Genres"], ["tag", "Tags"]];
  const sorts: [SortKey, string, boolean][] = [
    ["title", "Title", false], ["artist", "Artist", false], ["added", "Recently added", true],
    ["playCount", "Most played", true], ["durationMs", "Longest", true],
  ];
  const songs = $derived(sortSongs(app.songs, sort.key, sort.desc));
  const group = $derived(tab === "songs" ? null : (tab as Group));
  const groups = $derived(group ? groupsOf(group) : []);

  function create(g: Group) {
    app.dialog = {
      kind: "prompt", title: `New ${g}`, value: "", action: "Choose songs",
      done: (name) =>
        setTimeout(() => {
          app.dialog = {
            kind: "pick", title: `Add songs to “${name}”`, exclude: [],
            done: async (ids) => {
              const patch = g === "artist" ? { artist: name } : g === "genre" ? { addGenre: name } : { addTag: name };
              await attempt(api.updateSongs(ids, patch));
              go(g, name);
            },
          };
        }),
    };
  }
</script>

<header class="row wrap">
  <div class="tabs">
    {#each tabs as [id, label] (id)}
      <a href="#/library/{id}" class={[(tab === id) && "on"]} aria-current={tab === id ? "page" : undefined}>{label}</a>
    {/each}
  </div>
</header>

{#if !app.songs.length}
  <Empty />
{:else if !group}
  <div class="row wrap bar">
    <button class="btn main" onclick={() => playSongs(songs)}><Icon name="play" size={16} />Play</button>
    <button class="btn" onclick={() => shuffleSongs(songs)}><Icon name="shuffle" size={16} />Shuffle</button>
    <span class="dim num grow">{plural(songs.length, "song")}, {length(songs)}</span>
    <button class="btn" onclick={(e) => openMenu(e, sorts.map(([key, label, desc]) => ({
        label, icon: sort.key === key ? "check" : undefined, run: () => (sort = { key, desc }),
      })))}><Icon name="sort" size={16} />{sorts.find((s) => s[0] === sort.key)?.[1]}</button>
  </div>
  <SongList {songs} />
{:else}
  <div class="row wrap bar">
    <span class="dim num grow">{plural(groups.length, group)}</span>
    <button class="btn" onclick={() => create(group)}><Icon name="plus" size={16} />New {group}</button>
  </div>
  {#if groups.length}
    <div class="grid">
      {#each groups as g (g.name)}
        <button class="card" onclick={() => go(group, g.name)}>
          <span class="art"><Cover song={g.songs.find((s) => s.hasCover)} name={g.name || UNKNOWN} /></span>
          <span class="grow">
            <b class="clip">{g.name || UNKNOWN}</b>
            <span class="dim num">{plural(g.songs.length, "song")}, {length(g.songs)}</span>
          </span>
        </button>
      {/each}
    </div>
  {:else}
    <div class="empty">
      <h2>No {group}s yet</h2>
      <p>{group === "tag" ? "Tags group songs any way you like: a mood, a trip, a workout." : "Create one here, or set it in a song's details."}</p>
    </div>
  {/if}
{/if}

<style>
  .tabs { display: flex; gap: 24px; overflow-x: auto; scrollbar-width: none; }
  .tabs a { font-size: clamp(22px, 4vw, 30px); font-weight: 750; letter-spacing: -0.02em; color: var(--dim); text-decoration: none; opacity: 0.75; }
  .tabs a.on { color: var(--text); opacity: 1; }
  .bar { margin: 20px 0 12px; gap: 10px; }
  .bar span { padding-left: 4px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 270px), 1fr)); gap: 4px 16px; margin: 0 -8px; }
  .card { display: flex; align-items: center; gap: 14px; padding: 8px; text-align: left; border-radius: 4px; min-width: 0; }
  .card b { display: block; }
  .art { width: 56px; flex: none; }
  @media (max-width: 560px) { .bar span:not(:first-child) { order: 1; flex-basis: 100%; } .bar .btn:last-child { margin-left: auto; } }
  @media (hover: hover) { .card:hover { background: var(--hover); } .tabs a:hover { opacity: 1; } }
</style>
