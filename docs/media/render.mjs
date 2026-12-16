// Renders every self-contained HTML explainer in a media directory to PNG.
// Usage: node docs/media/render.mjs <media-dir> [node_modules-dir]
// The node_modules dir must contain playwright-core; in this repo that is
// apps/desktop/node_modules after `npm ci`. Deterministic by design: fixed
// 1400x900 viewport, no network, one fullPage screenshot per .html file.
import { createRequire } from 'node:module';
import { readdirSync } from 'node:fs';
import path from 'node:path';

const require = createRequire(import.meta.url);
const mediaDir = process.argv[2];
const modulesRoot = process.argv[3] ?? 'apps/desktop/node_modules';
if (!mediaDir) {
  console.error('usage: node docs/media/render.mjs <media-dir> [node_modules-dir]');
  process.exit(1);
}
const { chromium } = require(path.resolve(modulesRoot, 'playwright-core'));

const here = path.resolve(mediaDir);
const pages = readdirSync(here)
  .filter((name) => name.endsWith('.html'))
  .sort();
if (pages.length === 0) {
  console.error(`no .html files in ${here}`);
  process.exit(1);
}

const browser = await chromium.launch({ headless: true });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
for (const name of pages) {
  const stem = name.slice(0, -'.html'.length);
  await page.goto('file://' + path.join(here, name));
  await page.waitForTimeout(150);
  await page.screenshot({ path: path.join(here, `${stem}.png`), fullPage: true });
  console.log(`rendered ${stem}.png`);
}
await browser.close();
