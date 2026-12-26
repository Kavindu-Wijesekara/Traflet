<script lang="ts">
  import { extents, tangents, valueAt, type XY } from '../lib/curve';
  import { bytes, tick, ticks } from '../lib/format';
  import { prefs } from '../lib/prefs.svelte';
  import { view } from '../lib/shell.svelte';
  import { theme } from '../lib/theme.svelte';
  import type { Tick } from '../lib/types';

  let { log, span, until, picked, onpick }: {
    log: Tick[];
    /** How much time the width shows. */
    span: number;
    /** Where a paused graph ends. Null while it scrolls. */
    until: number | null;
    picked: number | null;
    onpick: (at: number) => void;
  } = $props();

  // Drawn this far in the past, so the newest reading slides in instead of popping up.
  const DELAY = 2_600;
  // The graph moves about 3 pixels a second. Redrawing more often only costs CPU.
  const FRAME = 500;
  const FLOOR = 20_000;
  const RIGHT = 26;

  let canvas: HTMLCanvasElement;
  let width = $state(0);
  let height = $state(0);
  let pointer = $state<number | null>(null);
  let tip = $state<{ x: number; ago: number; down: number; up: number } | null>(null);
  let scale: { down: number; up: number } | null = null;

  const series = $derived.by(() => {
    const speed = (bytes: number, ms: number) => (bytes * 1000) / Math.max(1, ms);
    const down = log.map((t): XY => ({ x: t.at_ms, y: speed(t.rx, t.dur_ms) }));
    const up = log.map((t): XY => ({ x: t.at_ms, y: speed(t.tx, t.dur_ms) }));
    return {
      down, up,
      mDown: tangents(down),
      mUp: tangents(up),
      want: extents(Math.max(0, ...down.map((p) => p.y)) * 1.12, Math.max(0, ...up.map((p) => p.y)) * 1.12, FLOOR),
    };
  });

  const colors = $derived.by(() => {
    void theme.name;
    const css = getComputedStyle(document.documentElement);
    const get = (name: string) => css.getPropertyValue(name).trim();
    return { down: get('--down'), up: get('--up'), ink: get('--ink'), ink2: get('--ink-2'), line: get('--line-strong'), sky: get('--sky') };
  });

  function draw(settle: boolean) {
    const ctx = canvas?.getContext('2d');
    if (!ctx || !width || !height) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.round(width * dpr) || canvas.height !== Math.round(height * dpr)) {
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, width, height);

    const { want } = series;
    if (!scale || settle) scale = { ...want };
    else {
      scale.down += (want.down - scale.down) * 0.12;
      scale.up += (want.up - scale.up) * 0.12;
    }
    const k = height / (scale.down + scale.up);
    const base = scale.down * k;
    const edge = width - RIGHT;
    const end = until ?? Date.now() - DELAY;
    const perMs = edge / span;
    const xOf = (time: number) => edge - (end - time) * perMs;
    const timeOf = (x: number) => end - (edge - x) / perMs;

    ctx.lineWidth = 1;
    ctx.font = `500 11.5px ${getComputedStyle(canvas).fontFamily}`;
    ctx.textBaseline = 'bottom';
    const labels: [string, number][] = [];
    for (const t of ticks(scale.down * 0.94, 3)) {
      const y = Math.round(base - t * k) + 0.5;
      ctx.globalAlpha = 0.45;
      ctx.strokeStyle = colors.line;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
      labels.push([`${tick(t)}/s`, y]);
    }
    ctx.globalAlpha = 1;

    const paint = (points: XY[], m: number[], color: string, sign: 1 | -1) => {
      if (points.length < 2) return;
      const y = (v: number) => base - sign * (v * k + 1);
      const trace = () => {
        ctx.moveTo(xOf(points[0].x), y(points[0].y));
        for (let i = 0; i < points.length - 1; i++) {
          const a = points[i];
          const b = points[i + 1];
          const h = (b.x - a.x) / 3;
          ctx.bezierCurveTo(xOf(a.x + h), y(a.y + m[i] * h), xOf(b.x - h), y(b.y - m[i + 1] * h), xOf(b.x), y(b.y));
        }
      };
      ctx.save();
      ctx.beginPath();
      ctx.rect(0, 0, edge, height);
      ctx.clip();
      ctx.beginPath();
      trace();
      ctx.lineTo(xOf(points[points.length - 1].x), base - sign);
      ctx.lineTo(xOf(points[0].x), base - sign);
      ctx.closePath();
      const fill = ctx.createLinearGradient(0, sign > 0 ? 0 : height, 0, base);
      fill.addColorStop(0, color);
      fill.addColorStop(1, `${color}2e`); // the tokens are plain #rrggbb
      ctx.globalAlpha = 0.5;
      ctx.fillStyle = fill;
      ctx.fill();
      ctx.globalAlpha = 1;
      ctx.beginPath();
      trace();
      ctx.strokeStyle = color;
      ctx.lineWidth = 2;
      ctx.lineJoin = 'round';
      ctx.stroke();
      ctx.restore();
    };
    paint(series.down, series.mDown, colors.down, 1);
    paint(series.up, series.mUp, colors.up, -1);

    ctx.fillStyle = colors.line;
    ctx.fillRect(0, Math.round(base), width, 1);

    ctx.fillStyle = colors.ink2;
    for (const [text, y] of labels) ctx.fillText(text, 24, y - 3);

    const dot = (x: number, value: number, color: string, sign: 1 | -1) => {
      // Near zero the two dots would cover each other, and the lines say enough.
      if (value * k < 5) return;
      ctx.beginPath();
      ctx.arc(x, base - sign * (value * k + 1), 6, 0, 7);
      ctx.fillStyle = colors.sky;
      ctx.fill();
      ctx.beginPath();
      ctx.arc(x, base - sign * (value * k + 1), 4, 0, 7);
      ctx.fillStyle = color;
      ctx.fill();
    };
    const at = (time: number) => ({
      down: valueAt(series.down, series.mDown, time),
      up: valueAt(series.up, series.mUp, time),
    });
    const now = at(end);
    dot(edge, now.down, colors.down, 1);
    dot(edge, now.up, colors.up, -1);

    if (picked !== null) {
      ctx.fillStyle = colors.ink;
      ctx.fillRect(Math.round(xOf(picked)) - 1, 0, 2, height);
    }

    if (pointer !== null && series.down.length) {
      const wanted = timeOf(Math.min(pointer, edge));
      const near = series.down.reduce((best, p, i) => (Math.abs(p.x - wanted) < Math.abs(series.down[best].x - wanted) ? i : best), 0);
      const time = Math.min(series.down[near].x, end);
      const x = xOf(time);
      ctx.fillStyle = colors.ink2;
      ctx.fillRect(Math.round(x), 0, 1, height);
      const value = time === end ? now : { down: series.down[near].y, up: series.up[near].y };
      dot(x, value.down, colors.down, 1);
      dot(x, value.up, colors.up, -1);
      tip = { x, ago: Math.max(0, Date.now() - series.down[near].x), ...value };
    } else if (tip) tip = null;
  }

  $effect(() => {
    // Redraw at once on new data, size, colours or pointer; then keep scrolling.
    void [series, colors, width, height, pointer, prefs.binary, span, until, picked];
    // Nothing is drawn while the window is minimized or hidden.
    if (!view.shown) return;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    draw(still);
    if (still || until !== null) return;
    const timer = setInterval(() => { if (!document.hidden) draw(false); }, FRAME);
    return () => clearInterval(timer);
  });

  // The time under the pointer, by the same mapping the drawing uses.
  function pick(e: MouseEvent) {
    const x = e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left;
    const edge = width - RIGHT;
    const end = until ?? Date.now() - DELAY;
    onpick(end - (edge - Math.min(x, edge)) / (edge / span));
  }

  function ago(ms: number) {
    const s = Math.round(ms / 1000);
    if (s < 4) return 'Now';
    return s < 60 ? `${s} seconds ago` : `${Math.floor(s / 60)} min ${s % 60} s ago`;
  }
