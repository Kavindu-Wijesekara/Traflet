// Display choices, kept in the webview. The service and its settings do not
// know about them.
import { MODES, THEMES, type ModeId, type ThemeId } from './themes';

export interface Prefs {
  mode: ModeId;
  theme: ThemeId;
  /** KiB and MiB (1024) instead of KB and MB (1000). */
  binary: boolean;
  hideGraph: boolean;
}

const KEY = 'traflet.appearance';
export const DEFAULTS: Readonly<Prefs> = { mode: 'system', theme: 'default', binary: false, hideGraph: false };

export function parsePrefs(text: string | null): Prefs {
  let saved: Partial<Record<keyof Prefs, unknown>> = {};
  try {
    saved = JSON.parse(text ?? '{}') ?? {};
  } catch {
    // Unreadable: start from the defaults.
  }
  // The earlier version kept one value, `theme`, for both. Its colour themes
  // were all dark.
  const theme = THEMES.find((t) => t.id === saved.theme)?.id;
  const single = saved.mode === undefined;
  const mode = single ? (theme ? 'dark' : saved.theme) : saved.mode;
  return {
    mode: MODES.find((m) => m.id === mode)?.id ?? DEFAULTS.mode,
    theme: theme ?? DEFAULTS.theme,
    binary: saved.binary === true,
    hideGraph: saved.hideGraph === true,
  };
}

function stored(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}

export const prefs = $state<Prefs>(parsePrefs(stored()));

export function keepPrefs() {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    // Storage refused: the choice lasts until the window closes.
  }
}
