<script lang="ts">
  import { SvelteMap } from 'svelte/reactivity';
  import { api } from '../lib/api';
  import { mediumDay } from '../lib/dates';
  import { busiest, folderText, placeTitle } from '../lib/details';
  import { bytes } from '../lib/format';
  import type { Details, Place } from '../lib/types';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';

  let { name, icon, details, onclose, onrenamed, onchanged }: {
    name: string;
    icon: string | null;
    details: Details | null;
    onclose: () => void;
    /** The app has a new name, or none when a renaming was undone. */
    onrenamed: (name: string | null) => void;
    onchanged: () => void;
  } = $props();

  let renaming = $state(false);
  let newName = $state('');
  let failure = $state('');
  async function run(work: () => Promise<void>, then: () => void) {
    failure = '';
    try {
      await work();
      then();
    } catch (e) {
      failure = `Could not save: ${e}`;
    }
  }
  function rename(e: SubmitEvent) {
    e.preventDefault();
    const to = newName.trim();
    renaming = false;
    if (to && to !== name) run(() => api.rename(name, to), () => onrenamed(to));
  }

  const peakBytes = $derived(Math.max(1, ...(details?.hours ?? []).map((h) => h.rx + h.tx)));
  // Looked up once each: it starts a program.
  const about = new SvelteMap<string, string | null>();
  const asked = new Set<string>();
  const key = (p: Place) => `${p.unit}\n${p.program}`;
  $effect(() => {
    for (const place of details?.places ?? []) {
      const id = key(place);
      if (asked.has(id)) continue;
      asked.add(id);
      api.describe(place.program, place.unit).then((text) => about.set(id, text), () => {});
    }
  });
</script>

<section aria-label={`Details of ${name}`}>
  <header>
    <button class="btn square" aria-label="Back to all apps" title="Back to all apps" onclick={onclose}><Icon name="left" /></button>
    <AppIcon {name} {icon} />
    <h2>{name}</h2>
  </header>

  <div class="body">
    {#if !details}
      <p class="quiet">Loading</p>
    {:else}
      {#if details.first_day && details.last_day}
        <p class="quiet">First seen {mediumDay(details.first_day)}, last seen {mediumDay(details.last_day)}.</p>
      {/if}

      <div class="actions">
        {#if renaming}
          <form onsubmit={rename}>
            <!-- svelte-ignore a11y_autofocus -->
            <input aria-label="New name" maxlength="60" autofocus bind:value={newName} onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); renaming = false; } }} />
            <button class="btn solid">Save</button>
          </form>
          <p class="quiet">Use another entry's name to combine the two.</p>
        {:else}
          <button class="btn" onclick={() => { newName = name; renaming = true; }}>Rename</button>
          {#if details.fresh}
            <button class="btn" onclick={() => run(() => api.setKnown(name, true), onchanged)}>Mark as known</button>
          {/if}
          <button class="btn" onclick={() => run(() => api.setHidden(name, !details.hidden), onchanged)}>{details.hidden ? 'Show in lists' : 'Hide from lists'}</button>
        {/if}
      </div>
      {#if details.renamed_from.length}
        <p class="quiet">Includes: {details.renamed_from.join(', ')}. <button class="link" onclick={() => run(() => api.rename(name, ''), () => onrenamed(null))}>Undo renaming</button></p>
      {/if}
      {#if failure}<p role="alert">{failure}</p>{/if}

      {#if details.networks.length}
        <h3>Networks</h3>
        <dl>
          {#each details.networks as n (n.label)}
            <div><dt>{n.label}</dt><dd class="num">{bytes(n.rx + n.tx)}</dd></div>
          {/each}
        </dl>
      {/if}

      {#if details.hours.length}
        <h3>Time of day</h3>
        <div class="hours" role="img" aria-label={busiest(details.hours)}>
          {#each details.hours as h (h.hour)}
            <span title={`${String(h.hour).padStart(2, '0')}:00, ${bytes(h.rx + h.tx)}`}>
              <i style:height="{((h.rx + h.tx) / peakBytes) * 100}%"></i>
            </span>
          {/each}
        </div>
        <p class="axis quiet"><span>00:00</span><span>12:00</span><span>23:00</span></p>
        <p class="quiet">{busiest(details.hours)}</p>
      {/if}

      <h3>Where it ran</h3>
      <ul>
        {#each details.places as place (`${key(place)}\n${place.folder}`)}
          <li>
            <p class="top"><strong>{placeTitle(place)}</strong><span class="num">{bytes(place.rx + place.tx)}</span></p>
            {#if about.get(key(place))}<p>{about.get(key(place))}</p>{/if}
            {#if folderText(place.folder)}<p class="path"><span class="quiet">Folder</span> {folderText(place.folder)}</p>{/if}
            {#if place.program}<p class="path"><span class="quiet">Program</span> {place.program}</p>{/if}
          </li>
        {:else}
          <li class="quiet">Nothing was recorded about how it ran in this period.</li>
        {/each}
      </ul>
    {/if}
  </div>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; height: 100%; background: var(--surface); border-left: 1px solid var(--line); }
  header { display: flex; align-items: center; gap: 10px; padding: 12px 20px 8px 12px; }
  h2 { min-width: 0; font: 700 17px/1.3 var(--display); overflow-wrap: anywhere; }
  .body { flex: 1; overflow-y: auto; padding: 0 20px 20px 24px; }
  .actions { display: flex; flex-wrap: wrap; gap: 6px; margin: 10px 0 6px; }
  .actions .btn:not(.solid) { background: var(--hover); }
  form { display: flex; gap: 6px; width: 100%; }
  input { flex: 1; min-width: 0; height: 34px; padding: 0 11px; border: 1px solid var(--line-strong); border-radius: 9px; background: var(--surface); user-select: text; }
  .link { padding: 0; text-decoration: underline; }
  h3 { margin: 18px 0 6px; font: 700 14px/1.3 var(--display); }
  dl { margin: 0; }
  dl div, .top { display: flex; justify-content: space-between; gap: 12px; }
  dt { min-width: 0; overflow-wrap: anywhere; }
  dd { margin: 0; font-weight: 600; white-space: nowrap; }
  .hours { display: flex; align-items: flex-end; gap: 2px; height: 56px; border-bottom: 1px solid var(--line); }
  .hours span { display: flex; flex: 1; align-items: flex-end; height: 100%; }
  .hours i { width: 100%; border-radius: 2px 2px 0 0; background: var(--down); }
  .axis { display: flex; justify-content: space-between; margin: 2px 0 4px; font-size: 11px; }
  li { padding: 10px 0; border-top: 1px solid var(--line); }
  .top span { font-weight: 600; white-space: nowrap; }
  .path { font-size: 12.5px; overflow-wrap: anywhere; user-select: text; }
</style>
