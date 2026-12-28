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
  import { brand } from '../lib/brands';
  import { theme } from '../lib/theme.svelte';

  let { name, icon, size = 30 }: { name: string; icon: string | null; size?: number } = $props();
  let url = $state<string | null>(null);
  // The desktop's own icon wins; this is for what it has none for.
  const mark = $derived(brand(name));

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
  {:else if mark}
    <span class="tile" style:background={mark.color}><span class="mark" style:mask-image="url('{mark.url}')"></span></span>
  {:else}
    <span class="letter" style:font-size="{size * 0.46}px">{([...name][0] ?? '?').toUpperCase()}</span>
  {/if}
</span>

<style>
  .icon { flex: none; display: block; }
  img { display: block; object-fit: contain; }
  .tile { display: grid; place-items: center; width: 100%; height: 100%; border-radius: 26%; }
  .mark { width: 62%; height: 62%; background: #fff; mask-repeat: no-repeat; mask-position: center; mask-size: contain; }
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
