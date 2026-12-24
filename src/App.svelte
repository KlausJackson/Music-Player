<script lang="ts">
  import Dialogs from "./components/Dialogs.svelte";
  import Icon from "./components/Icon.svelte";
  import Menu from "./components/Menu.svelte";
  import NowPlaying from "./components/NowPlaying.svelte";
  import PlayerBar from "./components/PlayerBar.svelte";
  import Queue from "./components/Queue.svelte";
  import { act, app, closeOverlay, go } from "./lib/store.svelte";
  import { theme } from "./lib/theme.svelte";
  import Group from "./views/Group.svelte";
  import Home from "./views/Home.svelte";
  import Library from "./views/Library.svelte";
  import Playlist from "./views/Playlist.svelte";
  import Playlists from "./views/Playlists.svelte";
  import Search from "./views/Search.svelte";
  import Settings from "./views/Settings.svelte";

  theme();
  const tabs = [
    { id: "", label: "Home", icon: "home" },
    { id: "library", label: "Library", icon: "library" },
    { id: "search", label: "Search", icon: "search" },
    { id: "playlists", label: "Playlists", icon: "playlist" },
    { id: "settings", label: "Settings", icon: "settings" },
  ];
  const page = $derived(app.route[0] ?? "");
  const arg = $derived(app.route[1] ?? "");
  const tab = $derived(
    page === "playlist" ? "playlists" : ["artist", "genre", "tag"].includes(page) ? "library" : page,
  );

  function key(e: KeyboardEvent) {
    const el = e.target as HTMLElement;
    if (app.dialog || app.menu) return;
    if (e.key === "Escape" && (app.overlay.now || app.overlay.queue)) return closeOverlay();
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
      e.preventDefault();
      return go("search");
    }
    if (el.closest("input, select, textarea") || e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === " " && !el.closest("button")) act({ do: "toggle" });
    else if (e.key === "ArrowRight") act({ do: "seek", to: app.position + 5 });
    else if (e.key === "ArrowLeft") act({ do: "seek", to: app.position - 5 });
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={key} />

<div class="shell">
  <nav aria-label="Main">
    <img src="/logo.png" alt="" class="logo" />
    {#each tabs as t (t.id)}
      <a href="#/{t.id}" class={[(tab === t.id) && "on"]} aria-current={tab === t.id ? "page" : undefined}>
        <Icon name={t.icon} size={22} /><span>{t.label}</span>
      </a>
    {/each}
  </nav>
  <main class="scroll">
    {#key app.route.join("/")}
      <div class="page">
        {#if !app.ready}<span></span>
        {:else if page === "library"}<Library tab={arg || "songs"} />
        {:else if page === "search"}<Search />
        {:else if page === "playlists"}<Playlists />
        {:else if page === "playlist"}<Playlist id={arg} />
        {:else if page === "artist" || page === "genre" || page === "tag"}<Group group={page} name={arg} />
        {:else if page === "settings"}<Settings />
        {:else}<Home />{/if}
      </div>
    {/key}
  </main>
  <div class="player"><PlayerBar /></div>
</div>

{#if app.overlay.now}<NowPlaying />{/if}
{#if app.overlay.queue}<Queue />{/if}
<Dialogs />
<Menu />
{#if app.toast}
  {#key app.toast.key}<div class="toast" role="status">{app.toast.text}</div>{/key}
{/if}

<style>
  .shell {
    height: 100dvh; display: grid; grid-template: "nav main" minmax(0, 1fr) "player player" auto / 204px minmax(0, 1fr);
    padding-top: env(safe-area-inset-top);
  }
  nav { grid-area: nav; padding: 16px 12px; border-right: 1px solid var(--line); display: flex; flex-direction: column; gap: 2px; }
  main { grid-area: main; overflow-y: auto; scrollbar-width: thin; scrollbar-color: var(--line) transparent; }
  .player { grid-area: player; }
  .logo { width: 48px; margin: 0 0 20px 8px; border-radius: 4px; }
  a { display: flex; align-items: center; gap: 14px; min-height: 44px; padding: 0 12px; border-radius: 4px; color: var(--dim); text-decoration: none; font-weight: 600; }
  a.on { color: var(--text); background: var(--hover); }
  @media (hover: hover) { a:hover { color: var(--text); } }
  .toast {
    position: fixed; z-index: 60; left: 50%; bottom: 128px; translate: -50% 0; max-width: min(520px, calc(100vw - 32px));
    padding: 12px 16px; border-radius: 4px; background: var(--text); color: var(--bg); font-weight: 600; animation: rise 0.18s ease-out;
  }
  @keyframes rise { from { transform: translateY(12px); opacity: 0; } }

  @media (max-width: 760px) {
    .shell { grid-template: "main" minmax(0, 1fr) "player" auto "nav" auto / minmax(0, 1fr); }
    nav { flex-direction: row; gap: 0; padding: 4px 4px calc(4px + max(env(safe-area-inset-bottom), var(--bottom, 0px))); border: 0; border-top: 1px solid var(--line); background: var(--raised); }
    .logo { display: none; }
    a { flex: 1; flex-direction: column; justify-content: center; gap: 2px; min-height: 50px; padding: 0; font-size: 11px; }
    a.on { background: none; color: var(--accent-text); }
    .toast { bottom: 210px; }
  }
</style>
