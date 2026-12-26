import { prefs, type Prefs } from './prefs.svelte';
import { PALETTES } from './themes';

const query = matchMedia('(prefers-color-scheme: dark)');
/** What is on screen now. `name` changes whenever the colours do. */
export const theme = $state({ dark: false, name: '', heat: 55 });

function apply() {
  const dark = prefs.mode === 'system' ? query.matches : prefs.mode === 'dark';
  const palette = PALETTES[prefs.theme][dark ? 'dark' : 'light'];
  // Default while following the system is left to app.css.
  const builtIn = prefs.theme === 'default' && prefs.mode === 'system';
  const root = document.documentElement.style;
  for (const [name, value] of Object.entries(palette.vars)) {
    if (builtIn) root.removeProperty(`--${name}`);
    else root.setProperty(`--${name}`, value);
  }
  root.colorScheme = builtIn ? '' : dark ? 'dark' : 'light';
  theme.dark = dark;
  theme.heat = palette.heat;
  theme.name = `${prefs.theme} ${dark}`;
}

export function setPrefs(next: Partial<Prefs>) {
  Object.assign(prefs, next);
  apply();
}

apply();
query.addEventListener('change', apply);
