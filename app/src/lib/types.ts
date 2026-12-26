// Mirrors the output types of the traflet-core crate.
export type CollectorState = 'ok' | 'stopped' | 'never_ran' | 'error';
export interface DayTotal { day: string; rx: number; tx: number }
export interface HourTotal { hour: number; rx: number; tx: number }
export interface AppTotal {
  name: string;
  icon: string | null;
  rx: number;
  tx: number;
  /** First seen recently and not yet marked as known. */
  fresh: boolean;
  hidden: boolean;
}
export type Traffic = 'all' | 'internet' | 'local';
export interface Filter { network: string | null; traffic: Traffic }
export interface TickApp { name: string; icon: string | null; rx: number; tx: number }
export interface Tick { at_ms: number; dur_ms: number; rx: number; tx: number; apps: TickApp[] }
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
  renamed_from: string[];
  fresh: boolean;
  hidden: boolean;
}
export interface Point { age_ms: number; down: number; up: number }
export interface AppSpeed { name: string; icon: string | null; down: number; up: number }
export interface Live { points: Point[]; apps: AppSpeed[] }
export interface Settings {
  limit_bytes: number | null;
  /** Limits for single networks, by label. */
  limits: Record<string, number>;
  reset_day: number;
  /** Labels by connection name. */
  network_labels: Record<string, string>;
  aliases: Record<string, string>;
  known: string[];
  hidden: string[];
}
export interface Plan {
  /** The network the limit is for; null counts every network. */
  network: string | null;
  limit_bytes: number | null;
  used: number;
  period_start: string;
  period_end: string;
  projected: number;
}
export interface Api {
  getReport(from: string, to: string, filter: Filter): Promise<Report>;
  getAppHistory(name: string, from: string, to: string, filter: Filter): Promise<History>;
  getAppDetails(name: string, from: string, to: string, filter: Filter): Promise<Details>;
  getHourApps(day: string, hour: number, filter: Filter): Promise<AppTotal[]>;
  getTicks(since: number): Promise<Tick[]>;
  rename(name: string, to: string): Promise<void>;
  setKnown(name: string, known: boolean): Promise<void>;
  setHidden(name: string, hidden: boolean): Promise<void>;
  getNetworks(from: string, to: string): Promise<NetworkTotal[]>;
  getKnownNetworks(): Promise<string[]>;
  describe(program: string, unit: string): Promise<string | null>;
  getLive(): Promise<Live | null>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  getPlans(): Promise<Plan[]>;
  exportCsv(from: string, to: string, filter: Filter): Promise<string>;
  getIcon(icon: string, dark: boolean): Promise<string | null>;
}
