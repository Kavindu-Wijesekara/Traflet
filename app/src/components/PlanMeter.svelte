<script lang="ts">
  import { bytes, percent, tick } from '../lib/format';
  import { shortDay } from '../lib/dates';
  import type { Plan } from '../lib/types';
  import { forecast } from '../lib/words';
  import Icon from './Icon.svelte';

  let { plans, network, today, onedit }: {
    plans: Plan[];
    /** The network being looked at; null is all of them. */
    network: string | null;
    today: string;
    onedit: () => void;
  } = $props();
  const limited = $derived(plans.filter((p) => p.limit_bytes && (network === null || p.network === network)));
</script>

<section aria-label="Monthly limits">
  {#each limited as plan (plan.network)}
    {const outlook = $derived(forecast(plan, today)!)}
    {const limit = $derived(plan.limit_bytes!)}
    <!-- The bar is as long as the limit, or longer when the forecast passes it. -->
    {const full = $derived(Math.max(limit, plan.used, Math.min(plan.projected, limit * 1.35)))}
    <div class="plan">
      <div class="row">
        <span><strong>{bytes(plan.used)}</strong> of {tick(limit)}{plan.network ? ` on ${plan.network}` : ''} {plan.period_start.endsWith('-01') ? 'this month' : `since ${shortDay(plan.period_start)}`}</span>
        <button class="link" onclick={onedit}>Change limit</button>
      </div>
      <div class="meter" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(100, Math.round((plan.used / limit) * 100))} aria-label="{percent(plan.used, limit)} of the {plan.network ?? 'monthly'} limit used">
        <div class="ahead" style:width="{Math.min(100, (plan.projected / full) * 100)}%"></div>
        <div class="used {outlook.level}" style:width="{(plan.used / full) * 100}%"></div>
        {#if full > limit}<div class="mark" style:left="{(limit / full) * 100}%"></div>{/if}
      </div>
      <p class="quiet">
        {#if outlook.level !== 'ok'}<Icon name="alert" color={outlook.level === 'over' ? 'var(--critical)' : 'var(--ink)'} />{/if}
        <span><b class={{ strong: outlook.level !== 'ok' }}>{outlook.text}</b> {outlook.allowance}</span>
      </p>
    </div>
  {:else}
    <div class="row">
      <span class="quiet">{network ? `No limit on ${network}.` : 'On a limited connection? Set a limit for that network.'}</span>
      <button class="link" onclick={onedit}>Set limit</button>
    </div>
  {/each}
</section>

<style>
  section { max-height: 170px; overflow-y: auto; padding-top: 14px; border-top: 1px solid var(--line); }
  .plan + .plan { margin-top: 12px; }
  .row { display: flex; justify-content: space-between; align-items: baseline; gap: 16px; }
  strong { font: 700 17px var(--display); }
  .link { font-weight: 500; white-space: nowrap; text-decoration: underline; text-decoration-color: var(--line-strong); text-underline-offset: 3px; }
  .link:hover { text-decoration-color: currentColor; }
  .meter { position: relative; height: 10px; margin: 9px 0 8px; border-radius: 5px; background: var(--track); }
  .meter div { position: absolute; inset-block: 0; left: 0; border-radius: 5px; transition: width 260ms; }
  .ahead { background: color-mix(in srgb, var(--down) 32%, transparent); }
  .used { background: var(--down); }
  .used.warn { background: var(--warn); }
  .used.over { background: var(--critical); }
  .meter .mark { inset-block: -4px; width: 2px; background: var(--ink); }
  p { display: flex; align-items: center; gap: 6px; font-size: 13px; }
  b { font-weight: inherit; }
  b.strong { color: var(--ink); font-weight: 600; }
</style>
