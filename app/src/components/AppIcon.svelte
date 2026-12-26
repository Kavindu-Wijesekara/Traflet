<script lang="ts" module>
  import { api } from '../lib/api';

  const cache = new Map<string, Promise<string | null>>();

  function load(icon: string, dark: boolean) {
    const key = `${dark}/${icon}`;
    let found = cache.get(key);
    if (!found) {
      found = api.getIcon(icon, dark).catch(() => null);
      cache.set(key, found);
    }
    return found;
  }
</script>

<script lang="ts">
  import { theme } from '../lib/theme.svelte';

  let { name, icon, size = 30 }: { name: string; icon: string | null; size?: number } = $props();
  let url = $state<string | null>(null);

  $effect(() => {
    let current = true;
    if (!icon) url = null;
    else load(icon, theme.dark).then((u) => { if (current) url = u; });
    return () => { current = false; };
  });
</script>

<span class="icon" style:width="{size}px" style:height="{size}px" aria-hidden="true">
  {#if url}
    <img src={url} alt="" width={size} height={size} draggable="false" onerror={() => (url = null)} />
  {:else}
    <span class="letter" style:font-size="{size * 0.46}px">{([...name][0] ?? '?').toUpperCase()}</span>
  {/if}
</span>

<style>
  .icon { flex: none; display: block; }
  img { display: block; object-fit: contain; }
  .letter {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    border-radius: 26%;
    background: var(--track);
    font-family: var(--display);
    font-weight: 700;
  }
</style>
