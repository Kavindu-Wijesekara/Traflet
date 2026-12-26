import { describe, expect, it } from 'vitest';
import { busiest, folderText, placeTitle } from './details';

const place = (program: string, unit = '') => ({ program, unit, folder: '', rx: 1, tx: 0 });

describe('app details wording', () => {
  it('names a place by its service, then its program', () => {
    expect(placeTitle(place('/usr/sbin/cupsd', 'cups.service'))).toBe('cups.service');
    expect(placeTitle(place('/usr/bin/node'))).toBe('node');
    expect(placeTitle(place(''))).toBe('Program not recorded');
  });

  it('shortens home folders and leaves out ones that say nothing', () => {
    expect(folderText('/home/sam/work/shop')).toBe('~/work/shop');
    expect(folderText('/srv/shop')).toBe('/srv/shop');
    expect(folderText('/home/sam')).toBe('');
    expect(folderText('/')).toBe('');
    expect(folderText('')).toBe('');
  });

  it('says which hour was busiest', () => {
    const hours = Array.from({ length: 24 }, (_, hour) => ({ hour, rx: hour === 23 ? 9 : 1, tx: 0 }));
    expect(busiest(hours)).toBe('Busiest from 23:00 to 00:00.');
    expect(busiest([])).toBe('');
  });
});
