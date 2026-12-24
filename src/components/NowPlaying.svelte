<script lang="ts">
  import {
    act, app, closeOverlay, current, duration, go, openMenu, openOverlay, songMenu, toggleFavorite,
  } from "../lib/store.svelte";
  import { artistOf, clock, isPhone } from "../lib/util";
  import Controls from "./Controls.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  const song = $derived(current());
  $effect(() => { if (!song) closeOverlay(); });

  // Drag the sheet down to put it away.
  let y = $state(0);
  let dragging = $state(false);
  function grab(e: PointerEvent) {
    if ((e.target as HTMLElement).closest("button, input")) return;
    const from = e.clientY;
    const began = e.timeStamp;
    dragging = true;
    const move = (e: PointerEvent) => (y = Math.max(0, e.clientY - from));
    const end = (e: PointerEvent) => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", end);
      removeEventListener("pointercancel", end);
      dragging = false;
      const flick = y > 60 && y / (e.timeStamp - began) > 0.6;
      if (e.type === "pointerup" && (y > 160 || flick)) closeOverlay();
      else y = 0;
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
  }
</script>

{#if song}
  <section class={["now", dragging && "dragging"]} aria-label="Now playing" style:transform={y ? `translateY(${y}px)` : undefined} onpointerdown={grab}>
    <header class="row">
      <button class="icon" aria-label="Close player" onclick={closeOverlay}><Icon name="down" /></button>
      <span class="grow"></span>
      <button class="icon" aria-label="Queue" onclick={() => openOverlay({ queue: true })}><Icon name="queue" /></button>
      <button class="icon" aria-label="More" onclick={(e) => openMenu(e, songMenu(song))}><Icon name="more" /></button>
    </header>
    <div class="body">
      <div class="art"><Cover {song} /></div>
      <div class="panel">
        <div class="row head">
          <div class="grow">
            <h1>{song.title}</h1>
            <button class="artist dim" onclick={() => go("artist", song.artist)}>{artistOf(song)}</button>
          </div>
          <button class={["icon", song.favorite && "on"]} onclick={() => toggleFavorite(song)}
            aria-label={song.favorite ? "Remove from favorites" : "Add to favorites"}>
            <Icon name={song.favorite ? "heartOn" : "heart"} size={24} /></button>
        </div>
        <div>
          <Slider value={app.position} max={duration()} step={0.1} lazy label="Position" text={clock(app.position)}
            onchange={(to) => act({ do: "seek", to })} />
          <div class="row num dim"><span class="grow">{clock(app.position)}</span>{clock(duration())}</div>
        </div>
        <Controls big />
        <div class="tune">
          {#if !isPhone}
            <span class="dim">Volume</span>
            <Slider value={app.player.volume} max={1} label="Volume" onchange={(to) => act({ do: "volume", to })} />
            <span class="num">{Math.round(app.player.volume * 100)}%</span>
          {/if}
          <span class="dim">Speed</span>
          <Slider value={app.player.speed} min={0.5} max={2} step={0.05} label="Speed" onchange={(to) => act({ do: "speed", to })} />
          <button class="num" title="Reset to normal speed" onclick={() => act({ do: "speed", to: 1 })}>{app.player.speed.toFixed(2)}×</button>
        </div>
      </div>
    </div>
  </section>
{/if}

<style>
  .now {
    position: fixed; inset: 0; z-index: 20; background: var(--bg); display: flex; flex-direction: column;
    padding: env(safe-area-inset-top) 0 max(env(safe-area-inset-bottom), var(--bottom, 0px));
    animation: up 0.22s cubic-bezier(0.2, 0.8, 0.2, 1); transition: transform 0.18s; touch-action: none;
  }
  .dragging { transition: none; }
  header { padding: 10px 12px; }
  .body {
    flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, min(46vw, 68vh)) minmax(280px, 440px);
    gap: 56px; align-items: center; justify-content: center; padding: 0 32px 40px;
  }
  .art { --r-cover: 6px; }
  .panel { display: grid; gap: 28px; }
  .head { align-items: flex-start; }
  h1 { font-size: clamp(22px, 3vw, 34px); display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .artist { font-size: 16px; margin-top: 6px; text-align: left; }
  .artist:hover { color: var(--text); text-decoration: underline; }
  .tune { display: grid; grid-template-columns: auto 1fr 48px; align-items: center; gap: 6px 14px; }
  .tune .num { text-align: right; }
  @keyframes up { from { transform: translateY(60px); opacity: 0; } }
  @media (max-width: 760px) {
    .body { grid-template-columns: minmax(0, 1fr); align-content: space-evenly; justify-items: center; gap: 16px; padding: 0 24px 20px; }
    .art { width: min(100%, 42vh); }
    .panel { width: 100%; gap: 18px; }
  }
</style>
