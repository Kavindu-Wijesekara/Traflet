<script lang="ts">
  import { bytes } from '../lib/format';
  import type { AppTotal } from '../lib/types';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';

  let { apps, selected, onselect, hourLabel, onhourclose }: {
    apps: AppTotal[];
    selected: string | null;
    onselect: (name: string | null) => void;
    /** Set when the list is of one hour only. */
    hourLabel: string | null;
    onhourclose: () => void;
  } = $props();
  let showHidden = $state(false);
  const hidden = $derived(apps.filter((a) => a.hidden).length);

  let search = $state('');
  let box: HTMLInputElement;
  const largest = $derived(Math.max(1, ...apps.map((a) => a.rx + a.tx)));
  const found = $derived(
    apps.filter((a) => (showHidden || !a.hidden) && a.name.toLowerCase().includes(search.trim().toLowerCase())),
  );

  function shortcut(e: KeyboardEvent) {
    if ((e.key === 'f' && e.ctrlKey) || (e.key === '/' && !(e.target instanceof HTMLInputElement))) {
      e.preventDefault();
      box.focus();
    }
  }
</script>

<svelte:window onkeydown={shortcut} />

<section aria-label="Apps">
  <header>
    <h2>Apps</h2>
    <label>
      <Icon name="search" color="var(--ink-2)" size={15} />
      <span class="hidden-text">Search apps</span>
      <input
        bind:this={box}
        bind:value={search}
        placeholder="Search"
        spellcheck="false"
        onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); search = ''; box.blur(); } }}
      />
    </label>
  </header>
  {#if hourLabel}
    <button class="hour" title="Show the whole day" onclick={onhourclose}><span>{hourLabel}</span><Icon name="close" size={13} /></button>
  {/if}
  <ul>
    {#each found as app (app.name)}
      {const total = $derived(app.rx + app.tx)}
      <li>
        <button aria-pressed={selected === app.name} onclick={() => onselect(selected === app.name ? null : app.name)}>
          <AppIcon name={app.name} icon={app.icon} />
          <span class="body">
            <span class="top"><span class="name">{app.name}{#if app.fresh}<em>New</em>{/if}</span><span class="total num">{bytes(total)}</span></span>
            <span class="bar" style:width="{(total / largest) * 100}%">
              <span style:flex-grow={app.rx} style:background="var(--down)"></span>
              <span style:flex-grow={app.tx} style:background="var(--up)"></span>
            </span>
            <span class="split num"><span>{bytes(app.rx)} down</span><span>{bytes(app.tx)} up</span></span>
          </span>
        </button>
      </li>
    {:else}
      <li class="none quiet">
        {apps.length ? `No app matches "${search.trim()}".` : 'No app used the network in this period.'}
      </li>
    {/each}
    {#if hidden}
      <li><button class="more quiet" onclick={() => (showHidden = !showHidden)}>{showHidden ? 'Leave hidden apps out' : `Show ${hidden} hidden`}</button></li>
    {/if}
  </ul>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; height: 100%; background: var(--surface); border-left: 1px solid var(--line); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 20px 10px 24px; }
  h2 { font: 700 17px/1.3 var(--display); }
  label { display: flex; align-items: center; gap: 7px; width: 170px; height: 34px; padding: 0 11px; border-radius: 9px; background: var(--hover); }
  label:focus-within { outline: 2px solid var(--down); }
  input { width: 100%; border: 0; background: none; outline: none; user-select: text; }
  input::placeholder { color: var(--ink-2); opacity: 1; }
  ul { flex: 1; overflow-y: auto; padding: 0 12px 16px; }
  button { display: flex; gap: 12px; width: 100%; padding: 9px 12px; border-radius: 11px; text-align: left; }
  button:hover { background: var(--hover); }
  button:focus-visible { outline-offset: -2px; }
  button[aria-pressed='true'] { background: var(--picked); }
  .body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .top, .split { display: flex; justify-content: space-between; gap: 12px; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 500; }
  .total { font-weight: 600; white-space: nowrap; }
  .split { justify-content: flex-start; font-size: 12.5px; color: var(--ink-2); }
  .bar { display: flex; gap: 2px; min-width: 6px; height: 4px; transition: width 260ms cubic-bezier(0.2, 0.8, 0.2, 1); }
  .bar span { min-width: 0; flex-basis: 0; border-radius: 2px; }
  .none { padding: 12px; }
  em { margin-left: 7px; padding: 1px 6px; border-radius: 6px; background: var(--picked); font-size: 11px; font-style: normal; font-weight: 700; }
  button.hour { align-items: center; align-self: flex-start; width: auto; margin: 0 24px 6px; padding: 5px 10px; background: var(--picked); font-weight: 600; }
  button.more { justify-content: center; font-size: 13px; }
</style>
