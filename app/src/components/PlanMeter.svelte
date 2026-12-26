<script lang="ts">
  import { bytes, percent, tick } from '../lib/format';
  import { shortDay } from '../lib/dates';
  import type { Plan } from '../lib/types';
  import { forecast } from '../lib/words';
  import Icon from './Icon.svelte';

  let { plan, today, onedit }: { plan: Plan | null; today: string; onedit: () => void } = $props();
  const outlook = $derived(plan && forecast(plan, today));
  const limit = $derived(plan?.limit_bytes ?? 0);
  // The bar is as long as the limit, or longer when the forecast passes it.
  const full = $derived(plan ? Math.max(limit, plan.used, Math.min(plan.projected, limit * 1.35)) : 1);
</script>

<section aria-label="Monthly limit">
  {#if plan && outlook}
    <div class="row">
      <span><strong>{bytes(plan.used)}</strong> of {tick(limit)} {plan.period_start.endsWith('-01') ? 'this month' : `since ${shortDay(plan.period_start)}`}</span>
      <button class="link" onclick={onedit}>Change limit</button>
    </div>
    <div class="meter" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(100, Math.round((plan.used / limit) * 100))} aria-label="{percent(plan.used, limit)} of the monthly limit used">
      <div class="ahead" style:width="{Math.min(100, (plan.projected / full) * 100)}%"></div>
      <div class="used {outlook.level}" style:width="{(plan.used / full) * 100}%"></div>
      {#if full > limit}<div class="mark" style:left="{(limit / full) * 100}%"></div>{/if}
    </div>
    <p class="quiet">
      {#if outlook.level !== 'ok'}<Icon name="alert" color={outlook.level === 'over' ? 'var(--critical)' : 'var(--ink)'} />{/if}
      <span><b class={{ strong: outlook.level !== 'ok' }}>{outlook.text}</b> {outlook.allowance}</span>
    </p>
  {:else}
    <div class="row">
      <span class="quiet">On a monthly data plan? Set your limit to see how long it will last.</span>
      <button class="link" onclick={onedit}>Set limit</button>
    </div>
  {/if}
</section>

<style>
  section { padding-top: 14px; border-top: 1px solid var(--line); }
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
