<script lang="ts">
  import { api } from "../lib/api";
  import { app, playlistChange, type Dialog } from "../lib/store.svelte";
  import { plural } from "../lib/util";
  import Icon from "./Icon.svelte";

  type Ask = Extract<Dialog, { kind: "prompt" | "confirm" | "playlist" }>;
  let { d, close }: { d: Ask; close: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let value = $state(d.kind === "prompt" ? d.value : "");
  const focus = (el: HTMLInputElement) => el.select();

  function submit(e: Event) {
    e.preventDefault();
    const v = value.trim();
    if (d.kind === "confirm") d.done();
    else if (!v) return;
    else if (d.kind === "prompt") d.done(v);
    else playlistChange(api.createPlaylist(v, d.ids), `Created “${v}”`);
    close();
  }
  function add(id: string, name: string) {
    if (d.kind === "playlist") playlistChange(api.addToPlaylist(id, d.ids), `Added to “${name}”`);
    close();
  }
</script>

<form onsubmit={submit}>
  <h2>{d.kind === "playlist" ? "Add to playlist" : d.title}</h2>
  {#if d.kind === "confirm"}
    <p class="dim">{d.text}</p>
  {:else}
    {#if d.kind === "playlist" && app.playlists.length}
      <div class="lists">
        {#each app.playlists as p (p.id)}
          {const has = $derived(d.ids.every((id) => p.songIds.includes(id)))}
          <button type="button" class="list" disabled={has} onclick={() => add(p.id, p.name)}>
            <span class="grow clip">{p.name}</span>
            <span class="dim num">{plural(p.songIds.length, "song")}</span>
            {#if has}<Icon name="check" size={16} />{/if}
          </button>
        {/each}
      </div>
    {/if}
    <input type="text" bind:value {@attach focus} aria-label={d.kind === "playlist" ? "New playlist name" : d.title}
      placeholder={d.kind === "playlist" ? "New playlist name" : ""} />
  {/if}
  <div class="row end">
    <button type="button" class="btn" onclick={close}>Cancel</button>
    <button class="btn main" disabled={d.kind !== "confirm" && !value.trim()}>
      {d.kind === "playlist" ? "Create playlist" : d.action}</button>
  </div>
</form>

<style>
  form { display: grid; gap: 16px; padding: 20px; min-height: 0; }
  .end { justify-content: flex-end; }
  .lists { overflow-y: auto; max-height: 45vh; margin: 0 -8px; }
  .list { width: 100%; min-height: 44px; padding: 0 8px; display: flex; align-items: center; gap: 12px; text-align: left; border-radius: 4px; }
  .list:hover:not(:disabled) { background: var(--hover); }
</style>
