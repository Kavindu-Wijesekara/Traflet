// Readings kept while the window is open: five minutes from the service at
// first, then up to half an hour.
import type { Tick } from './types';

export const KEEP = 30 * 60_000;
const LEAST = 5 * 60_000;
// Readings come every 2 s. A longer hole means the window was not looking.
const GAP = 10_000;

export interface Used { name: string; icon: string | null; bytes: number; speed: number }

export function merge(log: Tick[], more: Tick[]): Tick[] {
  if (!more.length) return log;
  const broken = log.length && more[0].at_ms - log[log.length - 1].at_ms > GAP;
  const all = broken ? more : [...log, ...more];
  const from = all[all.length - 1].at_ms - KEEP;
  return all[0].at_ms < from ? all.filter((t) => t.at_ms >= from) : all;
}

export const spanOf = (log: Tick[]) => Math.max(LEAST, log.length ? log[log.length - 1].at_ms - log[0].at_ms : 0);

/** Each app's bytes over these readings and its speed in the last, biggest first. */
export function usage(log: Tick[]): Used[] {
  const apps = new Map<string, Used>();
  const last = log.at(-1);
  for (const t of log) {
    for (const a of t.apps) {
      const sum = apps.get(a.name) ?? { name: a.name, icon: a.icon, bytes: 0, speed: 0 };
      sum.bytes += a.rx + a.tx;
      if (t === last) sum.speed += ((a.rx + a.tx) * 1000) / Math.max(1, t.dur_ms);
      apps.set(a.name, sum);
    }
  }
  return [...apps.values()].sort((a, b) => b.bytes - a.bytes);
}

export function nearest(log: Tick[], at: number): Tick | null {
  return log.reduce<Tick | null>((best, t) => (!best || Math.abs(t.at_ms - at) < Math.abs(best.at_ms - at) ? t : best), null);
}
