<script lang="ts">
  import type { Settings } from "../lib/api";
  import Icon from "../components/Icon.svelte";
  import { EQ_BANDS, EQ_PRESETS } from "../lib/constants";
  import { addFolder } from "../lib/files";
  import { app, rescan, saveSettings } from "../lib/store.svelte";
  import { isPhone } from "../lib/util";

  const s = $derived(app.settings);
  const themes: [Settings["theme"], string][] = [["system", "System"], ["light", "Light"], ["dark", "Dark"]];

  async function removeFolder(dir: string) {
    await saveSettings({ folders: s!.folders.filter((f) => f !== dir) });
    await rescan();
  }
  function setBand(i: number, v: number) {
    const bands = [...s!.eq.bands];
    bands[i] = v;
    saveSettings({ eq: { enabled: true, bands }, eqPreset: "Custom" });
  }
</script>

<h1>Settings</h1>
{#if s}
  <section>
    <h2>Music folders</h2>
    {#each s.folders as dir (dir)}
      <div class="line">
        <Icon name="folder" /><span class="grow path">{dir}</span>
        {#if !isPhone}<button class="icon" aria-label="Remove {dir}" onclick={() => removeFolder(dir)}><Icon name="close" size={16} /></button>{/if}
      </div>
    {:else}
      <p class="dim">No folders yet.</p>
    {/each}
    <div class="row wrap gap">
      {#if !isPhone}<button class="btn" onclick={addFolder}><Icon name="plus" size={16} />Add folder</button>{/if}
      <button class="btn" disabled={app.scanning !== null} onclick={() => rescan()}>
        <Icon name="refresh" size={16} />{app.scanning === null ? "Scan now" : `Scanning… ${app.scanning || ""}`}</button>
    </div>
  </section>

  <section>
    <h2>Equalizer</h2>
    <label class="line">
      <span class="grow">Use equalizer</span>
      <input type="checkbox" checked={s.eq.enabled} onchange={(e) => saveSettings({ eq: { ...s.eq, enabled: e.currentTarget.checked } })} />
    </label>
    <div class="row wrap gap">
      {#each Object.entries(EQ_PRESETS) as [name, bands] (name)}
        <button class={["chip", (s.eqPreset === name) && "on"]} aria-pressed={s.eqPreset === name}
          onclick={() => saveSettings({ eqPreset: name, eq: { enabled: true, bands } })}>{name}</button>
      {/each}
    </div>
    <div class={["eq", (!s.eq.enabled) && "off"]}>
      {#each EQ_BANDS as band, i (band)}
        <div class="band">
          <span class="num">{s.eq.bands[i] > 0 ? "+" : ""}{s.eq.bands[i]}</span>
          <input type="range" min="-12" max="12" step="1" value={s.eq.bands[i]} aria-label="{band} hertz, decibels"
            oninput={(e) => setBand(i, +e.currentTarget.value)} ondblclick={() => setBand(i, 0)} />
          <span class="dim num">{band}</span>
        </div>
      {/each}
    </div>
  </section>

  <section>
    <h2>Playback</h2>
    <label class="line">
      <span class="grow">Even out loudness<small class="dim">Uses ReplayGain values stored in your files. Files without them play unchanged.</small></span>
      <input type="checkbox" checked={s.replayGain} onchange={(e) => saveSettings({ replayGain: e.currentTarget.checked })} />
    </label>
    {#if !isPhone}
      <label class="line">
        <span class="grow">Keep playing when the window is closed<small class="dim">The app stays in the system tray while music plays.</small></span>
        <input type="checkbox" checked={s.keepPlaying} onchange={(e) => saveSettings({ keepPlaying: e.currentTarget.checked })} />
      </label>
    {/if}
  </section>

  <section>
    <h2>Appearance</h2>
    <div class="row">
      {#each themes as [id, label] (id)}
        <button class={["chip", (s.theme === id) && "on"]} aria-pressed={s.theme === id} onclick={() => saveSettings({ theme: id })}>{label}</button>
      {/each}
    </div>
  </section>
{/if}

<style>
  section { max-width: 680px; margin-top: 36px; }
  h2 { margin-bottom: 10px; }
  .line { display: flex; align-items: center; gap: 14px; min-height: 52px; border-bottom: 1px solid var(--line); }
  .path { overflow-wrap: anywhere; }
  .gap { margin-top: 14px; }
  small { display: block; font-size: 12.5px; }
  input[type="checkbox"] { width: 20px; height: 20px; accent-color: var(--accent); flex: none; }
  .eq { display: flex; justify-content: space-between; margin-top: 20px; padding: 14px 8px; background: var(--raised); border-radius: 4px; }
  .off { opacity: 0.5; }
  .band { flex: 1; display: grid; justify-items: center; gap: 8px; font-size: 12px; min-width: 0; }
  .band input { writing-mode: vertical-lr; direction: rtl; width: 24px; height: 150px; }
  .band input::-webkit-slider-runnable-track { width: 4px; height: 100%; margin: 0 auto; background: var(--line); }
  .band input::-webkit-slider-thumb { width: 20px; height: 10px; margin: 0 0 0 -8px; background: var(--accent); }
</style>
