import { afterEach, describe, expect, it } from 'vitest';
import appCss from '../app.css?raw';
import { bytes, gigas, limitBytes, parts, tick, ticks } from './format';
import { DEFAULTS, parsePrefs, prefs } from './prefs.svelte';
import { contrast, mix, MODES, PALETTES, THEMES } from './themes';
import { forecast, peak } from './words';

afterEach(() => Object.assign(prefs, DEFAULTS));

describe('preferences', () => {
  it('defaults to the old behaviour', () => {
    expect(DEFAULTS).toEqual({ mode: 'system', theme: 'default', binary: false, hideGraph: false });
    for (const text of [null, 'not json', 'null']) expect(parsePrefs(text)).toEqual(DEFAULTS);
  });
  it('keeps good values and drops bad ones', () => {
    const good = { mode: 'light', theme: 'ocean', binary: true, hideGraph: true };
    expect(parsePrefs(JSON.stringify(good))).toEqual(good);
    expect(parsePrefs('{"mode":"dim","theme":"toString","binary":"yes","hideGraph":1}')).toEqual(DEFAULTS);
  });
  it('carries the single theme value of the earlier version over', () => {
    const old = (theme: string) => parsePrefs(JSON.stringify({ theme, binary: true, hideGraph: false }));
    expect(old('system')).toMatchObject({ mode: 'system', theme: 'default', binary: true });
    expect(old('light')).toMatchObject({ mode: 'light', theme: 'default' });
    expect(old('dark')).toMatchObject({ mode: 'dark', theme: 'default' });
    // The colour themes were all dark, so that is what stays on screen.
    for (const theme of ['midnight', 'ocean', 'forest', 'sunset', 'mono']) expect(old(theme)).toMatchObject({ mode: 'dark', theme });
  });
});

describe('binary units', () => {
  it('counts in 1024 and never prints 1024 of a unit', () => {
    prefs.binary = true;
    const K = 1024;
    expect([0, 1023, 1536, 1023.6 * K, 9.95 * K ** 2, 1023.8 * K ** 2, 3.4 * K ** 3, 1.5 * K ** 4].map(bytes)).toEqual([
      '0 B', '1023 B', '2 KiB', '1.0 MiB', '10 MiB', '1.0 GiB', '3.4 GiB', '1.50 TiB',
    ]);
    expect(parts(1536)).toEqual(['2', 'KiB']);
    expect(tick(2 * K ** 2)).toBe('2 MiB');
  });
  it('makes ticks that are round in binary', () => {
    prefs.binary = true;
    expect(ticks(4.3 * 1024 ** 2, 3).map(tick)).toEqual(['2 MiB', '4 MiB']);
    expect(ticks(2900 * 1024, 3).map(tick)).toEqual(['1 MiB', '2 MiB']);
  });
  it('reaches the sentences', () => {
    prefs.binary = true;
    expect(peak([], [{ hour: 1, rx: 1, tx: 0 }, { hour: 9, rx: 4 * 1024 ** 2, tx: 0 }])).toContain('4.0 MiB');
    const G = 1024 ** 3;
    const plan = { network: null, limit_bytes: 100 * G, used: 40 * G, projected: 50 * G, period_start: '2026-12-01', period_end: '2026-12-31' };
    expect(forecast(plan, '2026-12-26')).toMatchObject({ text: 'On pace for 50.0 GiB by 31 Dec.', allowance: '10.0 GiB a day keeps you within it.' });
  });
});

describe('limit field', () => {
  it('uses the chosen unit', () => {
    expect(gigas(120e9)).toBe(120);
    expect(limitBytes(5, null)).toBe(5e9);
    prefs.binary = true;
    expect(gigas(120e9)).toBe(111.76);
    expect(limitBytes(5, null)).toBe(5 * 1024 ** 3);
  });
  it('does not drift when the number is left alone', () => {
    prefs.binary = true;
    expect(limitBytes(111.76, 120e9)).toBe(120e9);
    expect(limitBytes(112, 120e9)).toBe(112 * 1024 ** 3);
    expect(limitBytes(null, 120e9)).toBeNull();
    expect(limitBytes(0, 120e9)).toBeNull();
  });
});

describe('themes', () => {
  it('measures contrast', () => {
    expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 5);
    expect(mix('#000000', '#ffffff', 0.5)).toBe('#808080');
  });
  it('offers three modes and six themes, each light and dark', () => {
    expect(MODES.map((m) => m.id)).toEqual(['system', 'light', 'dark']);
    expect(THEMES.map((t) => t.id)).toEqual(['default', 'midnight', 'ocean', 'forest', 'sunset', 'mono']);
    for (const t of THEMES) {
      expect(PALETTES[t.id].light.dark).toBe(false);
      expect(PALETTES[t.id].dark.dark).toBe(true);
    }
  });
  it('makes Midnight look unlike Default', () => {
    for (const shade of ['light', 'dark'] as const) {
      const [a, b] = [PALETTES.default[shade].vars, PALETTES.midnight[shade].vars];
      for (const key of ['ground', 'sky', 'down', 'up']) expect(a[key]).not.toBe(b[key]);
      // Another hue, not only another shade: the download colour is violet.
      const [r, g, blue] = [1, 3, 5].map((i) => parseInt(b.down.slice(i, i + 2), 16));
      expect(blue).toBeGreaterThan(r);
      expect(r).toBeGreaterThan(g);
    }
  });

  const SURFACES = ['sky', 'ground', 'surface', 'raised', 'hover', 'picked'] as const;
  const all = THEMES.flatMap((t) => (['light', 'dark'] as const).map((shade) => [t.id, shade] as const));
  for (const [id, shade] of all) {
    it(`${id} ${shade}: text is readable everywhere`, () => {
      const { vars: v, heat } = PALETTES[id][shade];
      for (const bg of SURFACES) {
        expect(contrast(v.ink, v[bg]), `ink on ${bg}`).toBeGreaterThanOrEqual(4.5);
        expect(contrast(v['ink-2'], v[bg]), `ink-2 on ${bg}`).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(v['on-button'], v.button)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(v.ink, v.track), 'icon letter').toBeGreaterThanOrEqual(4.5);
      expect(contrast(v.ink, mix(v.raised, v.down, heat / 100)), 'busiest calendar day').toBeGreaterThanOrEqual(4.5);
    });
    if (id === 'default') continue; // shipped palettes, validated before
    it(`${id} ${shade}: lines and icons stand out`, () => {
      const v = PALETTES[id][shade].vars;
      for (const bg of ['sky', 'ground', 'surface', 'raised'] as const) {
        for (const fg of ['down', 'up', 'critical', 'warn'] as const) expect(contrast(v[fg], v[bg]), `${fg} on ${bg}`).toBeGreaterThanOrEqual(3);
      }
    });
  }
});

it('keeps Default the same as app.css', () => {
  const [light, dark] = appCss.split('@media (prefers-color-scheme: dark)');
  for (const [shade, css] of [['light', light], ['dark', dark]] as const) {
    for (const [key, value] of Object.entries(PALETTES.default[shade].vars)) {
      // Dark leaves some tokens to the light block.
      const found = css.match(new RegExp(`--${key}: ([^;]+);`)) ?? light.match(new RegExp(`--${key}: ([^;]+);`));
      expect(found?.[1], `${shade} --${key}`).toBe(value);
    }
  }
});
