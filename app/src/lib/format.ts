/** Decimal units, with cut-offs where rounding would otherwise print "1000". */
export function bytes(n: number): string {
  if (n < 1_000) return `${Math.round(n)} B`;
  if (n < 999_500) return `${Math.round(n / 1e3)} KB`;
  if (n < 9_950_000) return `${(n / 1e6).toFixed(1)} MB`;
  if (n < 999_500_000) return `${Math.round(n / 1e6)} MB`;
  if (n < 999_950_000_000) return `${(n / 1e9).toFixed(1)} GB`;
  return `${(n / 1e12).toFixed(2)} TB`;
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
  const pow = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((m) => m * pow).find((s) => s >= rough * 0.999)!;
  const out: number[] = [];
  for (let i = 1; i * step <= max * 1.001; i++) out.push(i * step);
  return out;
}

export function percent(part: number, whole: number): string {
  if (whole <= 0) return '0%';
  const p = (part / whole) * 100;
  return p > 0 && p < 1 ? 'under 1%' : `${Math.round(p)}%`;
}
