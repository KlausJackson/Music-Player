<script lang="ts">
  let { name, size = 20 }: { name: string; size?: number } = $props();

  // Filled shapes start with "!", everything else is a 2px stroke.
  const paths: Record<string, string> = {
    play: "!M7 4.5v15l13-7.5z",
    pause: "!M6 4.5h4.2v15H6zM13.8 4.5H18v15h-4.2z",
    next: "!M5 5v14l10-7zM16.5 5H19v14h-2.5z",
    previous: "!M19 5v14L9 12zM5 5h2.5v14H5z",
    shuffle: "M3 7h3.5l9 10H21M3 17h3.5l2.6-2.9M12.9 9.9 15.500 7H21M18 4l3 3-3 3M18 14l3 3-3 3",
    repeat: "M4 11V7h15M16 4l3 3-3 3M20 13v4H5M8 20l-3-3 3-3",
    heart: "M12 20 4.500 12.500a4.600 4.600 0 0 1 6.500-6.500l1 1 1-1a4.600 4.600 0 0 1 6.500 6.500z",
    heartOn: "!M12 21 3.800 12.900a5.600 5.600 0 0 1 8.200-7.600 5.600 5.600 0 0 1 8.200 7.600z",
    more: "!M10.200 3.500h3.600v3.600h-3.600zM10.200 10.200h3.600v3.600h-3.600zM10.200 16.900h3.600v3.600h-3.600z",
    home: "M4 11 12 4l8 7v9h-5.500v-6h-5v6H4z",
    library: "M5 4v16M10 4v16M14.500 4.500l5 15",
    search: "M10.500 17a6.500 6.500 0 1 0 0-13 6.500 6.500 0 0 0 0 13zM15.500 15.500 21 21",
    playlist: "M4 6h16M4 12h9M4 18h9M17 11v8M17 11h4",
    settings: "M4 7h9M18 7h2M4 17h2M11 17h9M13 4v6h5V4zM6 14v6h5v-6z",
    queue: "M4 6h16M4 12h16M4 18h9M16.500 15.500v5l4-2.500z",
    plus: "M12 5v14M5 12h14",
    close: "M6 6l12 12M18 6 6 18",
    back: "M14.500 5l-7 7 7 7",
    down: "M5 9l7 7 7-7",
    artist: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.500 20.500c0-4 3-6 7.500-6s7.500 2 7.500 6",
    genre: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    tag: "M4 4h8l8.500 8.500-8 8L4 12zM8.500 8.500h.01",
    edit: "M4 20v-4.500L15.500 4 20 8.500 8.500 20zM13 6.500l4.500 4.500",
    trash: "M4 7h16M9 7V4h6v3M6.500 7l1 13h9l1-13",
    pin: "M8 4h8l-1 7 3 3H6l3-3zM12 14v7",
    volume: "M4 9.500v5h3.500L12 19V5L7.500 9.500zM16 9a4.500 4.500 0 0 1 0 6M18.500 6a8.500 8.500 0 0 1 0 12",
    mute: "M4 9.500v5h3.500L12 19V5L7.500 9.500zM16 9.500l5 5M21 9.500l-5 5",
    popout: "M4 5h16v14H4zM12 12h8v7h-8z",
    folder: "M3.500 6h6l2 2.500h9V19h-17z",
    refresh: "M20 12a8 8 0 1 1-2.500-5.800M20 3v4.500h-4.500",
    grip: "M5 9h14M5 15h14",
    check: "M5 12.500 10 17.500 19.500 7",
    export: "M12 15V4M8 8l4-4 4 4M5 14v6h14v-6",
    import: "M12 4v11M8 11l4 4 4-4M5 14v6h14v-6",
    sort: "M7 5v14M3.500 15.500 7 19l3.500-3.500M17 19V5M13.500 8.500 17 5l3.500 3.500",
  };
  const p = $derived(paths[name] ?? "");
  const fill = $derived(p.startsWith("!"));
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true"
  fill={fill ? "currentColor" : "none"} stroke={fill ? "none" : "currentColor"}
  stroke-width="2" stroke-linejoin="miter">
  <path d={fill ? p.slice(1) : p} />
</svg>

<style>
  svg { display: block; flex: none; }
</style>
