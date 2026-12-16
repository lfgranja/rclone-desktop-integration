import { describe, expect, it } from 'vitest';

import { cn } from './utils';

describe('cn', () => {
  it('joins plain classes', () => {
    expect(cn('px-2', 'py-1')).toBe('px-2 py-1');
  });

  it('ignores falsy and empty inputs', () => {
    expect(cn('base', false, null, undefined, '', 0)).toBe('base');
    expect(cn()).toBe('');
  });

  it('supports conditional object syntax', () => {
    expect(cn('base', { active: true, hidden: false })).toBe('base active');
  });

  it('resolves Tailwind conflicts in favor of the later class', () => {
    expect(cn('px-2 py-1', 'px-4')).toBe('py-1 px-4');
    expect(cn('text-left', 'text-center')).toBe('text-center');
    expect(cn('bg-panel', 'bg-elevated')).toBe('bg-elevated');
  });

  it('preserves non-conflicting utilities including arbitrary values', () => {
    expect(cn('min-w-0', 'text-[length:var(--ds-text-small)]', 'font-bold')).toBe(
      'min-w-0 text-[length:var(--ds-text-small)] font-bold',
    );
  });

  it('deduplicates repeated classes', () => {
    expect(cn('flex', 'flex')).toBe('flex');
  });
});
