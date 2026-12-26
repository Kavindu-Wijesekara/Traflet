// Plain sentences about the numbers on screen.
import { addDays, daysBetween, hourSpan, mediumDay, shortDay } from './dates';
import { bytes, percent } from './format';
import type { DayTotal, HourTotal, Plan, Report } from './types';

const total = (t: { rx: number; tx: number }) => t.rx + t.tx;

export function largest<T extends { rx: number; tx: number }>(items: T[]): T | null {
  const best = items.reduce<T | null>((a, b) => (a && total(a) >= total(b) ? a : b), null);
  return best && total(best) > 0 ? best : null;
}

/** When most of it happened. Empty when there is nothing to compare. */
export function peak(days: DayTotal[], hours: HourTotal[]): string {
  if (hours.filter((h) => total(h) > 0).length > 1) {
    const h = largest(hours)!;
    return `Busiest from ${hourSpan(h.hour)}, with ${bytes(total(h))}.`;
  }
  if (days.filter((d) => total(d) > 0).length > 1) {
    const d = largest(days)!;
    return `Busiest on ${mediumDay(d.day)}, with ${bytes(total(d))}.`;
  }
  return '';
}

export function topApp(report: Report): string {
  const top = report.apps[0];
  if (!top || report.apps.length < 2 || total(top) === 0) return '';
  return `${top.name} used ${percent(total(top), total(report))} of it.`;
}

export type PlanLevel = 'ok' | 'warn' | 'over';

export function forecast(plan: Plan, today: string): { level: PlanLevel; text: string; allowance: string } | null {
  const limit = plan.limit_bytes;
  if (!limit) return null;
  if (plan.used >= limit) {
    return {
      level: 'over',
      text: `Over the limit by ${bytes(plan.used - limit)}. Resets on ${shortDay(addDays(plan.period_end, 1))}.`,
      allowance: '',
    };
  }
  const daysLeft = Math.max(1, daysBetween(today, plan.period_end) + 1);
  const allowance = `${bytes((limit - plan.used) / daysLeft)} a day keeps you within it.`;
  if (plan.projected > limit) {
    const elapsed = daysBetween(plan.period_start, today) + 1;
    const crossing = addDays(plan.period_start, Math.ceil(limit / (plan.used / elapsed)) - 1);
    const when = crossing <= today ? 'today' : `around ${shortDay(crossing)}`;
    return { level: 'warn', text: `At this pace you will reach the limit ${when}.`, allowance };
  }
  return { level: 'ok', text: `On pace for ${bytes(plan.projected)} by ${shortDay(plan.period_end)}.`, allowance };
}
