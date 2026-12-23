// Accessibility-tree inventory for rclone-desktop-integration frontend.
// Read-only: navigates mock-mode routes on the dev server, writes snapshots + JSON under /tmp/opencode/a11y/.
// Waits for hydration before capturing (cold Vite can take ~8 s to compile the module graph).
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const APP_DIR = '/home/luis/development/MDMV/projetos/rclone-desktop-integration/apps/desktop';
const OUT_DIR = '/tmp/opencode/a11y';
const require = createRequire(path.join(APP_DIR, 'package.json'));
const { chromium } = require('playwright');

const BASE = 'http://127.0.0.1:4174';
const ROUTES = [
  { name: 'home', url: `${BASE}/?mock=1`, hydratedBy: 'statusPanel' },
  { name: 'design-system', url: `${BASE}/design-system?mock=1`, hydratedBy: 'themeToggle' },
  { name: 'setup', url: `${BASE}/?mock=1&setup=1`, hydratedBy: 'setupPanel' },
];

// --- helpers injected into the page -----------------------------------------
// Rough accname approximation (aria-labelledby > aria-label > label/value/text/alt > title > placeholder).
const NAME_FN = `
function accName(el) {
  if (!el) return '';
  const byIds = el.getAttribute && el.getAttribute('aria-labelledby');
  if (byIds) {
    const t = byIds.split(/\\s+/).map(id => document.getElementById(id)).filter(Boolean)
      .map(n => (n.textContent || '').trim()).join(' ').trim();
    if (t) return t;
  }
  const aria = el.getAttribute && el.getAttribute('aria-label');
  if (aria && aria.trim()) return aria.trim();
  if (el.tagName === 'INPUT' && ['submit','button','reset'].includes((el.type||'').toLowerCase()))
    return (el.value || '').trim();
  if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT') {
    const lbl = el.labels && el.labels[0];
    if (lbl) { const t = (lbl.textContent || '').trim(); if (t) return t; }
    if (el.getAttribute('alt')) return el.getAttribute('alt').trim();
    if (el.getAttribute('title')) return el.getAttribute('title').trim();
    if (el.getAttribute('placeholder')) return el.getAttribute('placeholder').trim();
    return '';
  }
  const txt = (el.textContent || '').replace(/\\s+/g, ' ').trim();
  if (txt) return txt;
  const img = el.querySelector && el.querySelector('img[alt]');
  if (img) return (img.getAttribute('alt') || '').trim();
  const svgTitle = el.querySelector && el.querySelector('svg title');
  if (svgTitle) return (svgTitle.textContent || '').trim();
  if (el.getAttribute && el.getAttribute('title')) return el.getAttribute('title').trim();
  return '';
}
function roleOf(el) {
  if (!el) return 'none';
  const explicit = el.getAttribute && el.getAttribute('role');
  if (explicit) return explicit.split(/\\s+/)[0];
  const tag = el.tagName;
  if (tag === 'A') return el.hasAttribute('href') ? 'link' : 'generic';
  if (tag === 'BUTTON') return 'button';
  if (tag === 'INPUT') {
    const t = (el.type || 'text').toLowerCase();
    if (t === 'checkbox') return 'checkbox';
    if (t === 'radio') return 'radio';
    if (t === 'range') return 'slider';
    if (t === 'number') return 'spinbutton';
    if (t === 'search') return 'searchbox';
    if (['submit','button','reset'].includes(t)) return 'button';
    return 'textbox';
  }
  if (tag === 'TEXTAREA') return 'textbox';
  if (tag === 'SELECT') return 'combobox';
  if (tag === 'SUMMARY') return 'button';
  if (tag === 'BODY') return 'document';
  return 'generic';
}
function visible(el) {
  const r = el.getClientRects();
  if (!r.length) return false;
  const s = getComputedStyle(el);
  return s.visibility !== 'hidden' && s.display !== 'none' && s.opacity !== '0';
}
window.__a11y = { accName, roleOf, visible };
`;

const INTERACTIVE_SELECTOR = [
  'a[href]', 'button', 'input:not([type=hidden])', 'select', 'textarea', 'summary',
  '[role=button]', '[role=link]', '[role=checkbox]', '[role=switch]', '[role=tab]',
  '[role=menuitem]', '[role=menuitemcheckbox]', '[role=menuitemradio]', '[role=combobox]',
  '[role=textbox]', '[role=searchbox]', '[role=radio]', '[role=slider]', '[role=spinbutton]',
  '[role=option]', '[role=treeitem]', '[contenteditable=true]',
].join(',');

async function waitForHydration(page, route) {
  if (route.hydratedBy === 'statusPanel') {
    await page.waitForFunction(() => Boolean(window.__statusPanel), null, { timeout: 60000 });
  } else if (route.hydratedBy === 'setupPanel') {
    await page.waitForFunction(() => Boolean(window.__setupPanel), null, { timeout: 60000 });
  } else {
    // No mock global on this route; Svelte 5 dev mode sets window.__svelte once the client boots.
    await page.waitForFunction(() => Boolean(window.__svelte) || Boolean(window.__sveltekit_dev), null, { timeout: 60000 });
    await page.waitForLoadState('networkidle', { timeout: 60000 });
  }
  await page.waitForTimeout(1200); // let the first mock poll and 2 s refresh settle
}

