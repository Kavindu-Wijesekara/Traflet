/** Icons for tools that have no app entry, from Simple Icons (CC0). They are
 * bundled, so nothing is fetched while the app runs. */
const files = import.meta.glob('../assets/brands/*.svg', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;

export type Brand = { url: string; color: string };

/** Shown name (lower case) to icon file and tile colour. */
const NAMES: Record<string, [file: string, color: string]> = {
  node: ['nodedotjs', '#417e38'],
  'next-server': ['nodedotjs', '#417e38'],
  bun: ['bun', '#14151a'],
  npm: ['npm', '#cb3837'],
  npx: ['npm', '#cb3837'],
  pnpm: ['pnpm', '#b35c00'],
  yarn: ['yarn', '#2c8ebb'],
  deno: ['deno', '#14151a'],
  python: ['python', '#3776ab'],
  cargo: ['rust', '#14151a'],
  rustup: ['rust', '#14151a'],
  git: ['git', '#f05032'],
  'git-remote-http': ['git', '#f05032'],
  curl: ['curl', '#073551'],
  claude: ['claude', '#d97757'],
  cloudflared: ['cloudflare', '#f38020'],
  'warp-svc': ['cloudflare', '#f38020'],
  containers: ['podman', '#892ca0'],
  podman: ['podman', '#892ca0'],
  docker: ['docker', '#2496ed'],
  blender: ['blender', '#c2680a'],
  brave: ['brave', '#fb542b'],
  chrome: ['googlechrome', '#4285f4'],
  firefox: ['firefoxbrowser', '#e66000'],
  'warp-terminal': ['warp', '#14151a'],
  spotify: ['spotify', '#1aa34a'],
  discord: ['discord', '#5865f2'],
  steam: ['steam', '#1b2838'],
};

export function brand(name: string): Brand | null {
  const key = name.toLowerCase().replace(/^python[\d.]+$/, 'python');
  const found = Object.hasOwn(NAMES, key) ? NAMES[key] : null;
  const url = found && files[`../assets/brands/${found[0]}.svg`];
  return url ? { url, color: found[1] } : null;
}
