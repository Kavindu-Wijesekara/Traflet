// Mirrors the output types of the traflet-core crate.
export type CollectorState = 'ok' | 'stopped' | 'never_ran' | 'error';
export interface DayTotal { day: string; rx: number; tx: number }
export interface HourTotal { hour: number; rx: number; tx: number }
export interface AppTotal { name: string; icon: string | null; rx: number; tx: number }
export interface Report {
  collector: CollectorState;
  error: string | null;
  from: string;
  to: string;
  rx: number;
  tx: number;
  days: DayTotal[];
  hours: HourTotal[];
  apps: AppTotal[];
}
export interface History { name: string; days: DayTotal[]; hours: HourTotal[] }
export interface NetworkTotal { label: string; rx: number; tx: number }
export interface Place { program: string; folder: string; unit: string; rx: number; tx: number }
export interface Details {
  networks: NetworkTotal[];
  hours: HourTotal[];
  places: Place[];
  first_day: string | null;
  last_day: string | null;
}
export interface Point { age_ms: number; down: number; up: number }
export interface AppSpeed { name: string; icon: string | null; down: number; up: number }
export interface Live { points: Point[]; apps: AppSpeed[] }
export interface Settings {
  limit_bytes: number | null;
  reset_day: number;
  /** Labels by connection name. */
  network_labels: Record<string, string>;
}
export interface Plan {
  limit_bytes: number | null;
  used: number;
  period_start: string;
  period_end: string;
  projected: number;
}
export interface Api {
  getReport(from: string, to: string, network: string | null): Promise<Report>;
  getAppHistory(name: string, from: string, to: string, network: string | null): Promise<History>;
  getAppDetails(name: string, from: string, to: string, network: string | null): Promise<Details>;
  getNetworks(from: string, to: string): Promise<NetworkTotal[]>;
  getKnownNetworks(): Promise<string[]>;
  describe(program: string, unit: string): Promise<string | null>;
  getLive(): Promise<Live | null>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  getPlan(): Promise<Plan>;
  exportCsv(from: string, to: string, network: string | null): Promise<string>;
  getIcon(icon: string, dark: boolean): Promise<string | null>;
}
