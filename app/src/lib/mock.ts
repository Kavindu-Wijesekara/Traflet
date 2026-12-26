// Made-up data for running the page in a plain browser. Not in release builds.
// ?state=empty | stopped | error | first-day   ?limit=60 (GB) | none
import { addDays, daysBetween, iso } from './dates';
import type { Api, AppTotal, DayTotal, Filter, HourTotal, Live, Plan, Report, Settings, Tick } from './types';

const query = new URLSearchParams(location.search);
const state = query.get('state');
const limit = query.get('limit') ?? '120';
const today = () => iso(new Date());

// Name, tile colour (null: no icon found), GB on a normal day, upload share, hours of use.
const APPS: [string, string | null, number, number, [number, number]][] = [
  ['Helium', '#3b6fe0', 1.45, 0.06, [8, 24]],
  ['Steam', '#22344f', 0.9, 0.01, [18, 24]],
  ['Google Chrome', '#e0a32e', 0.62, 0.09, [9, 19]],
  ['Spotify', '#23a455', 0.21, 0.02, [9, 23]],
  ['Visual Studio Code', '#2b87d1', 0.12, 0.15, [9, 19]],
  ['Slack', '#7d3c86', 0.09, 0.31, [9, 18]],
  ['KDE Connect', '#4a8fd6', 0.05, 0.7, [10, 22]],
  ['Nextcloud', '#1b74b8', 0.11, 0.82, [0, 24]],
  ['System updates', null, 0.16, 0.01, [10, 12]],
  ['claude', null, 0.04, 0.35, [9, 23]],
  ['Thunderbird', '#335fb5', 0.018, 0.12, [8, 20]],
  ['git', null, 0.011, 0.24, [10, 18]],
  ['Tabularis', '#c65b3c', 0.004, 0.2, [11, 16]],
  ['npm', null, 0.03, 0.01, [10, 17]],
  ['Other system traffic', null, 0.006, 0.44, [0, 24]],
];

function random(seed: string): number {
  let h = 2166136261;
  for (const c of seed) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  h = Math.imul(h ^ (h >>> 15), 2246822507);
  h = Math.imul(h ^ (h >>> 13), 3266489909);
  return ((h ^ (h >>> 16)) >>> 0) / 2 ** 32;
}

function hourUse(app: (typeof APPS)[number], day: string, hour: number): { rx: number; tx: number } {
  const [name, , gb, up, [start, end]] = app;
  const now = new Date();
  const zero = { rx: 0, tx: 0 };
  if (state === 'empty' || state === 'error') return zero;
  if (day > today() || (day === today() && hour > now.getHours())) return zero;
  if (state === 'first-day' && (day < today() || hour < now.getHours() - 1)) return zero;
  if (hour < start || hour >= end) return zero;
  const dayFactor = 0.25 + 1.9 * random(name + day) ** 2;
  const part = day === today() && hour === now.getHours() ? now.getMinutes() / 60 : 1;
  const total = ((gb * 1e9 * dayFactor) / (end - start)) * 2 * random(name + day + hour) * part;
  return { rx: Math.round(total * (1 - up)), tx: Math.round(total * up) };
}

function appDay(app: (typeof APPS)[number], day: string) {
  let rx = 0;
  let tx = 0;
  for (let h = 0; h < 24; h++) {
    const u = hourUse(app, day, h);
    rx += u.rx;
    tx += u.tx;
  }
  return { rx, tx };
}

const sum = (items: { rx: number; tx: number }[]) =>
  items.reduce((a, b) => ({ rx: a.rx + b.rx, tx: a.tx + b.tx }), { rx: 0, tx: 0 });

function span(from: string, to: string) {
  return Array.from({ length: daysBetween(from, to) + 1 }, (_, i) => addDays(from, i));
}

function history(apps: typeof APPS, from: string, to: string): { days: DayTotal[]; hours: HourTotal[] } {
  const days = span(from, to).map((day) => ({ day, ...sum(apps.map((a) => appDay(a, day))) }));
  // Like the real thing, hourly detail is missing for older days.
  const detailed = from === to && daysBetween(from, today()) < 10 && sum(days).rx > 0;
  const hours = detailed
    ? Array.from({ length: 24 }, (_, hour) => ({ hour, ...sum(apps.map((a) => hourUse(a, from, hour))) }))
    : [];
  return { days, hours };
}

