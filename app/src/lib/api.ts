import { invoke, isTauri } from '@tauri-apps/api/core';
import type { Api } from './types';

const tauri: Api = {
  getReport: (from, to) => invoke('get_report', { from, to }),
  getAppHistory: (name, from, to) => invoke('get_app_history', { name, from, to }),
  getLive: () => invoke('get_live'),
  getSettings: () => invoke('get_settings'),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  getPlan: () => invoke('get_plan'),
  exportCsv: (from, to) => invoke('export_csv', { from, to }),
  getIcon: (icon, dark) => invoke('get_icon', { icon, dark }),
};

// `npm run dev` in a plain browser gets made-up data. DEV is false in release
// builds, so the mock is not shipped.
export const api: Api = import.meta.env.DEV && !isTauri() ? (await import('./mock')).mock : tauri;
