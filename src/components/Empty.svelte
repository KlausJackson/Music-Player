<script lang="ts">
  import { addFolder } from "../lib/files";
  import { app, rescan } from "../lib/store.svelte";
  import { isPhone } from "../lib/util";
</script>

<!-- Shown wherever the library has no songs at all. -->
<div class="empty">
  {#if app.accessDenied}
    <h2>Music access is off</h2>
    <p>Allow access to music and audio so the app can find your songs. If you don't get asked again, turn it on in the system's app settings.</p>
    <button class="btn main" onclick={() => rescan()}>Allow access</button>
  {:else if app.scanning !== null}
    <h2>Looking for music…</h2>
    <p class="num">{app.scanning} files checked</p>
  {:else if isPhone}
    <h2>No music yet</h2>
    <p>Copy songs into the Music or Download folder on this device, then scan.</p>
    <button class="btn main" onclick={() => rescan()}>Scan now</button>
  {:else}
    <h2>No music yet</h2>
    <p>Choose the folder where you keep your songs. Subfolders are included, and your files are never changed.</p>
    <button class="btn main" onclick={addFolder}>Choose music folder</button>
  {/if}
</div>
