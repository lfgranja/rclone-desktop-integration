import { expect, test, type Page } from '@playwright/test';

import { composite, contrastRatio, parseHex, type Rgb } from '../../src/lib/design/contrast';

/**
 * Contrast audit of the design tokens as the browser resolves them, in both
 * themes. This is the measured half of the accessibility requirement: token
 * math is asserted in Vitest (`src/lib/design/tests/contrast.spec.ts`), and the
 * real values come from the running page here.
 */

const TOKENS = [
  '--ds-color-canvas',
  '--ds-color-panel',
  '--ds-color-elevated',
  '--ds-color-inner',
  '--ds-color-text',
  '--ds-color-text-secondary',
  '--ds-color-text-muted',
  '--ds-color-brand',
  '--ds-color-brand-ink',
  '--ds-color-accent',
  '--ds-color-accent-ink',
  '--ds-color-focus',
  '--ds-color-success',
  '--ds-color-warning',
  '--ds-color-danger',
  '--ds-color-info',
  '--ds-color-ai',
  '--ds-color-neutral',
] as const;

type TokenName = (typeof TOKENS)[number];

const SURFACES = [
  '--ds-color-canvas',
  '--ds-color-panel',
  '--ds-color-elevated',
  '--ds-color-inner',
] as const;

const TEXT_ROLES = [
  '--ds-color-text',
  '--ds-color-text-secondary',
  '--ds-color-text-muted',
] as const;

/** The tones the `[data-tone]` badge rules actually consume (components.css). */
const TONE_ROLES = [
  '--ds-color-success',
  '--ds-color-warning',
  '--ds-color-danger',
  '--ds-color-info',
  '--ds-color-brand',
  '--ds-color-accent',
  '--ds-color-ai',
  '--ds-color-neutral',
] as const;

function asRgb(value: string): Rgb {
  const rgb = /^rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/.exec(value);
  if (rgb) {
    const alpha = rgb[4] === undefined ? 1 : Number(rgb[4]);
    if (alpha !== 1) throw new Error(`transparent color is not auditable here: ${value}`);
    return { r: Number(rgb[1]), g: Number(rgb[2]), b: Number(rgb[3]) };
  }
  return parseHex(value);
}

async function readTokens(page: Page, theme: 'dark' | 'light'): Promise<Map<TokenName, string>> {
  await page.evaluate((next) => {
    if (next === 'light') document.documentElement.dataset.theme = 'light';
    else delete document.documentElement.dataset.theme;
  }, theme);
  const entries = await page.evaluate(
    (names) => {
      const style = getComputedStyle(document.documentElement);
      return names.map((name) => [name, style.getPropertyValue(name).trim()] as [string, string]);
    },
    [...TOKENS],
  );
  return new Map(entries as [TokenName, string][]);
}

function color(tokens: Map<TokenName, string>, name: TokenName): Rgb {
  const raw = tokens.get(name);
  if (!raw) throw new Error(`missing color token ${name}`);
  // Tokens audited here are concrete colors; an alias would fail loudly in
  // asRgb instead of being silently resolved against a partial map.
  return asRgb(raw);
}

function minimum(failures: string[], label: string, fg: Rgb, bg: Rgb, floor: number): void {
  const ratio = contrastRatio(fg, bg);
  if (ratio < floor) failures.push(`${label}: ${ratio.toFixed(2)}:1 < ${floor}:1`);
}

for (const theme of ['dark', 'light'] as const) {
  test.describe(`design token contrast (${theme}, WCAG 2.2 AA)`, () => {
    test.beforeEach(async ({ page }) => {
      await page.goto('/design-system');
    });

    test('text roles stay at 4.5:1 on every surface', async ({ page }) => {
      const tokens = await readTokens(page, theme);
      const failures: string[] = [];
      for (const role of TEXT_ROLES) {
        for (const surface of SURFACES) {
          minimum(failures, `${role} on ${surface}`, color(tokens, role), color(tokens, surface), 4.5);
        }
      }
      expect(failures).toEqual([]);
    });

    test('brand and accent stay legible as text and as UI', async ({ page }) => {
      const tokens = await readTokens(page, theme);
      const failures: string[] = [];
      for (const tone of ['--ds-color-brand', '--ds-color-accent'] as const) {
        minimum(failures, `${tone} text on canvas`, color(tokens, tone), color(tokens, '--ds-color-canvas'), 4.5);
        minimum(failures, `${tone} UI on panel`, color(tokens, tone), color(tokens, '--ds-color-panel'), 3);
      }
      expect(failures).toEqual([]);
    });

    test('ink stays legible on filled buttons', async ({ page }) => {
      const tokens = await readTokens(page, theme);
      const failures: string[] = [];
      minimum(failures, 'brand ink', color(tokens, '--ds-color-brand-ink'), color(tokens, '--ds-color-brand'), 4.5);
      minimum(failures, 'accent ink', color(tokens, '--ds-color-accent-ink'), color(tokens, '--ds-color-accent'), 4.5);
      expect(failures).toEqual([]);
    });

    test('the focus ring stays visible as a non-text indicator', async ({ page }) => {
      const tokens = await readTokens(page, theme);
      const failures: string[] = [];
      for (const surface of ['--ds-color-canvas', '--ds-color-panel'] as const) {
        minimum(failures, `focus on ${surface}`, color(tokens, '--ds-color-focus'), color(tokens, surface), 3);
      }
      expect(failures).toEqual([]);
    });

    test('state badges keep AA text and a visible tone indicator', async ({ page }) => {
      const tokens = await readTokens(page, theme);
      const text = color(tokens, '--ds-color-text');
      const failures: string[] = [];
      for (const role of TONE_ROLES) {
        const tone = color(tokens, role);
        for (const surface of SURFACES) {
          // components.css badge: 12% tone background, text = 70% tone + 30% text.
          const tinted = composite(tone, 0.12, color(tokens, surface));
          const badgeText = composite(tone, 0.7, text);
          minimum(failures, `${role} badge text on ${surface}`, badgeText, tinted, 4.5);
          // StatusTile glyph and spectrum dot: tone as a non-text indicator.
          minimum(failures, `${role} tone indicator on ${surface}`, tone, tinted, 3);
        }
      }
      expect(failures).toEqual([]);
    });
  });
}
