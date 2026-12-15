# Evidence — path-manager-tailwind (ciclo 185)

Base: `origin/dev` = `364f07e`. Branch: `feature/185-path-manager-tailwind`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base), rota `?mock=1`,
elemento `[data-testid="paths-panel"]` (PNGs: populado 295×365, vazio 295×279,
erro 295×312; boundingBox 295×364/278/312). PNGs fora do git (`/tmp/opencode/paths185-*.png`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Capturas **antes** (base `364f07e`, porta 4175): populado (3 paths via URL, um longo p/ ellipsis) escuro/claro, vazio, erro (submit com vírgula) | populado (escuro e claro): 168 chars sha256-16 `148ce9ee1c8471a0`; vazio: 150 chars `60590cd3a8a912b3`; erro: 185 chars `c05f6e29dc5c7827` | PASS |
| 2 | Conversão das 11 regras scoped → utilities + remoção do `<style>`; cascata: `size-[1.65rem]!` no botão remover (`.ds-icon-button` global não-layered vence utilities layered em width/height) | `grep paths__` = 0 no componente; `svelte-check` 0 erros | PASS |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 (0) nas 4 comparações**; MD5 idênticos por par (populado-escuro `392b1f30…`, populado-claro `b000cb7f…`, vazio-escuro `22bd9795…`, erro-escuro `0e07681c…`); textos idênticos; leitura visual do erro e do populado confere input, chips, botões de remoção (1.65rem) e hint | PASS |
| 4 | Diagnóstico de cascata (sonda de estilos computados nos dois servidores) | sem o fix, input caía para sans 16px e `code` para 13px: o reset de elemento `input` (`font: inherit`) e a regra `code` globais em `base.css` (não-layered) vencem utilities layered — o scoped antigo vencia por especificidade do hash. Fix: `font-mono!` + `text-[length:var(--ds-text-small)]!` no input e `text-[length:…]!` no path; computados pós-fix **idênticos** nos dois lados (mono 14px) | PASS |
| 5 | Gate completo: `bash verify.sh` + subconjunto no conteúdo final | 1ª execução: estágios fmt/clippy/nextest/deny/audit/python/docs/npm/check/vitest PASS (conteúdo pré-fix, sem Rust); Playwright estourou o timeout de 60s do `webServer` sob carga (load ~10; fila cargo ocupada por outro projeto) e tentativas seguintes corromperam o `node_modules` local (arquivos ausentes no SSR 500; reparado com `rm -rf node_modules .svelte-kit && npm ci`). No conteúdo final: `svelte-check` 0 erros, vitest completo 186/186 e **e2e 56/56** contra servidor aquecido desta worktree na 4173 (`reuseExistingServer`); prova cargo+playwright no head exato = CI remoto heavy do PR (tríade) | PASS (com ressalva ambiental registrada) |

Nota de metodologia de captura: a primeira rodada de pares exibiu AE ≠ 0
restrito a texto mono (populado) — causa-raíz foi corrida de carregamento
da fonte web entre os dois servidores (glyphs com/sem a fonte carregada),
não divergência de código: com espera de layout estável (boundingBox
repetido) **e** `document.fonts.ready`, os pares ficaram byte-a-byte
idênticos. A decisão do `!` (passo 4) veio de sonda de estilos computados
e é ortogonal a esse ruído. `.ds-input` não tem regra em nenhum CSS
(vestigial) — sem conflito no input além do reset de elemento citado.

Passo 6 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto.

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (0 blocker/high; 2 LOW, 4 advisory). The reviewer
compiled the class strings with Tailwind 4.3.5, reproduced the AE metrics on the
artifacts, and probed the cascade in headless Chromium.

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW | Input lost `border-radius` under `:focus-visible`: unlayered `base.css` sets `--ds-radius-xs` (6px) there, beating layered `rounded-sm` (10px) — fixtures never keyboard-focus the input | `rounded-sm!` on the input; post-fix probe: radius 10px, mono 14px, code `min-width: 0px`/14px, remove button 26.39px — all matching the old scoped values |
| 2 | LOW | `code` path dropped the old `min-width: 0` (computed `auto` vs `0px`; layout identical because `overflow:hidden` zeroes the automatic minimum) | `min-w-0` restored on the path element |
| 3 | ADVISORY | `border-transparent` on the remove button was dead (loses to `.ds-icon-button`, same value) | `border-transparent!` — declaration-exact, no computed change |
| 4 | ADVISORY | Evidence misattributed the element globals to `components.css`; they live in `base.css` (input `font: inherit` reset; `code` mono/13px) | step 4 corrected above |
| 5 | ADVISORY | Solid `color-mix` fallbacks in engines without support | declared residual (target Chromium/WebKitGTK supports it) |
| 6 | ADVISORY | Step-1 hashes listed 3 values for 4 fixtures (dark/light share the populated hash) | wording clarified (same hash both themes) |

Note on the step-5 gate disposition: the cargo stages passed at the pre-`!`-fix content
and no Rust changed since; at the final content the local proof is `svelte-check` clean,
full vitest 186/186, e2e 56/56 on the warmed server, and computed-style probes — with the
remote heavy gate on the exact PR head as the cargo/playwright proof (triad). Round 2
re-review runs on the new head.

## ACR round 2 (new head, clean context) and final fix

Verdict: **correct-with-findings** (0 blocker/high; 1 LOW computed, 3 advisory) —
round cap (2) reached. The reviewer compiled the final class strings with Tailwind
4.3.5, reproduced all four AE=0/MD5 pairs and the cascade probes (focus-visible radius
10px both sides, remove button 999px/26.39px/transparent both sides), and confirmed
scope, testids, and the `--tone` channel.

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW (computed) | Input `padding-block` reverted to the Chromium UA 1px: `px-2` sets only inline padding, while the old shorthand zeroed block padding too (pixel-neutral at fixed 32px height; caught by computed-style audit, not captures) | `py-0` added to the input classes |
| 2 | ADVISORY (docs) | Roadmap scope still cited superseded forms (`max-[620px]`-era list, a `ds-badge` that never existed here, missing `!` set) | roadmap aligned to the implemented forms |
| 3 | ADVISORY | Evidence boxes were boundingBox values; PNGs measure 295×365/295×279/295×312 | both measures now named in the header |
| 4 | ADVISORY | Step-5 gate cell labelled PASS with the environmental caveat in prose | disposition already precise in the cell text; remote heavy gate on the exact head remains the cargo/playwright proof |

Post-fix at the final content: captures re-run (AE = 0 on all four fixtures,
MD5-identical pairs — the `py-0` change is pixel-neutral by construction and now
computed-exact), `svelte-check` clean. Residuals declared: `color-mix` solid fallbacks
in engines without support, numeric spacing-scale equivalence (documented convention),
and the real Tauri window venue (`[NV]` class, unchanged).
