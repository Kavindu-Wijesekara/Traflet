<script lang="ts">
  const PATHS = {
    down: 'M8 2.5v10.5M3.5 8.5 8 13l4.5-4.5',
    up: 'M8 13.5V3M3.5 7.5 8 3l4.5 4.5',
    left: 'M10 3 5 8l5 5',
    right: 'm6 3 5 5-5 5',
    calendar: 'M2.5 6.5h11M5 1.5v3M11 1.5v3M3.5 3h9a1 1 0 0 1 1 1v8.5a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z',
    save: 'M8 2v7.5M5 7l3 3 3-3M2.5 11v2.5h11V11',
    gear: 'M2 4.5h6.5M12.5 4.5H14M2 11.5h1.5M7.5 11.5H14M10.5 2.5v4M5.5 9.5v4',
    search: 'M7 12A5 5 0 1 0 7 2a5 5 0 0 0 0 10ZM10.7 10.7 14 14',
    close: 'm4 4 8 8M12 4l-8 8',
    minimize: 'M3.5 8h9',
    maximize: 'M3.5 3.5h9v9h-9z',
    restore: 'M3.5 6h6.5v6.5H3.5zM6 6V3.5h6.5V10H10',
    table: 'M2.5 3h11v10h-11zM2.5 6.5h11M2.5 9.7h11M7 3v10',
    alert: 'M8 2 14.5 13.5h-13ZM8 6.5v3.2M8 11.6v.1',
    pause: 'M5.5 3.5v9M10.5 3.5v9',
    play: 'M5 3.5v9l7.5-4.5Z',
  };
  let { name, size = 16, color = 'currentColor' }: { name: keyof typeof PATHS; size?: number; color?: string } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 16 16" fill="none" stroke={color} stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={PATHS[name]} />
</svg>

<style>
  svg { flex: none; }
</style>
