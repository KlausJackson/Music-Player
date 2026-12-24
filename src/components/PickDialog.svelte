<script lang="ts">
  import { app } from "../lib/store.svelte";
  import { artistOf, plural, search, sortSongs } from "../lib/util";

  interface Props { title: string; exclude: string[]; done: (ids: string[]) => unknown; close: () => void }
  let { title, exclude, done, close }: Props = $props();
  let query = $state("");
  let picked = $state<string[]>([]);
  const skip = $derived(new Set(exclude));
  const all = $derived(sortSongs(app.songs.filter((s) => !skip.has(s.id)), "title", false));
  const found = $derived(search(all, query));

  const toggle = (id: string) =>
    (picked = picked.includes(id) ? picked.filter((x) => x !== id) : [...picked, id]);
</script>

<div class="top">
  <h2>{title}</h2>
  <input type="search" bind:value={query} placeholder="Search songs" aria-label="Search songs" />
</div>
<div class="found">
  {#each found.slice(0, 300) as s (s.id)}
    <label>
      <input type="checkbox" checked={picked.includes(s.id)} onchange={() => toggle(s.id)} />
      <span class="grow"><span class="clip name">{s.title}</span><span class="clip name dim">{artistOf(s)}</span></span>
    </label>
  {:else}
    <p class="dim none">{all.length ? "No songs match." : "Every song is already here."}</p>
  {/each}
  {#if found.length > 300}<p class="dim none">Showing 300 of {found.length}. Search to narrow it down.</p>{/if}
</div>
<div class="row foot">
  <span class="dim grow num">{plural(picked.length, "song")} selected</span>
  <button class="btn" onclick={close}>Cancel</button>
  <button class="btn main" disabled={!picked.length} onclick={() => { done($state.snapshot(picked)); close(); }}>Add</button>
</div>

<style>
  .top { display: grid; gap: 12px; padding: 20px 20px 12px; }
  .found { flex: 1; min-height: 180px; overflow-y: auto; padding: 0 12px; }
  label { display: flex; align-items: center; gap: 12px; min-height: 48px; padding: 4px 8px; border-radius: 4px; cursor: pointer; }
  label:hover { background: var(--hover); }
  input[type="checkbox"] { width: 18px; height: 18px; accent-color: var(--accent); }
  .name { display: block; }
  .none { padding: 24px 8px; }
  .foot { padding: 14px 20px; border-top: 1px solid var(--line); }
</style>
