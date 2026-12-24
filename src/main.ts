import "@fontsource-variable/archivo";
import "./app.css";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { mount } from "svelte";
import App from "./App.svelte";
import Mini from "./Mini.svelte";
import { start } from "./lib/store.svelte";

// Android only, see MainActivity.kt.
const android = (window as { AndroidInsets?: { getBottom(): number } }).AndroidInsets;
if (android) {
  const apply = () => document.documentElement.style.setProperty("--bottom", `${android.getBottom()}px`);
  addEventListener("insets", apply);
  apply();
}

const mini = getCurrentWindow().label === "mini";
start(mini);
mount(mini ? Mini : App, { target: document.getElementById("app")! });
