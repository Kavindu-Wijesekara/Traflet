// Colour themes, each in a light and a dark version. Default is a copy of
// app.css; the others are derived from a background and two traffic colours.

export type ModeId = 'system' | 'light' | 'dark';
export type ThemeId = 'default' | 'midnight' | 'ocean' | 'forest' | 'sunset' | 'mono';

export const MODES: { id: ModeId; label: string }[] = [
  { id: 'system', label: 'Follow system' },
  { id: 'light', label: 'Light' },
  { id: 'dark', label: 'Dark' },
];

export const THEMES: { id: ThemeId; label: string }[] = [
  { id: 'default', label: 'Default' },
  { id: 'midnight', label: 'Midnight' },
  { id: 'ocean', label: 'Ocean' },
  { id: 'forest', label: 'Forest' },
  { id: 'sunset', label: 'Sunset' },
  { id: 'mono', label: 'Mono' },
];

const channels = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

/** `amount` of `b` mixed into `a`. Both are #rrggbb, and so is the result. */
export function mix(a: string, b: string, amount: number): string {
  const to = channels(b);
  return `#${channels(a).map((v, i) => Math.round(v + (to[i] - v) * amount).toString(16).padStart(2, '0')).join('')}`;
}

/** WCAG contrast ratio, 1 to 21. */
export function contrast(a: string, b: string): number {
  const light = (hex: string) => {
    const [r, g, bl] = channels(hex).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [light(a), light(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

export interface Palette {
  dark: boolean;
  /** CSS custom properties, without the leading dashes. */
  vars: Record<string, string>;
  /** Strongest share of the download colour behind a calendar day, in percent. */
  heat: number;
}

/** As strong as before, unless the day number would become hard to read. */
function heat(vars: Record<string, string>): number {
  let max = 55;
  while (max > 8 && contrast(vars.ink, mix(vars.raised, vars.down, max / 100)) < 4.5) max--;
  return max;
}

const palette = (dark: boolean, vars: Record<string, string>): Palette => ({ dark, vars, heat: heat(vars) });

function dark(bg: string, down: string, up: string): Palette {
  const white = '#ffffff';
  const surface = mix(bg, white, 0.04);
  const raised = mix(bg, white, 0.08);
  const sky = mix(bg, down, 0.09);
  const hover = mix(surface, white, 0.04);
  const picked = mix(surface, down, 0.17);
  const ink = mix(white, bg, 0.07);
  // As quiet as it can be while still readable on every surface.
  let quiet = 0.35;
  const surfaces = [sky, bg, surface, raised, hover, picked];
  while (quiet > 0 && surfaces.some((s) => contrast(mix(ink, bg, quiet), s) < 5)) quiet -= 0.01;
  const lineStrong = mix(bg, white, 0.26);
  return palette(true, {
    sky,
    ground: bg,
    surface,
    raised,
    ink,
    'ink-2': mix(ink, bg, Math.max(0, quiet)),
    line: mix(bg, white, 0.12),
    'line-strong': lineStrong,
    hover,
    picked,
    down,
    up,
    button: ink,
    'on-button': bg,
    warn: '#fbb315',
    critical: '#e85a5b',
    track: mix(bg, down, 0.22),
    lift: `0 16px 40px rgb(0 0 0 / 0.55), 0 0 0 1px ${lineStrong}`,
  });
}

/** `bg` carries the tint; the traffic colours are darker than on a dark page. */
function light(bg: string, down: string, up: string): Palette {
  const white = '#ffffff';
  const surface = mix(bg, white, 0.75);
  const sky = mix(bg, down, 0.09);
  const hover = mix(bg, down, 0.05);
  const picked = mix(surface, down, 0.14);
  const ink = mix(down, '#000000', 0.78);
  let quiet = 0.4;
  const surfaces = [sky, bg, surface, hover, picked];
  while (quiet > 0 && surfaces.some((s) => contrast(mix(ink, bg, quiet), s) < 5)) quiet -= 0.01;
  return palette(false, {
    sky,
    ground: bg,
    surface,
    raised: white,
    ink,
    'ink-2': mix(ink, bg, Math.max(0, quiet)),
    line: mix(bg, ink, 0.09),
    'line-strong': mix(bg, ink, 0.24),
    hover,
    picked,
    down,
    up,
    button: ink,
    'on-button': white,
    warn: '#9a6200',
    critical: '#c42b2c',
    track: mix(bg, down, 0.18),
    lift: '0 12px 32px rgb(20 20 30 / 0.18), 0 2px 6px rgb(20 20 30 / 0.1)',
  });
}

export const PALETTES: Record<ThemeId, { light: Palette; dark: Palette }> = {
  default: {
    light: palette(false, {
      sky: '#dfe9f8',
      ground: '#f6f8fc',
      surface: '#ffffff',
      raised: '#ffffff',
      ink: '#14213a',
      'ink-2': '#53617b',
      line: '#dde4ef',
      'line-strong': '#bcc7d9',
      hover: '#edf2fa',
      picked: '#dfeafc',
      down: '#1f74e0',
      up: '#e0559a',
      button: '#14213a',
      'on-button': '#ffffff',
      warn: '#fbb315',
      critical: '#dc3c3d',
      track: '#d3e2f8',
      lift: '0 12px 32px rgb(20 33 58 / 0.18), 0 2px 6px rgb(20 33 58 / 0.1)',
    }),
    dark: palette(true, {
      sky: '#1a2a48',
      ground: '#0f1a2e',
      surface: '#14213a',
      raised: '#1d2d4b',
      ink: '#edf2fb',
      'ink-2': '#a3b1ca',
      line: '#25365a',
      'line-strong': '#435680',
      hover: '#1a2947',
      picked: '#213964',
      down: '#3d95f5',
      up: '#e8609f',
      button: '#edf2fb',
      'on-button': '#14213a',
      warn: '#fbb315',
      critical: '#dc3c3d',
      track: '#223d68',
      lift: '0 16px 40px rgb(3 8 20 / 0.55), 0 0 0 1px #2c4068',
    }),
  },
  midnight: { light: light('#f4f1fd', '#5b3fd9', '#0b7d73'), dark: dark('#0d0920', '#a08cff', '#3fd9c4') },
  ocean: { light: light('#eef8f9', '#067487', '#a85400'), dark: dark('#06232b', '#22b8cf', '#ffb454') },
  forest: { light: light('#f2f7ee', '#1b7440', '#845d00'), dark: dark('#101d16', '#4ccf7f', '#e0b44c') },
  sunset: { light: light('#fdf2ec', '#b93d18', '#7040c4'), dark: dark('#241521', '#ff7a59', '#b58cff') },
  mono: { light: light('#f5f5f5', '#242424', '#767676'), dark: dark('#161616', '#f0f0f0', '#8a8a8a') },
};
