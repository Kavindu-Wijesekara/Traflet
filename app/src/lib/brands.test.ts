import { describe, expect, it } from 'vitest';
import { brand } from './brands';

describe('brand', () => {
  it('knows tools by name, whatever the case or python version', () => {
    expect(brand('Node')?.color).toBe('#417e38');
    expect(brand('python3.11')?.color).toBe('#3776ab');
  });

  it('gives nothing for a name it does not know', () => {
    expect(brand('tabularis')).toBeNull();
    expect(brand('constructor')).toBeNull();
  });
});