async function collect(page) {
  return page.evaluate((sel) => {
    const { accName, roleOf, visible } = window.__a11y;
    const els = Array.from(document.querySelectorAll(sel)).filter(visible);
    return els.map((el) => ({
      tag: el.tagName.toLowerCase(),
      role: roleOf(el),
      name: accName(el),
      id: el.id || null,
      classes: (el.getAttribute('class') || '').slice(0, 120) || null,
      snippet: (el.outerHTML || '').replace(/\s+/g, ' ').slice(0, 160),
    }));
  }, INTERACTIVE_SELECTOR);
}

async function counts(page) {
  const out = {};
  const roles = ['banner', 'main', 'navigation', 'contentinfo', 'complementary', 'search', 'region', 'form', 'dialog'];
  for (const r of roles) out[`landmark:${r}`] = await page.getByRole(r).count();
  for (const lvl of [1, 2, 3, 4, 5, 6]) out[`heading${lvl}`] = await page.getByRole('heading', { level: lvl }).count();
  out.headings = await page.getByRole('heading').count();
  out.buttons = await page.getByRole('button').count();
  out.links = await page.getByRole('link').count();
  out.textboxes = await page.getByRole('textbox').count();
  out.searchboxes = await page.getByRole('searchbox').count();
  out.comboboxes = await page.getByRole('combobox').count();
  out.checkboxes = await page.getByRole('checkbox').count();
  out.switches = await page.getByRole('switch').count();
  out.tabs = await page.getByRole('tab').count();
  return out;
}

async function headingsOutline(page) {
  return page.evaluate(() => Array.from(document.querySelectorAll('h1,h2,h3,h4,h5,h6'))
    .filter((el) => el.getClientRects().length)
    .map((el) => ({ level: Number(el.tagName[1]), text: (el.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 120) })));
}

async function tabTraversal(page, max = 20) {
  await page.evaluate(() => { if (document.activeElement) document.activeElement.blur(); document.body.focus(); });
  const stops = [];
  const seen = new Set();
  let cycleAt = null;
  for (let i = 0; i < max; i += 1) {
    await page.keyboard.press('Tab');
    const info = await page.evaluate(() => {
      const { accName, roleOf } = window.__a11y;
      const el = document.activeElement;
      if (!el) return null;
      return {
        tag: el.tagName.toLowerCase(),
        role: roleOf(el),
        name: accName(el).slice(0, 160),
        id: el.id || null,
        classes: (el.getAttribute('class') || '').slice(0, 100) || null,
      };
    });
    if (!info) break;
    const key = `${info.tag}|${info.role}|${info.name}|${info.id}`;
    stops.push({ stop: i + 1, ...info, repeatOfCycle: cycleAt !== null });
    if (seen.has(key) && cycleAt === null) cycleAt = i + 1;
    seen.add(key);
  }
  return { stops, uniqueStops: seen.size, cycleStartedAtStop: cycleAt };
}

const main = async () => {
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const browser = await chromium.launch();
  const summary = {};
  for (const route of ROUTES) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    const consoleErrors = [];
    page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });
    page.on('pageerror', (e) => consoleErrors.push(String(e)));
    const t0 = Date.now();
    await page.goto(route.url, { waitUntil: 'load' });
    await waitForHydration(page, route);
    const hydrationMs = Date.now() - t0;
    await page.addScriptTag({ content: NAME_FN });

    const aria = await page.locator('body').ariaSnapshot();
    fs.writeFileSync(path.join(OUT_DIR, `${route.name}.aria.yml`), aria);

    const c = await counts(page);
    const outline = await headingsOutline(page);
    const interactive = await collect(page);
    const unnamed = interactive.filter((e) => !e.name);
    const tabs = await tabTraversal(page);

    summary[route.name] = {
      url: route.url,
      hydrationMs,
      counts: c,
      headingsOutline: outline,
      interactiveTotal: interactive.length,
      unnamedTotal: unnamed.length,
      unnamed,
      tabStops: tabs.stops,
      uniqueTabStops: tabs.uniqueStops,
      tabCycleStartedAtStop: tabs.cycleStartedAtStop,
      consoleErrors,
    };
    fs.writeFileSync(path.join(OUT_DIR, `${route.name}.inventory.json`), JSON.stringify(summary[route.name], null, 2));
    await context.close();
    console.log(`done: ${route.name} hydrated in ${hydrationMs}ms (${interactive.length} interactive, ${unnamed.length} unnamed, ${tabs.uniqueStops} unique tab stops)`);
  }
  await browser.close();
  fs.writeFileSync(path.join(OUT_DIR, 'summary.json'), JSON.stringify(summary, null, 2));
};

main().catch((err) => { console.error(err); process.exit(1); });
