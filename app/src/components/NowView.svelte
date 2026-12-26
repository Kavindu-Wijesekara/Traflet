<script lang="ts">
  import { bytes } from '../lib/format';
  import { nearest, spanOf, usage } from '../lib/livelog';
  import type { CollectorState, Live, Tick } from '../lib/types';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import LiveGraph from './LiveGraph.svelte';
  import LivePanel from './LivePanel.svelte';

  let { live, log, collector, onapp }: {
    live: Live | null;
    log: Tick[];
    collector: CollectorState | null;
    /** Shows an app's history and details. */
    onapp: (name: string) => void;
  } = $props();

  // What the graph showed when it was paused. Recording goes on behind it.
  let frozen = $state.raw<Tick[] | null>(null);
  let picked = $state<number | null>(null);

  const shown = $derived(frozen ?? log);
  const span = $derived(spanOf(shown));
  const moment = $derived(picked === null ? null : nearest(shown, picked));
  const apps = $derived(usage(moment ? [moment] : shown));
  const largest = $derived(Math.max(1, ...apps.map((a) => a.bytes)));
  const clock = (at: number) => new Date(at).toLocaleTimeString([], { hour12: false });
  const minutes = $derived(Math.round(span / 60_000));

  function pause() {
    frozen = log;
  }
  function resume() {
    frozen = null;
    picked = null;
  }
  function pick(at: number) {
    if (!frozen) pause();
    picked = at;
  }
</script>

<div class="now">
  <LivePanel {live} {collector}>
    {#snippet graph()}
      <LiveGraph log={shown} {span} until={frozen ? (frozen.at(-1)?.at_ms ?? null) : null} picked={moment?.at_ms ?? null} onpick={pick} />
    {/snippet}
  </LivePanel>

  <div class="bar">
    <button class="btn" aria-pressed={frozen !== null} onclick={() => (frozen ? resume() : pause())}>
      <Icon name={frozen ? 'play' : 'pause'} />{frozen ? 'Resume' : 'Pause'}
    </button>
    <h2>
      {#if moment}At {clock(moment.at_ms)}{:else}Last {minutes} minutes{/if}
    </h2>
    {#if moment}
      <button class="btn" onclick={() => (picked = null)}>Show the whole span</button>
    {:else}
      <span class="quiet">Click the graph to see what caused a spike.</span>
    {/if}
  </div>

  <ul>
    {#each apps as app (app.name)}
      <li>
        <button title={`Details of ${app.name}`} onclick={() => onapp(app.name)}>
          <AppIcon name={app.name} icon={app.icon} />
          <span class="name">{app.name}</span>
          <span class="track"><i style:width="{(app.bytes / largest) * 100}%"></i></span>
          <span class="num speed quiet">{app.speed ? `${bytes(app.speed)}/s` : 'idle'}</span>
          <span class="num total">{bytes(app.bytes)}</span>
        </button>
      </li>
    {:else}
      <li class="none quiet">{moment ? 'Nothing was using the network at that moment.' : 'Nothing has used the network yet.'}</li>
    {/each}
  </ul>
</div>

<style>
  .now { display: flex; flex: 1; flex-direction: column; min-height: 0; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; padding: 10px 24px 6px 14px; }
  h2 { margin-right: auto; font: 700 17px/1.3 var(--display); }
  ul { flex: 1; min-height: 0; overflow-y: auto; margin: 0; padding: 0 12px 16px; list-style: none; }
  li button { display: grid; grid-template-columns: auto minmax(0, 1fr) minmax(60px, 2fr) 92px 82px; align-items: center; gap: 14px; width: 100%; padding: 7px 12px; border-radius: 11px; text-align: left; }
  li button:hover { background: var(--hover); }
  li button:focus-visible { outline-offset: -2px; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 500; }
  .track { height: 4px; }
  .track i { display: block; min-width: 4px; height: 100%; border-radius: 2px; background: var(--down); }
  .speed, .total { text-align: right; white-space: nowrap; }
  .total { font-weight: 600; }
  .none { padding: 12px; }
</style>
