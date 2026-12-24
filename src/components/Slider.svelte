<script lang="ts">
  interface Props {
    value: number; max: number; min?: number; step?: number; label: string; text?: string;
    /** Only report the value when the handle is let go. */
    lazy?: boolean;
    onchange: (v: number) => void;
  }
  let { value, max, min = 0, step = 0.01, label, text, lazy = false, onchange }: Props = $props();
  let held = $state<number | null>(null);
  const shown = $derived(held ?? Math.min(value, max));
</script>

<input type="range" {min} {max} {step} value={shown} aria-label={label} aria-valuetext={text}
  style:--v={max > min ? (shown - min) / (max - min) : 0}
  oninput={(e) => { held = +e.currentTarget.value; if (!lazy) onchange(held); }}
  onchange={(e) => { const v = +e.currentTarget.value; if (lazy) onchange(v); setTimeout(() => (held = null), 150); }} />
