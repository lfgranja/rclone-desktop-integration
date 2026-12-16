# docs/media

Didactic media for PR bodies and cycle reports, following the standard started by
[Flora Workspace PR #979](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/979).

## Layout

```text
docs/media/
  render.mjs                 deterministic renderer (shared)
  mdmv-logo-white.svg        brand mark for dark media
  <slug>/
    NN-<topic>.html          self-contained page (inline CSS, no network)
    NN-<topic>.png           committed 1400x900 render
```

## Rendering

`render.mjs` renders every `.html` in a directory with headless Chromium at a
fixed 1400x900 viewport. It needs `playwright-core`; in this repo that comes
from `apps/desktop/node_modules` after `npm ci`, and the Chromium binary from
`npx playwright install chromium` (or an existing `~/.cache/ms-playwright`):

```bash
node docs/media/render.mjs docs/media/<slug> [node_modules-dir]
```

The PNG is committed; the HTML is the editable source. Rendering must stay
deterministic: fixed viewport, fixed content, no network, no external fonts or
images, one fullPage screenshot per page. Output is byte-exact on a host with
the same fonts; layout is system-font dependent.

## Rules

- Every page carries the MDMV visual identity: logo, brand colours
  (`#0077B6`, `#38BDF8`, `#F77F00`) and the DESIGN/app neutrals.
- The PR body embeds the committed PNGs from `dev` raw URLs in a numbered
  **Leitura visual** section, each image with a caption saying what it explains.
  A branch raw URL is temporary for review; update it to `dev` after merge.
- Inline Mermaid stays for small flows; `docs/media` is for the substantive
  architecture/flow explainers.
