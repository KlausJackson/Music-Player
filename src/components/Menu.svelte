<script lang="ts">
  import { app } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  let box = $state<HTMLElement>();
  let at = $state({ x: 0, y: 0 });
  // Keep the whole menu inside the window.
  $effect(() => {
    if (!app.menu || !box) return;
    const { offsetWidth: w, offsetHeight: h } = box;
    at = {
      x: Math.max(8, Math.min(app.menu.x - (app.menu.x > innerWidth / 2 ? w : 0), innerWidth - w - 8)),
      y: Math.max(8, Math.min(app.menu.y, innerHeight - h - 8)),
    };
    box.querySelector("button")?.focus({ preventScroll: true });
  });
  const close = () => (app.menu = null);

  function key(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Escape" || e.key === "Tab") close();
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const all = [...box!.querySelectorAll("button")];
    all[(all.indexOf(document.activeElement as HTMLButtonElement) + step + all.length) % all.length].focus();
  }
</script>

{#if app.menu}
  <button class="shade" aria-label="Close menu" tabindex="-1" onclick={close} oncontextmenu={(e) => { e.preventDefault(); close(); }}></button>
  <div class="menu" role="menu" tabindex="-1" bind:this={box} style:left="{at.x}px" style:top="{at.y}px" onkeydown={key}>
    {#each app.menu.items as item (item.label)}
      <button role="menuitem" class={[item.danger && "danger"]} onclick={() => { close(); item.run(); }}>
        {#if item.icon}<Icon name={item.icon} size={16} />{/if}{item.label}
      </button>
    {/each}
  </div>
{/if}

<style>
  .shade { position: fixed; inset: 0; z-index: 40; cursor: default; }
  .menu { position: fixed; z-index: 41; min-width: 200px; padding: 4px; background: var(--raised); border: 1px solid var(--line); border-radius: 6px; box-shadow: 0 8px 24px #0004; }
  .menu button { width: 100%; min-height: 38px; padding: 0 12px; display: flex; align-items: center; gap: 12px; border-radius: 3px; text-align: left; }
  .menu button:hover, .menu button:focus-visible { background: var(--hover); outline: none; }
  .danger { color: var(--danger); }
</style>
