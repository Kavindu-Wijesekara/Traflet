<script lang="ts">
  import { hourSpan, longDay } from '../lib/dates';
  import { bytes } from '../lib/format';
  import type { DayTotal, HourTotal } from '../lib/types';

  let { days, hours }: { days: DayTotal[]; hours: HourTotal[] } = $props();
  const rows = $derived(
    hours.length
      ? hours.map((h) => ({ label: hourSpan(h.hour), rx: h.rx, tx: h.tx }))
      : days.map((d) => ({ label: longDay(d.day), rx: d.rx, tx: d.tx })).reverse(),
  );
</script>

<div class="scroll">
  <table class="num">
    <thead><tr><th>{hours.length ? 'Hour' : 'Day'}</th><th>Download</th><th>Upload</th><th>Total</th></tr></thead>
    <tbody>
      {#each rows as r}
        <tr><td>{r.label}</td><td>{bytes(r.rx)}</td><td>{bytes(r.tx)}</td><td>{bytes(r.rx + r.tx)}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .scroll { height: 100%; overflow-y: auto; }
  table { width: 100%; border-collapse: collapse; }
  th { position: sticky; top: 0; background: var(--ground); color: var(--ink-2); font-weight: 500; }
  th, td { padding: 6px 12px 6px 0; text-align: right; border-bottom: 1px solid var(--line); }
  th:first-child, td:first-child { text-align: left; }
</style>
