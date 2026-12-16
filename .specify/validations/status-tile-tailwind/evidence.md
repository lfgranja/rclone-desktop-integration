# Evidence — status-tile-tailwind (ciclo 184)

Base: `origin/dev` = `675461d`. Branch: `feature/184-status-tile-tailwind`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), servidores vite dev próprios em portas estritas
4174 (head do ciclo) e 4175 (base), rota `?mock=1` com snapshot semeado
via `__statusPanel.setStatuses+refresh` (6 entradas; a apresentação mock
renderiza 5 tiles — a entrada Error+`stale` não vira tile, ver nota),
elemento `[data-testid="status-panel"]`. PNGs fora do git
(`/tmp/opencode/tile184-{antes,depois}-*.png`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Capturas **antes** (base `675461d`, porta 4175): semeado escuro/claro, hover no 1º tile (escuro), viewport 500px (escuro, exercita `@media ≤620px`) | texto do painel 597 chars, sha256-16 `fa6bd94fc63cc556` nas 4 fixtures; caixas (boundingBox) 630×762 (1280px) e 468×1041 (500px); PNGs 632×763 e 468×1042 | PASS |
| 2 | Conversão das 13 regras scoped → utilities + remoção do `<style>` | `grep status-row` = 0 no componente; `data-testid`s, `data-tone`, estilo inline `--progress` (progresso) e globais `ds-mono`/`ds-badge`/`ds-progress` intactos; `svelte-check` 0 erros | PASS |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 (0) nas 4 comparações**; MD5 idênticos por par (semeado-escuro `7e84e7bc…`, semeado-claro `216ccec0…`, hover `93d0dd02…`, estreito `2ad16203…`); textos idênticos; leitura visual do par semeado-escuro confirma tiles, progresso 64%, relógio observado e espectro corretos | PASS |
| 4 | Vitest dos componentes de status + `npm run check` (dentro do gate) | verdes no passo 5 | PASS |
| 5 | `bash verify.sh` na worktree (gate completo local) | **verify: PASS** | PASS |

Nota de cobertura: a entrada semeada Error+`stale:true` não renderiza tile
na apresentação do mock (o painel mostra 5 arquivos), portanto o badge
`__stale` não é exercitado pelas capturas — sua equivalência é estática
(`text-warning font-mono text-[length:var(--ds-text-micro)] font-bold
tracking-[0.04em] uppercase`, slots da ponte conferidos na ACR). Todos os
demais seletores convertidos são exercitados nas fixtures (grade, hover,
media query pela viewport de 500px, glifo com canal `--tone`, trace,
geração, observado e percentual).

Passo 6 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto.

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (0 blocker/high; 1 LOW deterministic, 1 LOW/advisory,
2 advisory). The reviewer recomputed every rule against the generated production CSS
(Tailwind 4.3.5), reproduced the capture MD5s/AE=0 on the artifacts, and confirmed the
declared `__stale` coverage limit via `isPresentable()`.

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW | `max-[620px]:` compiles to `@media (width < 620px)`, excluding exactly 620px where the old `@media (max-width: 620px)` applied the 2-column layout (deterministic 1px-boundary divergence) | narrow rules now use `[@media(max-width:620px)]:…`; new capture at exactly 620px viewport: box 588×1041 (narrow layout active, vs 762 tall in wide layout) |
| 2 | LOW/advisory | `hover:` is wrapped in `@media (hover: hover)` (Tailwind v4); the old `:hover` also fired on touch | hover now uses the exact `[&:hover]:` pseudo-class variant; hover fixture AE still 0 |
| 3 | ADVISORY | Tailwind emits a solid `color-mix` fallback for engines without support | pipeline-standard; the app already depends on `color-mix` globally — declared residual |
| 4 | ADVISORY | Evidence prose misnamed the untouched inline style as `flex: …` | corrected to the actual `--progress` inline style |

Post-fix at the final content: captures re-run (AE = 0 on the original four fixtures;
620px boundary fixture added), `svelte-check` 0 errors, full `verify.sh` re-run PASS.
Round 2 re-review runs on the new head.

## ACR round 2 (new head, clean context) and final fix

Verdict: **correct-with-findings** (0 blocker/high/low in behavior; 2 LOW, 3 advisory) —
round cap (2) reached for this low-risk presentation change. The reviewer compiled the
exact class strings with Tailwind 4.3.5 and reproduced all capture MD5s/AE=0.

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW (computed) | `last:border-b-0` yields `border-bottom-style: solid; width: 0` vs old `border-bottom: 0` (style `none`) — zero render effect, not strictly computed-identical | `[&:last-child]:[border-bottom:0]` arbitrary variant — declaration-exact |
| 2 | LOW (docs) | Roadmap still cited superseded forms (`max-[620px]:…`, tile count) | roadmap aligned to the implemented forms and the 5-presented-tiles reality |
| 3 | ADVISORY | `color-mix` solid fallbacks in engines without support (already declared) | no change |
| 4 | ADVISORY | Spacing utilities resolve via the default `--spacing` scale, numerically equal to `--ds-space-*` today but not token-bound | documented convention in `tokens.css` since cycle 153; no change |
| 5 | ADVISORY | Evidence box dims were boundingBox values; PNGs measure 1–2px larger | both measures now named in step 1 |

The final commit changes the computed border declaration (zero-width either way — no
pixel change; captures at the previous head remain representative) plus validation-doc
wording. Full `verify.sh` re-run PASS at the final content. Residual `[NV]`: live
`__stale` rendering (unreachable under mock presentation; static equivalence verified)
and the real Tauri window (headless Chromium venue only).