function report(from: string, to: string): Report {
  const { days, hours } = history(APPS, from, to);
  const apps: AppTotal[] = APPS.map((a) => ({
    fresh: a[0] === 'npm' && !settings.known.includes(a[0]),
    hidden: settings.hidden.includes(a[0]),
    name: settings.aliases[a[0]] ?? a[0],
    icon: a[1],
    ...sum(span(from, to).map((d) => appDay(a, d))),
  }))
    .filter((a) => a.rx + a.tx > 0)
    .sort((a, b) => b.rx + b.tx - a.rx - a.tx);
  return {
    collector: state === 'empty' ? 'never_ran' : state === 'stopped' ? 'stopped' : state === 'error' ? 'error' : 'ok',
    error: state === 'error' ? 'database disk image is malformed' : null,
    from, to, ...sum(days), days, hours, apps,
  };
}

function speedAt(tick: number): { down: number; up: number } {
  const t = tick * 2;
  const wave = (period: number, phase: number) => Math.max(0, Math.sin((t / period) * 2 * Math.PI + phase));
  const burst = wave(97, 1) ** 6 * 6.4e6 + wave(41, 2.2) ** 10 * 3.1e6 + wave(173, 4) ** 3 * 2.2e6;
  const noise = random(`d${tick}`);
  return {
    down: burst * (0.72 + 0.5 * noise) + 9e4 * noise + 2.4e4,
    up: wave(83, 3) ** 8 * 1.3e6 * (0.6 + 0.6 * random(`u${tick}`)) + burst * 0.03 + 1.6e4 * noise,
  };
}

function live(): Live | null {
  if (state === 'empty' || state === 'stopped') return null;
  const now = Date.now();
  const last = Math.floor(now / 2000);
  const points = Array.from({ length: 150 }, (_, i) => {
    const tick = last - 149 + i;
    return { age_ms: now - tick * 2000, ...speedAt(tick) };
  });
  const { down, up } = points[149];
  const share = [0.71, 0.2, 0.06, 0.03];
  return {
    points,
    apps: ['Helium', 'Spotify', 'Nextcloud', 'claude'].map((name, i) => ({
      name,
      icon: APPS.find((a) => a[0] === name)![1],
      down: down * share[i],
      up: up * share[(i + 2) % 4],
    })),
  };
}

let settings: Settings = { limit_bytes: limit === 'none' ? null : Number(limit) * 1e9, reset_day: 1, network_labels: {}, limits: { Home: 40e9 }, aliases: {}, known: [], hidden: [] };

// Made-up share of the traffic on each network.
const SHARES: Record<string, number> = { Office: 0.7, Home: 0.3 };
const scaled = <T extends { rx: number; tx: number }>(items: T[], by: number): T[] =>
  items.map((i) => ({ ...i, rx: Math.round(i.rx * by), tx: Math.round(i.tx * by) }));

function share(filter: Filter): number {
  const network = filter.network ? (SHARES[filter.network] ?? 0) : 1;
  return network * (filter.traffic === 'local' ? 0.2 : filter.traffic === 'internet' ? 0.8 : 1);
}

function ticks(since: number): Tick[] {
  if (state === 'empty' || state === 'stopped') return [];
  const last = Math.floor(Date.now() / 2000);
  const shares = [0.71, 0.2, 0.06, 0.03];
  return Array.from({ length: 150 }, (_, i) => last - 149 + i)
    .filter((tick) => tick * 2000 > since)
    .map((tick) => {
      const { down, up } = speedAt(tick);
      const apps = ['Helium', 'Spotify', 'Nextcloud', 'claude'].map((name, i) => ({
        name,
        icon: APPS.find((a) => a[0] === name)![1],
        rx: Math.round(down * 2 * shares[(i + (tick % 40 > 30 ? 1 : 0)) % 4]),
        tx: Math.round(up * 2 * shares[(i + 2) % 4]),
      }));
      return { at_ms: tick * 2000, dur_ms: 2000, ...sum(apps), apps };
    });
}

const scaledPlan = (p: Plan, by: number): Plan[] => [{ ...p, used: Math.round(p.used * by), projected: Math.round(p.projected * by) }];

function plan(): Plan {
  const now = today();
  let start = `${now.slice(0, 8)}${String(settings.reset_day).padStart(2, '0')}`;
  const shift = (day: string, by: number) => {
    const [y, m, d] = day.split('-').map(Number);
    return iso(new Date(y, m - 1 + by, d, 12));
  };
  if (start > now) start = shift(start, -1);
  const end = addDays(shift(start, 1), -1);
  const used = report(start, now);
  const total = used.rx + used.tx;
  return {
    network: null,
    limit_bytes: settings.limit_bytes,
    used: total,
    period_start: start,
    period_end: end,
    projected: Math.round((total / (daysBetween(start, now) + 1)) * (daysBetween(start, end) + 1)),
  };
}

