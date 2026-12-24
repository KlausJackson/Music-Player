<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props { label: string; values: string[]; options: string[] }
  let { label, values = $bindable(), options }: Props = $props();
  const id = $props.id();
  let text = $state("");

  function add() {
    const typed = text.trim();
    if (!typed) return;
    const v = options.find((o) => o.toLowerCase() === typed.toLowerCase()) ?? typed;
    if (!values.includes(v)) values = [...values, v];
    text = "";
  }
</script>

<div class="chips">
  <label for={id}>{label}</label>
  <div class="row wrap">
    {#each values as v (v)}
      <button type="button" class="chip" aria-label="Remove {v}" onclick={() => (values = values.filter((x) => x !== v))}>
        {v}<Icon name="close" size={12} />
      </button>
    {/each}
    <!-- Leaving the field also adds, so typed text is never lost on Save. -->
    <input {id} type="text" bind:value={text} list="{id}-options" placeholder="Add…" onchange={add}
      onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); add(); } }} />
    <datalist id="{id}-options">
      {#each options.filter((o) => !values.includes(o)) as o (o)}<option value={o}></option>{/each}
    </datalist>
  </div>
</div>

<style>
  .chips { display: grid; gap: 4px; }
  label { font-weight: 600; }
  input { width: 140px !important; min-height: 32px !important; }
</style>
