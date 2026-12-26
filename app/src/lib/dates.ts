// Days are local calendar days, written YYYY-MM-DD.
export type Range =
  | { kind: 'today' | 'yesterday' | 'week' | 'month' }
  | { kind: 'day'; day: string };

const pad = (n: number) => String(n).padStart(2, '0');

export const iso = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;

/** Noon, so that daylight saving changes cannot move it to another day. */
export function parse(day: string): Date {
  const [y, m, d] = day.split('-').map(Number);
  return new Date(y, m - 1, d, 12);
}

export function addDays(day: string, n: number): string {
  const d = parse(day);
  d.setDate(d.getDate() + n);
  return iso(d);
}

export const daysBetween = (from: string, to: string) =>
  Math.round((parse(to).getTime() - parse(from).getTime()) / 86_400_000);

export function resolve(range: Range, today: string): { from: string; to: string } {
  switch (range.kind) {
    case 'today': return { from: today, to: today };
    case 'yesterday': return { from: addDays(today, -1), to: addDays(today, -1) };
    case 'week': return { from: addDays(today, -6), to: today };
    case 'month': return { from: addDays(today, -29), to: today };
    case 'day': return { from: range.day, to: range.day };
  }
}

/** The range that shows one day, named when it has a name. */
export function dayRange(day: string, today: string): Range {
  if (day === today) return { kind: 'today' };
  if (day === addDays(today, -1)) return { kind: 'yesterday' };
  return { kind: 'day', day };
}

const show = (day: string, options: Intl.DateTimeFormatOptions) =>
  new Intl.DateTimeFormat('en-GB', options).format(parse(day));

export const shortDay = (day: string) => show(day, { day: 'numeric', month: 'short' });
export const weekday = (day: string) => show(day, { weekday: 'short' });
export const longDay = (day: string) => show(day, { weekday: 'long', day: 'numeric', month: 'long' });
export const mediumDay = (day: string) => show(day, { weekday: 'short', day: 'numeric', month: 'short' }).replace(',', '');
export const monthName = (day: string) => show(day, { month: 'long', year: 'numeric' });

export const hourLabel = (hour: number) => `${pad(hour)}:00`;
export const hourSpan = (hour: number) => `${hourLabel(hour)} to ${hourLabel((hour + 1) % 24)}`;

/** Monday-first weeks covering a month; null pads the first and last week. */
export function monthGrid(day: string): (string | null)[] {
  const first = `${day.slice(0, 8)}01`;
  const lead = (parse(first).getDay() + 6) % 7;
  const cells: (string | null)[] = Array(lead).fill(null);
  for (let d = first; d.slice(0, 7) === first.slice(0, 7); d = addDays(d, 1)) cells.push(d);
  while (cells.length % 7) cells.push(null);
  return cells;
}
