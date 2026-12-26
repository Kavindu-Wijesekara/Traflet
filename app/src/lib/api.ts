import { invoke, isTauri } from '@tauri-apps/api/core';
import type { Api } from './types';

const tauri: Api = {
  getReport: (from, to, filter) => invoke('get_report', { from, to, filter }),
  getAppHistory: (name, from, to, filter) => invoke('get_app_history', { name, from, to, filter }),
  getAppDetails: (name, from, to, filter) => invoke('get_app_details', { name, from, to, filter }),
  getHourApps: (day, hour, filter) => invoke('get_hour_apps', { day, hour, filter }),
  getTicks: (since) => invoke('get_ticks', { since }),
  rename: (name, to) => invoke('rename_app', { name, to }),
  setKnown: (name, known) => invoke('set_known', { name, known }),
  setHidden: (name, hidden) => invoke('set_hidden', { name, hidden }),
  getNetworks: (from, to) => invoke('get_networks', { from, to }),
  getKnownNetworks: () => invoke('get_known_networks'),
  describe: (program, unit) => invoke('describe', { program, unit }),
  getLive: () => invoke('get_live'),
  getSettings: () => invoke('get_settings'),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  getPlans: () => invoke('get_plans'),
  exportCsv: (from, to, filter) => invoke('export_csv', { from, to, filter }),
  getIcon: (icon, dark) => invoke('get_icon', { icon, dark }),
};

// `npm run dev` in a plain browser gets made-up data. DEV is false in release
// builds, so the mock is not shipped.
export const api: Api = import.meta.env.DEV && !isTauri() ? (await import('./mock')).mock : tauri;