const later = <T>(value: T, ms = 30) => new Promise<T>((done) => setTimeout(() => done(value), ms));

export const mock: Api = {
  getReport: (from, to, filter) => {
    const r = report(from, to);
    const by = share(filter);
    if (by === 1) return later(r);
    const [total] = scaled([r], by);
    return later({ ...total, days: scaled(r.days, by), hours: scaled(r.hours, by), apps: scaled(r.apps, by) });
  },
  getAppHistory: (name, from, to, filter) => {
    const h = history(APPS.filter((a) => a[0] === name), from, to);
    const by = share(filter);
    return later({ name, days: scaled(h.days, by), hours: scaled(h.hours, by) });
  },
  getAppDetails: (name, from, to, filter) => {
    const h = history(APPS.filter((a) => a[0] === name), from, to);
    const total = sum(h.days);
    const networks = Object.entries(SHARES)
      .filter(([label]) => !filter.network || label === filter.network)
      .map(([label, by]) => scaled([{ label, ...total }], by)[0]);
    const place = (program: string, folder: string, unit: string, by: number) =>
      scaled([{ program, folder, unit, ...total }], by)[0];
    return later({
      networks,
      hours: h.hours,
      places:
        name === 'Other system traffic'
          ? [place('/usr/sbin/cupsd', '/', 'cups.service', 0.8), place('', '', 'run-r41.service', 0.2)]
          : [
              place('/home/sam/.local/share/mise/installs/node/24.13.0/bin/node', '/home/sam/work/shop-api', '', 0.75),
              place('/usr/bin/curl', '/home/sam', '', 0.25),
            ],
      first_day: addDays(today(), -12),
      last_day: today(),
      renamed_from: Object.keys(settings.aliases).filter((old) => settings.aliases[old] === name),
      fresh: name === 'npm' && !settings.known.includes(name),
      hidden: settings.hidden.includes(name),
    });
  },
  getHourApps: (day, hour, filter) =>
    later(
      scaled(
        APPS.map((a) => ({ name: a[0], icon: a[1], fresh: false, hidden: false, ...hourUse(a, day, hour) }))
          .filter((a) => a.rx + a.tx > 0)
          .sort((a, b) => b.rx + b.tx - a.rx - a.tx),
        share(filter),
      ),
    ),
  getTicks: (since) => later(ticks(since), 5),
  rename: async (name, to) => {
    for (const old of Object.keys(settings.aliases)) if (settings.aliases[old] === name) delete settings.aliases[old];
    if (to) settings.aliases[name] = to;
  },
  setKnown: async (name, known) => {
    settings.known = known ? [...settings.known, name] : settings.known.filter((n) => n !== name);
  },
  setHidden: async (name, hidden) => {
    settings.hidden = hidden ? [...settings.hidden, name] : settings.hidden.filter((n) => n !== name);
  },
  getNetworks: (from, to) => {
    const total = sum(history(APPS, from, to).days);
    return later(Object.entries(SHARES).map(([label, by]) => scaled([{ label, ...total }], by)[0]));
  },
  getKnownNetworks: () => later(['Adventa WLAN', 'Home WiFi', 'Wired connection 1']),
  describe: (program, unit) =>
    later(unit === 'cups.service' ? 'CUPS Scheduler' : program.endsWith('curl') ? 'Utility for getting files from remote servers' : null),
  getLive: () => later(live(), 5),
  getSettings: () => later({ ...settings }),
  saveSettings: async (s) => {
    settings = { ...s };
  },
  getPlans: () => {
    const all = plan();
    const each = Object.entries(settings.limits).map(([network, limit_bytes]) => {
      const [p] = scaledPlan(all, SHARES[network] ?? 0);
      return { ...p, network, limit_bytes };
    });
    return later([...(all.limit_bytes || !each.length ? [all] : []), ...each]);
  },
  exportCsv: (from, to) => later(`~/Downloads/traflet-${from}-to-${to}.csv`, 200),
  getIcon: (color) =>
    later(
      `data:image/svg+xml,${encodeURIComponent(
        `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect x="2" y="2" width="28" height="28" rx="7" fill="${color}"/><path d="M9 21c4-10 10-10 14-10M9 14c5 0 9 3 10 9" stroke="#fff" stroke-width="2.6" fill="none" stroke-linecap="round"/></svg>`,
      )}`,
    ),
};
