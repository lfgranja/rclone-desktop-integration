/**
 * WCAG 2.x sRGB contrast helpers.
 *
 * Pure math over 8-bit sRGB colors: no DOM, no CSS parsing. The Playwright
 * contrast audit feeds these functions the browser's computed tokens so the
 * design system's contrast claims are measured, not inferred.
 */
export interface Rgb {
  readonly r: number;
  readonly g: number;
  readonly b: number;
}

const HEX = /^[0-9a-f]{6}$/i;

/** Parses `rgb`/`rrggbb`, with or without `#`, into 8-bit channels. */
export function parseHex(value: string): Rgb {
  const hex = value.trim().replace(/^#/, '');
  const expanded = hex.length === 3 ? [...hex].map((part) => part.repeat(2)).join('') : hex;
  if (!HEX.test(expanded)) throw new Error(`not an sRGB hex color: ${value}`);
  return {
    r: Number.parseInt(expanded.slice(0, 2), 16),
    g: Number.parseInt(expanded.slice(2, 4), 16),
    b: Number.parseInt(expanded.slice(4, 6), 16),
  };
}

function channel(value: number): number {
  const srgb = value / 255;
  return srgb <= 0.03928 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
}

/** WCAG relative luminance of an sRGB color. */
export function relativeLuminance(color: Rgb): number {
  return 0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b);
}

/** WCAG contrast ratio (1..21), symmetric in its arguments. */
export function contrastRatio(a: Rgb, b: Rgb): number {
  const first = relativeLuminance(a);
  const second = relativeLuminance(b);
  const [high, low] = first >= second ? [first, second] : [second, first];
  return (high + 0.05) / (low + 0.05);
}

/** Source-over composite of `foreground` at `alpha` on an opaque background. */
export function composite(foreground: Rgb, alpha: number, background: Rgb): Rgb {
  const blend = (front: number, back: number): number =>
    Math.round(front * alpha + back * (1 - alpha));
  return {
    r: blend(foreground.r, background.r),
    g: blend(foreground.g, background.g),
    b: blend(foreground.b, background.b),
  };
}
