<script lang="ts">
  import { api, type Song } from "../lib/api";
  import { GENRES } from "../lib/constants";
  import { attempt, groupsOf } from "../lib/store.svelte";
  import { clock, guessFromFile, plural } from "../lib/util";
  import Chips from "./Chips.svelte";
  import Cover from "./Cover.svelte";

  let { song, close }: { song: Song; close: () => void } = $props();
  // The form edits its own copy; nothing changes until Save.
  // svelte-ignore state_referenced_locally
  let f = $state({
    title: song.title, artist: song.artist, album: song.album,
    genres: [...song.genres], tags: [...song.tags],
  });

  const guess = $derived(song.artist ? null : guessFromFile(song.path));
  const day = (t: number) => new Date(t).toLocaleDateString(undefined, { dateStyle: "medium" });
  const facts = $derived([
    clock(song.durationMs / 1000),
    `${(song.size / 1048576).toFixed(1)} MB`,
    song.bitrate && `${song.bitrate} kbps`,
    song.sampleRate && `${song.sampleRate / 1000} kHz`,
    plural(song.playCount, "play"),
    `added ${day(song.added)}`,
    song.lastPlayed && `last played ${day(song.lastPlayed)}`,
  ].filter(Boolean));

  async function save(e: Event) {
    e.preventDefault();
    await attempt(api.updateSongs([song.id], $state.snapshot(f)));
    close();
  }
</script>

<form onsubmit={save}>
  <div class="scroll">
    <div class="head">
      <div class="art"><Cover {song} /></div>
      <div class="grow">
        <h2>Song details</h2>
        <p class="dim num">{facts.join(" · ")}</p>
      </div>
    </div>
    {#if guess && (f.artist !== guess.artist || f.title !== guess.title)}
      <button type="button" class="chip guess" onclick={() => Object.assign(f, guess)}>
        <span class="clip">Use file name: <b>{guess.artist}</b>, <b>{guess.title}</b></span>
      </button>
    {/if}
    <label>Title<input type="text" bind:value={f.title} required /></label>
    <label>Artist<input type="text" bind:value={f.artist} list="artists" placeholder="Unknown artist" /></label>
    <datalist id="artists">
      {#each groupsOf("artist") as g (g.name)}{#if g.name}<option value={g.name}></option>{/if}{/each}
    </datalist>
    <label>Album<input type="text" bind:value={f.album} /></label>
    <Chips label="Genres" bind:values={f.genres} options={[...new Set([...GENRES, ...groupsOf("genre").map((g) => g.name)])]} />
    <Chips label="Tags" bind:values={f.tags} options={groupsOf("tag").map((g) => g.name)} />
    <p class="dim path">{song.path}</p>
  </div>
  <div class="row foot">
    <span class="grow dim">Changes stay in this app. The file isn't modified.</span>
    <button type="button" class="btn" onclick={close}>Cancel</button>
    <button class="btn main">Save</button>
  </div>
</form>

<style>
  form { display: flex; flex-direction: column; min-height: 0; flex: 1; }
  .scroll { overflow-y: auto; padding: 20px; display: grid; gap: 14px; }
  .head { display: flex; gap: 16px; align-items: center; }
  .art { width: 84px; flex: none; }
  label { display: grid; gap: 4px; font-weight: 600; }
  input { font-weight: 400; }
  .guess { max-width: 100%; justify-self: start; }
  .path { font-size: 12px; overflow-wrap: anywhere; user-select: text; -webkit-user-select: text; }
  .foot { padding: 14px 20px; border-top: 1px solid var(--line); }
  .foot span { font-size: 12.5px; }
</style>
