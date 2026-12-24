<script lang="ts">
  import type { Repeat } from "../lib/api";
  import { act, app, current } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  let { big = false }: { big?: boolean } = $props();
  const none = $derived(!current());
  const next: Record<Repeat, Repeat> = { off: "all", all: "one", one: "off" };
  const names: Record<Repeat, string> = { off: "Repeat off", all: "Repeat queue", one: "Repeat song" };
</script>

<div class={["controls", big && "big"]}>
  <button class={["icon", app.player.shuffle && "on"]} aria-pressed={app.player.shuffle} aria-label="Shuffle" title="Shuffle"
    onclick={() => act({ do: "shuffle", on: !app.player.shuffle })}><Icon name="shuffle" /></button>
  <button class="icon solid" aria-label="Previous" disabled={none} onclick={() => act({ do: "previous" })}>
    <Icon name="previous" size={big ? 28 : 20} /></button>
  <button class="play" aria-label={app.player.playing ? "Pause" : "Play"} disabled={none} onclick={() => act({ do: "toggle" })}>
    <Icon name={app.player.playing ? "pause" : "play"} size={big ? 32 : 20} /></button>
  <button class="icon solid" aria-label="Next" disabled={none} onclick={() => act({ do: "next" })}>
    <Icon name="next" size={big ? 28 : 20} /></button>
  <button class={["icon repeat", (app.player.repeat !== "off") && "on"]} aria-label={names[app.player.repeat]} title={names[app.player.repeat]}
    onclick={() => act({ do: "repeat", to: next[app.player.repeat] })}>
    <Icon name="repeat" />{#if app.player.repeat === "one"}<b>1</b>{/if}</button>
</div>

<style>
  .controls { display: flex; align-items: center; justify-content: center; gap: 4px; }
  .solid { color: var(--text); }
  .play { width: 40px; height: 40px; display: grid; place-items: center; border-radius: 4px; background: var(--text); color: var(--bg); }
  .big { justify-content: space-between; }
  .big .play { width: 68px; height: 68px; }
  .big :global(.icon) { width: 48px; height: 48px; }
  .repeat { position: relative; }
  b { position: absolute; right: 5px; top: 3px; font-size: 10px; line-height: 1; }
</style>
