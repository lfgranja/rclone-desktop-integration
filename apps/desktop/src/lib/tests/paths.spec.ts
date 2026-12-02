import { describe, expect, it } from 'vitest';
import { normalizePaths, parsePaths, pathsFromSearch } from '../paths';

describe('monitored path contract', () => {
  it('trims, drops empty values and deduplicates in order', () => {
    expect(parsePaths(' /a, /b ,, /a, /c ')).toEqual(['/a', '/b', '/c']);
    expect(parsePaths('')).toEqual([]);
    expect(parsePaths(null)).toEqual([]);
  });

  it('reads the paths parameter from a location search string', () => {
    expect(pathsFromSearch('?mock=1&paths=%2Fa%2C%2Fb')).toEqual(['/a', '/b']);
    expect(pathsFromSearch('?mock=1')).toEqual([]);
  });

  it('normalizes a chip list before it reaches the URL', () => {
    expect(normalizePaths(['/a', ' /b ', '/a', ''])).toEqual(['/a', '/b']);
  });
});
