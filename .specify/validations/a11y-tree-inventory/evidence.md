# Accessibility-tree inventory - rclone-desktop-integration frontend

Date: 2026-12-23
Scope: scripted inventory of the Svelte 5 frontend (`apps/desktop`) as **partial evidence** for the
pending manual screen-reader pass. This does not replace a real screen-reader session.

## Method

- Dev server: `npm run dev -- --port 4174 --host 127.0.0.1` (Vite 6.4.6), stopped after capture.
- Driver: Playwright 1.65.1 (`apps/desktop/node_modules`), Chromium headless, viewport 1440x900.
- Hydration gate before capture (cold Vite took 7.6-13.8 s): `window.__statusPanel` (home),
  `window.__setupPanel` (setup), `window.__svelte` + network idle (design-system). Earlier captures
  taken before hydration were discarded as invalid.
- Per route:
  - full accessibility tree of `body` via `locator('body').ariaSnapshot()` -> `<route>.aria.yml`;
  - role counts via Playwright role locators;
  - DOM scan of interactive elements, with a scripted approximation of the accessible name
    (`aria-labelledby` > `aria-label` > label/value/text > alt > title > placeholder);
  - Tab traversal of the first 20 stops, recording role + name of `document.activeElement`.
- Raw per-route data: `<route>.inventory.json`; combined: `summary.json`.

Caveats: accessible names are approximated by script (cross-checked against the aria snapshot,
which contains no unnamed interactive nodes); skip links are visually hidden until focused, so the
static scan misses them while Tab traversal catches them; cycle detection de-duplicates by
role+name, so two distinct buttons sharing one name look like a cycle.

## Per-route results

### 1. `/?mock=1` (main panel)

Counts: main 1, navigation 1, region 9, form 1, complementary 2, **banner 0, contentinfo 0**;
headings 15 (h1 1, h2 9, h3 5); buttons 16, links 3, textboxes 5.
Interactive elements: 23, **unnamed: 0**. Tab stops captured: 20, no cycle within 20.

Heading outline: h1 "Arquivos monitorados" -> h2 Atividade do VFS / Remotes / Transferências /
Saúde do VFS / Emblemas do sistema / Integrações / Gerenciadores detectados / Paths / Como funciona,
with h3 sub-sections under them (no level skips).

Tab order (first 20): skip link "Pular para os arquivos" -> brand link -> "Visão geral" nav link ->
theme toggle -> refresh -> filter chips (Todos/Em voo/Erros/Obsoletos/Ping) -> refresh remotes ->
Nome / Provider / Parâmetros fields -> Adicionar remote -> bandwidth field -> Aplicar / Zerar
contadores / Desmontar tudo -> "Ativar integração com o Dolphin".

Notes:
- Skip link is first in tab order (good), but it targets the file list; there is no skip link to
  the rest of the page.
- Header does not expose a `banner` landmark and the page has no `contentinfo`; 9 named `region`
  landmarks plus 2 `complementary` may make landmark navigation noisy in a screen reader.
- All form fields have names ("Nome", "Provider", "Parâmetros", "Novo limite de banda",
  "Adicionar path monitorado").

### 2. `/design-system?mock=1`

Counts: banner 1, main 1, **navigation 0**, region 5; headings 9 (h1 1, h2 5, h3 3); buttons 6,
links 2. Interactive: 7, **unnamed: 0**. Tab stops: 8 controls, then focus wraps to the document
and repeats (cycle).

Tab order: "Pular para o conteúdo" -> "Voltar ao observatório" -> theme toggle -> Atualizar ->
Secundário -> Tema (icon button, named via `aria-label`) -> Todos 12 -> Erros 1 -> [body] -> repeat.

Notes:
- The two header links are not inside a `navigation` landmark (home has one, this route does not).
- The demo controls are static (no handlers), so no behavioural signals here.

### 3. `/?mock=1&setup=1` (first-run diagnostics surface)

Counts: main 1, region 1, form 0, dialog 0, banner 0; headings 3 (h1 1, h2 2); buttons 5, links 0,
textboxes 0. Interactive: 5, **unnamed: 0**. Tab stops: 5 buttons, then cycle.

Tab order: "Obter o rclone" -> "Gerar credencial" -> "Copiar comando" -> "Copiar comando" ->
"Verificar de novo" -> [body] -> repeat.

Notes:
- Two different buttons share the accessible name "Copiar comando" (each copies a different
  command). A screen-reader user hears the same name twice with no way to tell them apart; consider
  disambiguating (e.g. "Copiar comando de instalação" / "Copiar comando da credencial").
- Surface renders as expected: `MockSetupClient(ready=false)` latches the setup view.

## Summary table

| Route | Landmarks (banner/main/nav/region) | Headings | Interactive | Unnamed | Tab stops |
|---|---|---|---|---|---|
| `/?mock=1` | 0 / 1 / 1 / 9 | 15 | 23 | 0 | 20 (no cycle yet) |
| `/design-system?mock=1` | 1 / 1 / 0 / 5 | 9 | 7 | 0 | 8 controls, cycles |
| `/?mock=1&setup=1` | 0 / 1 / 0 / 1 | 3 | 5 | 0 | 5 buttons, cycles |

Cross-check: no interactive node without a name appears in any aria snapshot either.

## Orca / AT-SPI pass: [NV] - not verified

Attempted once: `xvfb-run -a dbus-run-session` with headed Chromium
(`--force-renderer-accessibility`) and a `pyatspi` tree dump. The AT-SPI bus could not start in this
sandbox: `AT-SPI: Error retrieving accessibility bus address: ... Failed to execute program
org.a11y.Bus: Permission denied`. Orca, pyatspi and Xvfb are installed, but the accessibility bus
launcher is blocked here, so a real screen-reader pass remains manual.

## Artifacts (all under .specify/validations/a11y-tree-inventory/)

`home.aria.yml`, `design-system.aria.yml`, `setup.aria.yml` (full aria snapshots),
`home.inventory.json`, `design-system.inventory.json`, `setup.inventory.json`, `summary.json`,
`inventory.mjs` (capture script), `atspi_dump.py` + `atspi_tree.txt` (failed AT-SPI attempt).
