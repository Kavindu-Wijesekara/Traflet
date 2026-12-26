<script lang="ts">
  import { extents } from '../lib/curve';
  import { hourLabel, hourSpan, longDay, shortDay, weekday } from '../lib/dates';
  import { bytes, tick, ticks } from '../lib/format';
  import type { DayTotal, HourTotal } from '../lib/types';

  let { days, hours, today, onday, hour, onhour }: {
    days: DayTotal[];
    hours: HourTotal[];
    today: string;
    onday: (day: string) => void;
    /** The hour whose apps are listed. */
    hour: number | null;
    onhour: (hour: number | null) => void;
  } = $props();

  const bars = $derived(
    hours.length
      ? hours.map((h) => ({ ...h, at: h.hour as number | null, day: '', axis: h.hour % 3 === 0 ? hourLabel(h.hour) : '', title: hourSpan(h.hour) }))
      : days.map((d, i) => ({
          ...d,
          at: null as number | null,
          axis: days.length <= 10 ? (d.day === today ? 'Today' : weekday(d.day)) : (days.length - 1 - i) % 5 === 0 ? shortDay(d.day) : '',
          title: longDay(d.day),
        })),
  );
  const size = $derived(extents(Math.max(0, ...bars.map((b) => b.rx)), Math.max(0, ...bars.map((b) => b.tx)), 1000));
  const whole = $derived(size.down + size.up);
  const base = $derived((size.down / whole) * 100);
  const lines = $derived(ticks(size.down, 3));

  let active = $state<number | null>(null);
  let focused = $state(0);
  const stop = $derived(Math.min(focused, bars.length - 1));
  const shown = $derived(active !== null ? bars[active] : undefined);

  function keys(e: KeyboardEvent) {
    const move = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!move) return;
    e.preventDefault();
    focused = Math.max(0, Math.min(bars.length - 1, stop + move));
    (e.currentTarget as HTMLElement).querySelectorAll('button')[focused]?.focus();
  }
</script>

<div class="chart">
  <div class="scale num" aria-hidden="true">
    {#each lines as t}<span style:top="{base - (t / whole) * 100}%">{tick(t)}</span>{/each}
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="plot" onkeydown={keys} onpointerleave={() => (active = null)}>
    {#each lines as t}<div class="line" style:top="{base - (t / whole) * 100}%"></div>{/each}
    <div class="line base" style:top="{base}%"></div>
    <div class="bars">
      {#each bars as b, i}
        <button
          class={{ dim: active !== null ? active !== i : hour !== null && b.at !== hour }}
          aria-pressed={b.at === null ? undefined : b.at === hour}
          tabindex={i === stop ? 0 : -1}
          aria-label="{b.title}: {bytes(b.rx)} down, {bytes(b.tx)} up"
          onpointerenter={() => (active = i)}
          onfocus={() => { active = i; focused = i; }}
          onblur={() => (active = null)}
          onclick={() => (b.at === null ? onday(b.day) : onhour(b.at === hour ? null : b.at))}
        >
          <span class="down" style:bottom="calc({100 - base}% + 1px)" style:height="{(b.rx / whole) * 100}%"></span>
          <span class="up" style:top="calc({base}% + 2px)" style:height="{(b.tx / whole) * 100}%"></span>
        </button>
      {/each}
    </div>
    {#if shown && active !== null}
      {const x = $derived((((active ?? 0) + 0.5) / bars.length) * 100)}
      <div class="tip" style:left="{x}%" style:top="-6px" style:transform="translateX({x < 20 ? 0 : x > 80 ? -100 : -50}%)">
        <span class="quiet">{shown.title}</span>
        <div><i style:background="var(--down)"></i><strong>{bytes(shown.rx)}</strong> down</div>
        <div><i style:background="var(--up)"></i><strong>{bytes(shown.tx)}</strong> up</div>
      </div>
    {/if}
  </div>
  <div class="axis num" aria-hidden="true">
    {#each bars as b, i}
      {#if b.axis}<span style:left="{((i + 0.5) / bars.length) * 100}%">{b.axis}</span>{/if}
    {/each}
  </div>
</div>

<style>
  .chart { display: grid; grid-template: minmax(0, 1fr) 24px / 56px minmax(0, 1fr); height: 100%; font-size: 12px; }
  .scale { position: relative; color: var(--ink-2); }
  .scale span { position: absolute; right: 10px; transform: translateY(-50%); white-space: nowrap; }
  .plot { position: relative; }
  .line { position: absolute; inset-inline: 0; height: 1px; background: var(--line); }
  .line.base { background: var(--line-strong); }
  .bars { position: absolute; inset: 0; display: flex; }
  button { position: relative; flex: 1; transition: opacity 120ms; }
  button.dim { opacity: 0.45; }
  button span {
    position: absolute;
    left: 50%;
    width: min(24px, 64%);
    transform: translateX(-50%);
    transition: height 260ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .down { background: var(--down); border-radius: 4px 4px 0 0; }
  .up { background: var(--up); border-radius: 0 0 4px 4px; }
  .axis { grid-column: 2; position: relative; color: var(--ink-2); }
  .axis span { position: absolute; top: 7px; transform: translateX(-50%); white-space: nowrap; }
  i { width: 12px; height: 3px; border-radius: 2px; }
</style>