</script>

<div
  class="graph"
  bind:clientWidth={width}
  bind:clientHeight={height}
  role="button"
  tabindex="0"
  aria-label="Network speed. Download above the line, upload below. Click a moment to see which apps were using the network."
  onclick={pick}
  onkeydown={(e) => { if (e.key === 'Enter' && log.length) onpick(log[log.length - 1].at_ms); }}
  onpointermove={(e) => (pointer = e.clientX - e.currentTarget.getBoundingClientRect().left)}
  onpointerleave={() => (pointer = null)}
>
  <canvas bind:this={canvas}></canvas>
  {#if tip}
    <div class="tip" style:top="8px" style:left="{tip.x > width - 190 ? tip.x - 14 : tip.x + 14}px" style:transform={tip.x > width - 190 ? 'translateX(-100%)' : null}>
      <span class="quiet">{ago(tip.ago)}</span>
      <div><i style:background="var(--down)"></i><strong>{bytes(tip.down)}/s</strong> down</div>
      <div><i style:background="var(--up)"></i><strong>{bytes(tip.up)}/s</strong> up</div>
    </div>
  {/if}
</div>

<style>
  .graph { cursor: crosshair; position: relative; height: 100%; min-height: 0; overflow: hidden; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; font-family: var(--text); }
  i { width: 12px; height: 3px; border-radius: 2px; }
</style>
