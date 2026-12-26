import type { HourTotal, Place } from './types';

export function placeTitle(place: Place): string {
  return place.unit || place.program.split('/').pop() || 'Program not recorded';
}

/** The folder worth showing. A home folder or "/" says nothing about a project. */
export function folderText(folder: string): string {
  const short = folder.replace(/^\/home\/[^/]+/, '~');
  return short === '~' || short === '/' ? '' : short;
}

export function busiest(hours: HourTotal[]): string {
  if (!hours.length) return '';
  const top = hours.reduce((a, b) => (b.rx + b.tx > a.rx + a.tx ? b : a));
  const at = (hour: number) => `${String(hour % 24).padStart(2, '0')}:00`;
  return `Busiest from ${at(top.hour)} to ${at(top.hour + 1)}.`;
}
