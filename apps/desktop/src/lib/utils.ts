import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/**
 * Composes class names with Tailwind-aware conflict resolution — the
 * `cn()` prescribed by the constitution (`$lib/utils`), wired in cycle
 * 192 to close its share of ADR 0007 debt 4.
 *
 * Semantics: falsy/`null`/`undefined` inputs are ignored (clsx), and
 * when two utilities set the same property the later one wins while
 * non-conflicting classes are preserved (tailwind-merge). Prefer this
 * over template-literal joins at the first genuinely conditional class
 * composition; existing static class strings stay as-is.
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
