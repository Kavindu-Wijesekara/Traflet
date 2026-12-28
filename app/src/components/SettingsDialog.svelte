<script lang="ts">
  import { version } from '../../package.json';
  import { api } from '../lib/api';
  import { gigas, limitBytes } from '../lib/format';
  import { keepPrefs, prefs } from '../lib/prefs.svelte';
  import { setPrefs, theme } from '../lib/theme.svelte';
  import { MODES, PALETTES, THEMES } from '../lib/themes';
  import type { Settings } from '../lib/types';

  let { onclose, onsaved }: { onclose: () => void; onsaved: () => void } = $props();

  let dialog: HTMLDialogElement;
  let limit = $state<number | null>(null);
  let resetDay = $state<number | null>(1);
  let ready = $state(false);
  const SECTIONS = [['limits', 'Limits'], ['networks', 'Networks'], ['appearance', 'Appearance']] as const;
  let section = $state<(typeof SECTIONS)[number][0]>('limits');
  let networks = $state<string[]>([]);
  let labels = $state<Record<string, string>>({});
  // Typed limits by network label.
  let amounts = $state<Record<string, number | null>>({});
  const labelOf = (name: string) => labels[name]?.trim() || name;
  // The networks a limit can be set on, one for each label.
  const places = $derived([...new Set([...networks.map(labelOf), ...Object.keys(amounts)])]);
  // Saved back as read: this dialog does not edit them.
  let loaded: Settings;
  let error = $state('');
  // The bytes behind the number in the limit field.
  let exact: number | null = null;

  // Changes show at once. Closing without saving puts these back.
  const before = { ...prefs };
  function close() {
    setPrefs(before);
    onclose();
  }

  // The bytes of each typed limit, keeping the saved figure when untouched.
  const limits = () =>
    Object.fromEntries(
      Object.entries(amounts)
        .map(([label, typed]) => [label, limitBytes(typed, loaded?.limits[label] ?? null)] as const)
        .filter((entry): entry is [string, number] => entry[1] !== null),
    );

  function units(binary: boolean) {
    exact = limitBytes(limit, exact);
    const each = loaded ? limits() : {};
    setPrefs({ binary });
    limit = exact === null ? null : gigas(exact);
    amounts = Object.fromEntries(Object.entries(each).map(([label, n]) => [label, gigas(n)]));
  }

  // A network given a new label takes its limit with it.
  function relabel(name: string, to: string) {
    const from = labelOf(name);
    labels[name] = to;
    const next = labelOf(name);
    if (next !== from && amounts[from] != null && !networks.some((n) => labelOf(n) === from)) {
      amounts[next] ??= amounts[from];
      delete amounts[from];
    }
  }

  $effect(() => {
    // Not modal: the window's own buttons above have to keep working.
    dialog.show();
    api.getSettings().then(
      (s: Settings) => {
        exact = s.limit_bytes;
        limit = exact ? gigas(exact) : null;
        resetDay = s.reset_day;
        labels = { ...s.network_labels };
        loaded = s;
        amounts = Object.fromEntries(Object.entries(s.limits).map(([label, n]) => [label, gigas(n)]));
        ready = true;
      },
      (e) => (error = `Could not read your settings: ${e}`),
    );
  });

  // Without this list the labels already saved are still kept.
  $effect(() => {
    api.getKnownNetworks().then((n) => (networks = n), () => (networks = []));
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    keepPrefs();
    Object.assign(before, prefs);
    try {
      // Unread settings are left alone.
      if (ready) {
        await api.saveSettings({
          ...loaded,
          limit_bytes: limitBytes(limit, exact),
          limits: limits(),
          reset_day: Math.min(31, Math.max(1, Math.round(resetDay ?? 1))),
          network_labels: $state.snapshot(labels),
        });
      }
      onsaved();
    } catch (e) {
      error = `Could not save: ${e}`;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && dialog.close()} />

<div class="backdrop"></div>
<dialog bind:this={dialog} onclose={close} aria-labelledby="settings-title">
  <form onsubmit={save} novalidate>
    <h2 id="settings-title">Settings</h2>
    <div class="sections" role="tablist" aria-label="Settings sections">
      {#each SECTIONS as [id, label] (id)}
        <button type="button" class="btn" role="tab" aria-selected={section === id} onclick={() => (section = id)}>{label}</button>
      {/each}
    </div>

    <!-- All stay in the form, so nothing typed is lost on switching. -->
    <div role="tabpanel" aria-label="Limits" hidden={section !== 'limits'}>
    <p class="quiet">Set one for each limited network and leave unlimited ones blank. Local network traffic is not counted, and nothing is ever blocked.</p>
    {#each places as place (place)}
      <label>
        <span class="network">{place}</span>
        <span class="field"><input type="number" min="0" step="any" placeholder="No limit" bind:value={() => amounts[place] ?? null, (v) => (amounts[place] = v)} disabled={!ready} /> {prefs.binary ? 'GiB' : 'GB'}</span>
      </label>
    {/each}
    <label>
      <span>All networks together</span>
      <span class="field"><input type="number" min="0" step="any" placeholder="No limit" bind:value={limit} disabled={!ready} /> {prefs.binary ? 'GiB' : 'GB'}</span>
    </label>
    <label>
      <span>Start again on day <small class="quiet">1 to 31, or the month's last</small></span>
      <span class="field"><input type="number" min="1" max="31" step="1" bind:value={resetDay} disabled={!ready} /></span>
    </label>
    </div>
    <div role="tabpanel" aria-label="Networks" hidden={section !== 'networks'}>
      {#if networks.length}
      <p class="quiet">Give networks a label such as Office or Home. Networks with the same label are counted together.</p>
      {#each networks as name (name)}
        <label>
          <span class="network">{name}</span>
          <span class="field"><input type="text" placeholder="No label" maxlength="30" bind:value={() => labels[name] ?? '', (v) => relabel(name, v)} disabled={!ready} /></span>
        </label>
      {/each}
      {:else}
      <p class="quiet">Networks appear here once they have been used. You can then give them names such as Office or Home.</p>
      {/if}
    </div>
    <div role="tabpanel" aria-label="Appearance" hidden={section !== 'appearance'}>
    <fieldset>
      <legend>Mode</legend>
      <div class="modes">
        {#each MODES as m (m.id)}
          <label class="choice"><input type="radio" name="mode" checked={prefs.mode === m.id} onchange={() => setPrefs({ mode: m.id })} /> {m.label}</label>
        {/each}
      </div>
    </fieldset>
    <fieldset>
      <legend>Theme</legend>
      <div class="themes">
        {#each THEMES as t (t.id)}
          {const v = $derived(PALETTES[t.id][theme.dark ? 'dark' : 'light'].vars)}
          <label class="swatch">
            <input class="hidden-text" type="radio" name="theme" checked={prefs.theme === t.id} onchange={() => setPrefs({ theme: t.id })} />
            <span class="sample" style:background={v.ground} aria-hidden="true">
              <i style:background={v.down}></i><i style:background={v.up}></i>
            </span>
            <span>{t.label}</span>
          </label>
        {/each}
      </div>
    </fieldset>
    <fieldset>
      <legend>Units</legend>
      <label class="choice"><input type="radio" name="units" checked={!prefs.binary} onchange={() => units(false)} /> Decimal <small class="quiet">KB, MB; 1000</small></label>
      <label class="choice"><input type="radio" name="units" checked={prefs.binary} onchange={() => units(true)} /> Binary <small class="quiet">KiB, MiB; 1024</small></label>
    </fieldset>
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    <footer>
      <span class="version">Traflet {version}</span>
      <button type="button" class="btn" onclick={() => dialog.close()}>Cancel</button>
      <button class="btn solid" disabled={!ready && !error}>Save</button>
    </footer>
  </form>
</dialog>

<style>
  dialog { width: 440px; max-width: calc(100vw - 32px); padding: 24px; border: 0; border-radius: 20px; background: var(--raised); color: var(--ink); box-shadow: var(--lift); }
  /* Centred below the title bar. */
  dialog { position: fixed; inset: 40px 0 0; z-index: 31; height: fit-content; max-height: calc(100% - 64px); overflow: auto; }
  .backdrop { position: fixed; inset: 40px 0 0; z-index: 30; background: rgb(8 15 30 / 0.3); }
  h2 { font: 700 21px/1.3 var(--display); margin-bottom: 4px; }
  .sections { display: flex; gap: 4px; margin: 10px 0 4px; }
  .sections .btn[aria-selected='true'] { background: var(--picked); font-weight: 600; }
  /* Tall enough that switching sections does not make the window jump. */
  [role='tabpanel'] { min-height: 380px; padding-top: 6px; }
  label { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-top: 12px; font-weight: 500; }
  fieldset { min-width: 0; margin: 12px 0 0; padding: 0; border: 0; }
  legend { padding: 0; font-weight: 500; }
  .themes { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin-top: 6px; }
  .swatch { flex-direction: column; gap: 4px; margin: 0; padding: 5px 2px; border-radius: 11px; font-size: 12px; text-align: center; white-space: nowrap; cursor: pointer; }
  .swatch:hover { background: var(--hover); }
  .swatch:has(:checked) { background: var(--picked); box-shadow: inset 0 0 0 2px var(--ink); }
  .swatch:has(:focus-visible) { outline: 2px solid var(--down); }
  .sample { display: flex; align-items: flex-end; justify-content: center; gap: 3px; width: 100%; max-width: 96px; height: 34px; padding-bottom: 6px; border: 1px solid var(--line-strong); border-radius: 8px; }
  .modes { display: flex; flex-wrap: wrap; column-gap: 18px; }
  .sample i { width: 7px; height: 18px; border-radius: 2px; }
  .sample i + i { height: 10px; }
  .choice { justify-content: flex-start; gap: 9px; margin-top: 8px; font-weight: 400; }
  .choice input { accent-color: var(--down); }
  small { font-weight: 400; margin-left: 4px; }
  .field { display: flex; align-items: center; gap: 8px; width: 140px; }
  .network { min-width: 0; overflow-wrap: anywhere; }
  input[type='number'], input[type='text'] { width: 100%; min-width: 0; height: 38px; padding: 0 11px; border: 1px solid var(--line-strong); border-radius: 9px; background: var(--surface); user-select: text; }
  [role='alert'] { margin-top: 14px; }
  footer { display: flex; gap: 8px; margin-top: 20px; }
  footer span { flex: 1; }
  .version { color: var(--ink-2); font-size: 12px; }
</style>
