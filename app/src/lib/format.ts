import { prefs } from './prefs.svelte';

/** 1000 or 1024, as chosen in the settings. */
const step = () => (prefs.binary ? 1024 : 1000);
const units = () => (prefs.binary ? ['KiB', 'MiB', 'GiB', 'TiB'] : ['KB', 'MB', 'GB', 'TB']);

/** With cut-offs where rounding would otherwise print a whole next unit. */
export function bytes(n: number): string {
  const k = step();
  const [kilo, mega, giga, tera] = units();
  if (n < k) return `${Math.round(n)} B`;
  if (n < (k - 0.5) * k) return `${Math.round(n / k)} ${kilo}`;
  if (n < 9.95 * k ** 2) return `${(n / k ** 2).toFixed(1)} ${mega}`;
  if (n < (k - 0.5) * k ** 2) return `${Math.round(n / k ** 2)} ${mega}`;
  if (n < (k - 0.05) * k ** 3) return `${(n / k ** 3).toFixed(1)} ${giga}`;
  return `${(n / k ** 4).toFixed(2)} ${tera}`;
}

/** The monthly limit as typed, in GB or GiB. */
export const gigas = (n: number) => Math.round((n / step() ** 3) * 100) / 100;

/** Back to bytes. A number left as it was shown keeps the exact bytes behind it. */
export function limitBytes(typed: number | null, exact: number | null): number | null {
  if (!typed) return null;
  return exact !== null && typed === gigas(exact) ? exact : Math.round(typed * step() ** 3);
}

/** Value and unit apart, so the unit can be set smaller. */
export function parts(n: number): [string, string] {
  const [value, unit] = bytes(n).split(' ');
  return [value, unit];
}

/** Axis label: no needless ".0". */
export const tick = (n: number) => bytes(n).replace('.0 ', ' ');

/** Round steps from 0 up to at most `max`. */
export function ticks(max: number, want: number): number[] {
  if (!(max > 0)) return [];
  const rough = max / want;
  // Round within a unit (1, 2, 5, 10 ...), so that labels come out whole.
  const k = step();
  const unit = k ** Math.floor(Math.log(rough) / Math.log(k) + 1e-9);
  const pow = 10 ** Math.floor(Math.log10(rough / unit));
  const round = [1, 2, 5, 10].map((m) => m * pow).find((s) => s >= (rough / unit) * 0.999)!;
  const size = (round < 1000 ? round : k) * unit;
  const out: number[] = [];
  for (let i = 1; i * size <= max * 1.001; i++) out.push(i * size);
  return out;
}

export function percent(part: number, whole: number): string {
  if (whole <= 0) return '0%';
  const p = (part / whole) * 100;
  return p > 0 && p < 1 ? 'under 1%' : `${Math.round(p)}%`;
}
