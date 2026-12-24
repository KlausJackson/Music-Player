<script lang="ts">
  import { app } from "../lib/store.svelte";
  import AskDialog from "./AskDialog.svelte";
  import PickDialog from "./PickDialog.svelte";
  import SongDialog from "./SongDialog.svelte";

  const close = () => (app.dialog = null);
  const show = (el: HTMLDialogElement) => el.showModal();
</script>

{#if app.dialog}
  {const d = $derived(app.dialog)}
  {#key d}
    <dialog {@attach show} onclose={close} onclick={(e) => e.target === e.currentTarget && close()}>
      <div class="inner">
        {#if d.kind === "song"}<SongDialog song={d.song} {close} />
        {:else if d.kind === "pick"}<PickDialog title={d.title} exclude={d.exclude} done={d.done} {close} />
        {:else}<AskDialog {d} {close} />{/if}
      </div>
    </dialog>
  {/key}
{/if}

<style>
  dialog {
    width: min(560px, calc(100vw - 24px)); max-height: min(760px, calc(100vh - 32px)); padding: 0; border: 1px solid var(--line);
    border-radius: 6px; background: var(--raised); color: var(--text); overflow: hidden;
  }
  dialog[open] { display: flex; }
  dialog::backdrop { background: #0008; }
  .inner { flex: 1; min-width: 0; display: flex; flex-direction: column; }
</style>
