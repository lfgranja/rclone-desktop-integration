// Renders every self-contained HTML explainer in a media directory to PNG.
// Usage: node docs/media/render.mjs <media-dir> [node_modules-dir]
// The node_modules dir must contain playwright-core; in this repo that is
// apps/desktop/node_modules after `npm ci` (the Chromium binary comes from
// `npx playwright install chromium`). Deterministic by design: fixed 1400x900
// viewport, non-file requests aborted, overflow asserted, one fullPage
// screenshot per .html file.
import { createRequire } from 'node:module';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';

const require = createRequire(import.meta.url);
const mediaDir = process.argv[2];
const repoRoot = path.resolve(import.meta.dirname, '../..');
const modulesRoot = process.argv[3] ?? path.join(repoRoot, 'apps/desktop/node_modules');
if (!mediaDir) {
  console.error('usage: node docs/media/render.mjs <media-dir> [node_modules-dir]');
  process.exit(1);
}
const here = path.resolve(mediaDir);
if (!existsSync(here)) {
  console.error(`media directory not found: ${here}`);
  process.exit(1);
}
let chromium;
try {
  ({ chromium } = require(path.resolve(modulesRoot, 'playwright-core')));
} catch {
  console.error(`playwright-core not found under ${modulesRoot}; run npm ci in apps/desktop`);
  process.exit(1);
}

const pages = readdirSync(here)
  .filter((name) => name.endsWith('.html'))
  .sort();
if (pages.length === 0) {
  console.error(`no .html files in ${here}`);
  process.exit(1);
}

let exitCode = 0;
const browser = await chromium.launch({ headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  await page.route('**/*', (route) => {
    const url = route.request().url();
    if (url.startsWith('file://')) return route.continue();
    console.error(`blocked non-file request: ${url}`);
    return route.abort();
  });
  for (const name of pages) {
    const stem = name.slice(0, -'.html'.length);
    await page.goto('file://' + path.join(here, name));
    await page.waitForTimeout(150);
    const size = await page.evaluate(() => ({
      width: document.documentElement.scrollWidth,
      height: document.documentElement.scrollHeight,
    }));
    if (size.width > 1400 || size.height > 900) {
      console.error(`${stem}: content ${size.width}x${size.height} overflows 1400x900`);
      exitCode = 1;
      continue;
    }
    await page.screenshot({ path: path.join(here, `${stem}.png`), fullPage: true });
    console.log(`rendered ${stem}.png (${size.width}x${size.height})`);
  }
} finally {
  await browser.close();
}
process.exit(exitCode);
