<script lang="ts">
  import type { Filter } from '../lib/types';
  import { api } from '../lib/api';
  import { addDays, longDay, monthGrid, monthName } from '../lib/dates';
  import { bytes } from '../lib/format';
  import { theme } from '../lib/theme.svelte';
  import Icon from './Icon.svelte';

  let { day, today, onpick, onclose, filter }: {
    day: string;
    today: string;
    onpick: (day: string) => void;
    onclose: () => void;
    filter: Filter;
  } = $props();

  // svelte-ignore state_referenced_locally
  let month = $state(`${day.slice(0, 8)}01`);
  let totals = $state<Record<string, number>>({});
  let hovered = $state<string | null>(null);
  let root: HTMLElement;

  const cells = $derived(monthGrid(month));
  const largest = $derived(Math.max(1, ...Object.values(totals)));

  $effect(() => {
    const days = monthGrid(month).filter((d) => d !== null);
    const last = days[days.length - 1];
    let current = true;
    api.getReport(days[0], last < today ? last : today, filter).then(
      (r) => { if (current) totals = Object.fromEntries(r.days.map((d) => [d.day, d.rx + d.tx])); },
      () => { if (current) totals = {}; },
    );
    return () => { current = false; };
  });

  // Square root, so that one heavy day does not wash out the others.
  const tint = (d: string) => (totals[d] ? 8 + (theme.heat - 8) * Math.sqrt(totals[d] / largest) : 0);

  function outside(e: PointerEvent) {
    if (!root.parentElement!.contains(e.target as Node)) onclose();
  }
</script>

<svelte:window onpointerdown={outside} onkeydown={(e) => e.key === 'Escape' && onclose()} />

<div class="calendar" bind:this={root} role="dialog" aria-label="Pick a day">
  <header>
    <button class="btn square" aria-label="Previous month" onclick={() => (month = `${addDays(month, -1).slice(0, 8)}01`)}><Icon name="left" /></button>
    <strong>{monthName(month)}</strong>
    <button class="btn square" aria-label="Next month" disabled={month.slice(0, 7) >= today.slice(0, 7)} onclick={() => (month = `${addDays(month, 31).slice(0, 8)}01`)}><Icon name="right" /></button>
  </header>
  <div class="grid num">
    {#each ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'] as name}<span class="quiet">{name}</span>{/each}
    {#each cells as d}
      {#if d}
        <button
          disabled={d > today}
          class={{ selected: d === day }}
          aria-label="{longDay(d)}, {bytes(totals[d] ?? 0)}"
          style:background="color-mix(in srgb, var(--down) {tint(d)}%, transparent)"
          onpointerenter={() => (hovered = d)}
          onpointerleave={() => (hovered = null)}
          onfocus={() => (hovered = d)}
          onclick={() => onpick(d)}>{Number(d.slice(8))}</button>
      {:else}<span></span>{/if}
    {/each}
  </div>
  <footer class="quiet">
    {hovered && hovered <= today ? `${longDay(hovered)}: ${bytes(totals[hovered] ?? 0)}` : 'A stronger colour means more data used'}
  </footer>
</div>

<style>
  .calendar { position: absolute; z-index: 10; top: calc(100% + 8px); right: 0; width: 296px; padding: 12px; border-radius: 16px; background: var(--raised); box-shadow: var(--lift); }
  header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; }
  strong { font: 700 15px var(--display); }
  .grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 3px; text-align: center; }
  .grid span { font-size: 12px; line-height: 26px; }
  .grid button { height: 34px; border-radius: 8px; font-weight: 500; }
  .grid button:hover:enabled { box-shadow: inset 0 0 0 1.5px var(--line-strong); }
  .grid button.selected { box-shadow: inset 0 0 0 2px var(--ink); }
  button:disabled { opacity: 0.35; }
  footer { padding: 10px 4px 2px; font-size: 12.5px; }
</style>
