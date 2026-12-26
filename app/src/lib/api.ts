import { invoke, isTauri } from '@tauri-apps/api/core';
import type { Api } from './types';

const tauri: Api = {
  getReport: (from, to, network) => invoke('get_report', { from, to, network }),
  getAppHistory: (name, from, to, network) => invoke('get_app_history', { name, from, to, network }),
  getAppDetails: (name, from, to, network) => invoke('get_app_details', { name, from, to, network }),
  getNetworks: (from, to) => invoke('get_networks', { from, to }),
  getKnownNetworks: () => invoke('get_known_networks'),
  describe: (program, unit) => invoke('describe', { program, unit }),
  getLive: () => invoke('get_live'),
  getSettings: () => invoke('get_settings'),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  getPlan: () => invoke('get_plan'),
  exportCsv: (from, to, network) => invoke('export_csv', { from, to, network }),
  getIcon: (icon, dark) => invoke('get_icon', { icon, dark }),
};

// `npm run dev` in a plain browser gets made-up data. DEV is false in release
// builds, so the mock is not shipped.
export const api: Api = import.meta.env.DEV && !isTauri() ? (await import('./mock')).mock : tauri;
