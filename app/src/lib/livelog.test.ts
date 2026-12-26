import { describe, expect, it } from 'vitest';
import { KEEP, merge, nearest, spanOf, usage } from './livelog';
import type { Tick } from './types';

const tick = (at_ms: number, apps: [string, number][] = []): Tick => {
  const list = apps.map(([name, rx]) => ({ name, icon: null, rx, tx: 0 }));
  return { at_ms, dur_ms: 2000, rx: list.reduce((n, a) => n + a.rx, 0), tx: 0, apps: list };
};

describe('the live log', () => {
  it('adds readings and forgets those older than half an hour', () => {
    const log = merge([tick(1000)], [tick(3000)]);
    expect(log.map((t) => t.at_ms)).toEqual([1000, 3000]);
    const long = Array.from({ length: KEEP / 2000 + 5 }, (_, i) => tick(i * 2000));
    const kept = merge([], long);
    expect(kept.at(-1)!.at_ms - kept[0].at_ms).toBeLessThanOrEqual(KEEP);
  });

  it('starts over after a gap rather than drawing across it', () => {
    expect(merge([tick(1000)], [tick(60_000)]).map((t) => t.at_ms)).toEqual([60_000]);
  });

  it('shows five minutes at least and grows with what it holds', () => {
    expect(spanOf([])).toBe(300_000);
    expect(spanOf([tick(0), tick(900_000)])).toBe(900_000);
  });

  it('adds up each app, with its speed in the latest reading', () => {
    const log = [tick(2000, [['a', 10], ['b', 500]]), tick(4000, [['a', 30]])];
    expect(usage(log)).toEqual([
      { name: 'b', icon: null, bytes: 500, speed: 0 },
      { name: 'a', icon: null, bytes: 40, speed: 15 },
    ]);
  });

  it('finds the reading nearest a moment', () => {
    const log = [tick(2000), tick(4000), tick(6000)];
    expect(nearest(log, 4700)?.at_ms).toBe(4000);
    expect(nearest([], 1)).toBeNull();
  });
});
