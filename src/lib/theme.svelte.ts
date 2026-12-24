import { app } from "./store.svelte";

/** Applies the chosen theme and follows the system when asked to. Call once per window. */
export function theme() {
  const system = matchMedia("(prefers-color-scheme: dark)");
  let dark = $state(system.matches);
  system.addEventListener("change", (e) => (dark = e.matches));
  $effect(() => {
    const t = app.settings?.theme ?? "system";
    document.documentElement.dataset.theme = t === "system" ? (dark ? "dark" : "light") : t;
  });
}
