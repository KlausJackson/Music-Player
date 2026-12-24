<script lang="ts">
  import { act, app, attempt, current, duration, openOverlay, toggleFavorite } from "../lib/store.svelte";
  import { api } from "../lib/api";
  import { artistOf, clock, isPhone } from "../lib/util";
  import Controls from "./Controls.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  const song = $derived(current());
  let unmuted = 1;
  function mute() {
    if (app.player.volume > 0) unmuted = app.player.volume;
    act({ do: "volume", to: app.player.volume > 0 ? 0 : unmuted });
  }
</script>

{#if song}
  <footer class="bar">
    <div class="seek">
      <span class="num dim time">{clock(app.position)}</span>
      <Slider value={app.position} max={duration()} step={0.1} lazy label="Position" text={clock(app.position)}
        onchange={(to) => act({ do: "seek", to })} />
      <span class="num dim time">{clock(duration())}</span>
    </div>
    <button class="song" onclick={() => openOverlay({ now: true })} aria-label="Open player: {song.title}">
      <span class="art"><Cover {song} /></span>
      <span class="text">
        <span class="title clip">{song.title}</span>
        <span class="dim clip">{artistOf(song)}</span>
      </span>
    </button>
    <div class="mid"><Controls /></div>
    <div class="side">
      <button class={["icon", song.favorite && "on"]} onclick={() => toggleFavorite(song)}
        aria-label={song.favorite ? "Remove from favorites" : "Add to favorites"}>
        <Icon name={song.favorite ? "heartOn" : "heart"} /></button>
      <button class="icon" aria-label="Queue" title="Queue" onclick={() => openOverlay({ queue: true })}><Icon name="queue" /></button>
      {#if !isPhone}
        <button class="icon pop" aria-label="Mini player on top" title="Mini player on top" onclick={() => attempt(api.toggleMini())}><Icon name="popout" /></button>
        <div class="volume">
          <button class="icon" aria-label={app.player.volume ? "Mute" : "Unmute"} onclick={mute}><Icon name={app.player.volume ? "volume" : "mute"} /></button>
          <Slider value={app.player.volume} max={1} label="Volume" text="{Math.round(app.player.volume * 100)}%" onchange={(to) => act({ do: "volume", to })} />
        </div>
      {/if}
    </div>
  </footer>
{/if}

<style>
  .bar {
    display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); align-items: center; column-gap: 16px;
    padding: 0 16px 10px; background: var(--raised); border-top: 1px solid var(--line);
  }
  .seek { grid-column: 1 / -1; display: flex; align-items: center; gap: 10px; height: 28px; }
  .time { font-size: 12px; min-width: 38px; }
  .time:last-child { text-align: right; }
  .song { display: flex; align-items: center; gap: 12px; text-align: left; min-width: 0; }
  .art { width: 48px; flex: none; }
  .text { display: grid; min-width: 0; }
  .title { font-weight: 650; }
  .side { display: flex; justify-content: flex-end; align-items: center; }
  .volume { display: flex; align-items: center; width: 140px; }

  /* Narrow: progress, then the song, then every control on its own row. */
  @media (max-width: 760px) {
    .bar { grid-template-columns: 1fr auto; padding: 0 12px 8px; row-gap: 6px; column-gap: 0; }
    .song { grid-column: 1 / -1; }
    .art { width: 40px; }
    .volume, .pop { display: none; }
    .mid :global(.controls) { justify-content: flex-start; }
  }
</style>
