import { describe, expect, it } from 'vitest';

import { composite, contrastRatio, parseHex, relativeLuminance } from '../contrast';

describe('contrast math', () => {
  it('parses short and long hex forms', () => {
    expect(parseHex('#fff')).toEqual({ r: 255, g: 255, b: 255 });
    expect(parseHex('0b0f17')).toEqual({ r: 11, g: 15, b: 23 });
  });

  it('rejects non-hex input instead of guessing', () => {
    expect(() => parseHex('rgba(0, 0, 0, 0.5)')).toThrow(/not an sRGB hex color/);
    expect(() => parseHex('#12345')).toThrow(/not an sRGB hex color/);
  });

  it('spans the WCAG range from 1 to 21', () => {
    const black = parseHex('#000000');
    const white = parseHex('#ffffff');
    expect(relativeLuminance(black)).toBe(0);
    expect(relativeLuminance(white)).toBeCloseTo(1, 5);
    expect(contrastRatio(black, white)).toBeCloseTo(21, 5);
    expect(contrastRatio(white, white)).toBe(1);
  });

  it('is symmetric', () => {
    const brand = parseHex('#38bdf8');
    const panel = parseHex('#111827');
    expect(contrastRatio(brand, panel)).toBeCloseTo(contrastRatio(panel, brand), 10);
  });

  it('matches the canonical AA boundary of #767676 on white', () => {
    expect(contrastRatio(parseHex('#767676'), parseHex('#ffffff'))).toBeCloseTo(4.54, 1);
  });

  it('composites with alpha over an opaque backdrop', () => {
    expect(composite(parseHex('#ffffff'), 0.5, parseHex('#000000'))).toEqual({
      r: 128,
      g: 128,
      b: 128,
    });
    expect(composite(parseHex('#ffffff'), 0, parseHex('#123456'))).toEqual({
      r: 0x12,
      g: 0x34,
      b: 0x56,
    });
    expect(composite(parseHex('#ffffff'), 1, parseHex('#123456'))).toEqual({
      r: 255,
      g: 255,
      b: 255,
    });
  });
});
