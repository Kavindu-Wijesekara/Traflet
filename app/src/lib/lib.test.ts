import { describe, expect, it } from 'vitest';
import { extents, tangents, valueAt } from './curve';
import { addDays, dayRange, daysBetween, monthGrid, resolve } from './dates';
import { bytes, percent, tick, ticks } from './format';
import type { Plan } from './types';
import { forecast, peak } from './words';

describe('format', () => {
  it('never prints a thousand of a unit', () => {
    expect([0, 999, 1500, 999_999, 9_950_000, 999_999_999, 3.4e9, 1.5e12].map(bytes)).toEqual([
      '0 B', '999 B', '2 KB', '1.0 MB', '10 MB', '1.0 GB', '3.4 GB', '1.50 TB',
    ]);
  });
  it('makes round ticks', () => {
    expect(ticks(4_300_000, 3)).toEqual([2_000_000, 4_000_000]);
    expect(ticks(0, 3)).toEqual([]);
    expect(tick(2_000_000)).toBe('2 MB');
  });
  it('does not round a small share to zero', () => {
    expect(percent(1, 1000)).toBe('under 1%');
    expect(percent(0, 0)).toBe('0%');
  });
});

describe('dates', () => {
  it('steps over months, years and clock changes', () => {
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
    expect(addDays('2026-03-29', 1)).toBe('2026-03-30');
    expect(daysBetween('2026-03-01', '2026-04-01')).toBe(31);
  });
  it('resolves ranges, both ends included', () => {
    expect(resolve({ kind: 'week' }, '2026-12-26')).toEqual({ from: '2026-12-20', to: '2026-12-26' });
    expect(resolve({ kind: 'month' }, '2026-12-26').from).toBe('2026-11-27');
    expect(dayRange('2026-12-25', '2026-12-26')).toEqual({ kind: 'yesterday' });
  });
  it('lays out a month in Monday-first weeks', () => {
    const grid = monthGrid('2026-12-26');
    expect(grid.indexOf('2026-12-01')).toBe(1); // a Tuesday
    expect(grid.length % 7).toBe(0);
    expect(grid.filter(Boolean)).toHaveLength(31);
  });
});

describe('forecast', () => {
  const plan = (used: number, projected: number): Plan => ({
    network: null, limit_bytes: 100e9, used, projected, period_start: '2026-12-01', period_end: '2026-12-31',
  });
  it('covers within, heading over, and over', () => {
    expect(forecast(plan(40e9, 50e9), '2026-12-26')).toMatchObject({ level: 'ok', text: 'On pace for 50.0 GB by 31 Dec.', allowance: '10.0 GB a day keeps you within it.' });
    // 80 GB in 20 days is 4 GB a day, so 100 GB falls on day 25.
    expect(forecast(plan(80e9, 124e9), '2026-12-20')).toMatchObject({ level: 'warn', text: 'At this pace you will reach the limit around 25 Dec.' });
    expect(forecast(plan(103e9, 160e9), '2026-12-20')).toMatchObject({ level: 'over', text: 'Over the limit by 3.0 GB. Resets on 1 Jan.' });
    expect(forecast({ ...plan(1, 1), limit_bytes: null }, '2026-12-20')).toBeNull();
  });
});

it('names the busiest hour only when there is a comparison', () => {
  const day = [{ day: '2026-12-26', rx: 5, tx: 0 }];
  expect(peak(day, [{ hour: 9, rx: 5, tx: 0 }])).toBe('');
  expect(peak(day, [{ hour: 9, rx: 1, tx: 0 }, { hour: 23, rx: 4e6, tx: 0 }])).toBe('Busiest from 23:00 to 00:00, with 4.0 MB.');
});

describe('curve', () => {
  it('stays within neighbouring readings', () => {
    const p = [0, 0, 100, 100, 5].map((y, i) => ({ x: i * 10, y }));
    const m = tangents(p);
    for (let x = 0; x <= 40; x++) {
      const y = valueAt(p, m, x);
      expect(y).toBeGreaterThanOrEqual(0);
      expect(y).toBeLessThanOrEqual(100 + 1e-9);
    }
    expect(valueAt(p, m, 20)).toBe(100);
  });
  it('keeps a strip for the smaller side', () => {
    expect(extents(100, 0, 10)).toEqual({ down: 100, up: 22 });
    expect(extents(0, 100, 10)).toEqual({ down: 22, up: 100 });
  });
});
