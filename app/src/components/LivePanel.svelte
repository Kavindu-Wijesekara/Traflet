<script lang="ts">
  import { bytes, parts } from '../lib/format';
  import type { CollectorState, Live } from '../lib/types';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import type { Snippet } from 'svelte';

  let { live, collector, graph }: {
    live: Live | null;
    collector: CollectorState | null;
    /** Without it, only the speeds are shown. */
    graph?: Snippet;
  } = $props();

  const START = 'sudo systemctl start traflet';
  const now = $derived(live?.points.at(-1));
  const off = $derived(!live && (collector === 'stopped' || collector === 'never_ran'));
  let copied = $state(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(START);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      // The command stays selectable.
    }
  }
</script>

<section class={['live', { flat: live && !graph, tall: graph }]} aria-label="Live speed">
  {#if live}
    <header>
      {#each [['down', 'Download', now?.down ?? 0], ['up', 'Upload', now?.up ?? 0]] as const as [dir, label, value]}
        {const [n, unit] = $derived(parts(value))}
        <div class="speed">
          <span class="label"><Icon name={dir} color="var(--{dir})" />{label}</span>
          <span class="value num">{n}<small>{unit}/s</small></span>
        </div>
      {/each}
      <div class="now">
        <span class="label">Using the network now</span>
        <ul>
          {#each live.apps.slice(0, 3) as app (app.name)}
            <li>
              <AppIcon name={app.name} icon={app.icon} size={28} />
              <span class="app"><span class="name">{app.name}</span><span class="num quiet">{bytes(app.down + app.up)}/s</span></span>
            </li>
          {:else}
            <li class="quiet">Nothing at the moment</li>
          {/each}
        </ul>
      </div>
    </header>
    {#if graph}<div class="plot">{@render graph()}</div>{/if}
  {:else if off}
    <div class="message" role="status">
      <h1>{collector === 'never_ran' ? 'Traflet has not recorded anything yet' : 'Recording has stopped'}</h1>
      <p>
        {collector === 'never_ran'
          ? 'The background service counts your data. Start it, and usage appears here within a few seconds.'
          : 'New usage is not being counted. Your history below is safe. Start the background service to carry on.'}
      </p>
      <div class="command">
        <code>{START}</code>
        <button class="btn solid" onclick={copy}>{copied ? 'Copied' : 'Copy command'}</button>
      </div>
    </div>
  {:else}
    <div class="message quiet">Waiting for the first speed reading</div>
  {/if}
</section>

<style>
  .live {
    display: flex;
    flex-direction: column;
    /* Short windows take the space from here, not from the history. */
    height: clamp(190px, 100vh - 485px, 292px);
    flex: none;
    background: var(--sky);
  }
  header { display: flex; gap: 36px; padding: 8px 24px 12px; }
  .label { display: flex; align-items: center; gap: 5px; color: var(--ink-2); font-size: 13px; }
  .speed { min-width: 138px; }
  .value {
    display: block;
    font: 700 34px/1.15 var(--display);
    letter-spacing: -0.02em;
  }
  small { margin-left: 5px; font-size: 16px; font-weight: 600; letter-spacing: 0; color: var(--ink-2); }
  .now { margin-left: auto; min-width: 0; }
  li { display: flex; align-items: center; gap: 9px; width: 138px; min-width: 0; }
  .app { min-width: 0; line-height: 1.3; font-size: 13px; }
  .app > span { display: block; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 500; }
  .now ul { display: flex; gap: 18px; min-height: 40px; margin-top: 3px; }
  .plot { flex: 1; min-height: 0; }
  .message { margin: auto; padding: 24px; max-width: 560px; text-align: center; }
  h1 { font: 700 24px/1.25 var(--display); letter-spacing: -0.01em; margin-bottom: 8px; }
  .command { display: inline-flex; align-items: center; gap: 12px; margin-top: 18px; padding: 6px 6px 6px 16px; border-radius: 13px; background: var(--surface); }
  code { font-size: 13px; user-select: all; }
  @media (max-width: 860px) {
    .live { height: 292px; }
  }
  @media (max-width: 720px) {
    header { gap: 16px; }
    .speed { min-width: 112px; }
    li { width: auto; }
    li:nth-child(n + 2) { display: none; }
    .value { font-size: 26px; }
  }
  .live.tall { height: clamp(230px, 52vh, 440px); }
  .live.flat { height: auto; border-bottom: 1px solid var(--line); }
</style>
