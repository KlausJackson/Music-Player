<script lang="ts">
  import type { Song } from "../lib/api";
  import {
    app, current, act, openMenu, playSongs, songMenu, toggleFavorite, type MenuItem,
  } from "../lib/store.svelte";
  import { artistOf, clock } from "../lib/util";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    songs: Song[];
    /** Marks and plays rows by queue entry instead of by song. */
    uids?: number[];
    onmove?: (from: number, to: number) => void;
    extra?: (song: Song, index: number) => MenuItem[];
    compact?: boolean;
  }
  let { songs, uids, onmove, extra, compact = false }: Props = $props();

  const albums = $derived(!compact && songs.some((s) => s.album));

  const ROW = 56;
  let root: HTMLElement;
  let first = $state(0);
  let last = $state(30);

  // Only the rows on screen exist, so libraries of any size scroll smoothly.
  function measure() {
    if (!root) return;
    const top = root.getBoundingClientRect().top;
    first = Math.max(0, Math.floor(-top / ROW) - 6);
    last = Math.ceil((innerHeight - top) / ROW) + 6;
  }
  $effect(() => {
    void songs.length;
    measure();
    const opts = { capture: true, passive: true };
    addEventListener("scroll", measure, opts);
    addEventListener("resize", measure);
    return () => {
      removeEventListener("scroll", measure, opts);
      removeEventListener("resize", measure);
    };
  });

  const rows = $derived(
    songs.slice(first, last).map((song, i) => ({ song, i: first + i, key: uids?.[first + i] ?? song.id })),
  );
  const isCurrent = (song: Song, i: number) =>
    uids ? app.player.queue[app.player.index]?.uid === uids[i] : current()?.id === song.id;

  function open(song: Song, i: number) {
    if (isCurrent(song, i)) act({ do: "toggle" });
    else if (uids) act({ do: "jump", uid: uids[i] });
    else playSongs(songs, i);
  }

  let drag = $state<{ from: number; to: number } | null>(null);
  function grab(e: PointerEvent, from: number) {
    const handle = e.currentTarget as HTMLElement;
    handle.setPointerCapture(e.pointerId);
    drag = { from, to: from };
    const move = (e: PointerEvent) => {
      const y = e.clientY - root.getBoundingClientRect().top;
      drag = { from, to: Math.min(songs.length - 1, Math.max(0, Math.floor(y / ROW))) };
      const box = root.closest(".scroll");
      const r = box?.getBoundingClientRect();
      if (r && e.clientY < r.top + 60) box!.scrollBy(0, -14);
      if (r && e.clientY > r.bottom - 60) box!.scrollBy(0, 14);
    };
    const end = (e: PointerEvent) => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", end);
      removeEventListener("pointercancel", end);
      if (e.type === "pointerup" && drag && drag.to !== from) onmove?.(from, drag.to);
      drag = null;
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
  }

  function gripKey(e: KeyboardEvent, i: number) {
    const to = i + (e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0);
    if (to === i || to < 0 || to >= songs.length) return;
    e.preventDefault();
    e.stopPropagation();
    onmove?.(i, to);
  }
</script>

<div class={["list", compact && "compact"]} bind:this={root} style:height="{songs.length * ROW}px" role="list">
  {#each rows as { song, i, key } (key)}
    {const on = $derived(isCurrent(song, i))}
    <div class={["song", on && "on", (drag?.from === i) && "lifted"]} role="listitem"
      style:transform="translateY({i * ROW}px)" oncontextmenu={(e) => openMenu(e, songMenu(song, extra?.(song, i)))}>
      {#if onmove}
        <button class="grip" aria-label="Reorder {song.title}" title="Drag to reorder"
          onpointerdown={(e) => grab(e, i)} onkeydown={(e) => gripKey(e, i)}>
          <Icon name="grip" size={16} />
        </button>
      {/if}
      <button class="open" onclick={() => open(song, i)} aria-label="Play {song.title} by {artistOf(song)}">
        <span class="art">
          <Cover {song} />
          {#if on}<span class="state"><Icon name={app.player.playing ? "pause" : "play"} size={18} /></span>{/if}
        </span>
        <span class="text">
          <span class="title clip">{song.title}</span>
          <span class="dim small clip">{artistOf(song)}</span>
        </span>
        {#if albums}<span class="album dim small clip">{song.album}</span>{/if}
        {#if !uids}
          <span class="plays dim small num">{song.playCount ? `${song.playCount} ${song.playCount === 1 ? "play" : "plays"}` : ""}</span>
        {/if}
        <span class="dim small num">{clock(song.durationMs / 1000)}</span>
      </button>
      {#if !compact}
        <button class={["icon heart", song.favorite && "on"]} onclick={() => toggleFavorite(song)}
          aria-label={song.favorite ? "Remove from favorites" : "Add to favorites"}>
          <Icon name={song.favorite ? "heartOn" : "heart"} size={18} />
        </button>
      {/if}
      <button class="icon" aria-label="More for {song.title}" onclick={(e) => openMenu(e, songMenu(song, extra?.(song, i)))}>
        <Icon name="more" size={18} />
      </button>
    </div>
  {/each}
  {#if drag && drag.to !== drag.from}
    <div class="drop" style:top="{(drag.to + (drag.to > drag.from ? 1 : 0)) * ROW}px"></div>
  {/if}
</div>

<style>
  .list { position: relative; margin: 0 -8px; }
  .song { position: absolute; inset: 0 0 auto; height: 56px; display: flex; align-items: center; padding: 0 4px 0 8px; border-radius: 4px; }
  .open { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; gap: 12px; text-align: left; }
  .art { position: relative; width: 42px; flex: none; }
  .state { position: absolute; inset: 0; display: grid; place-items: center; background: #141414b0; color: #ffb52e; border-radius: 4px; }
  .text { flex: 1; min-width: 0; display: grid; }
  .title { font-weight: 550; }
  .on .title { color: var(--accent-text); }
  .small { font-size: 12.5px; }
  .album { width: 24%; }
  .plays { width: 68px; text-align: right; }
  .grip { width: 28px; height: 100%; display: grid; place-items: center; color: var(--dim); cursor: grab; touch-action: none; }
  .lifted { opacity: 0.5; }
  .drop { position: absolute; left: 0; right: 0; height: 2px; background: var(--accent); pointer-events: none; }
  @media (hover: hover) {
    .song:hover { background: var(--hover); }
  }
  @media (max-width: 900px) { .album { display: none; } }
  @media (max-width: 560px) {
    .heart { display: none; }
    .plays { width: auto; }
    .open { gap: 10px; }
  }
</style>
