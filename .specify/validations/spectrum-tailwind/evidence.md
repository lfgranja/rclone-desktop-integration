# Evidence — spectrum-tailwind (ciclo 183)

Base: `origin/dev` = `21512ab`. Branch: `feature/183-spectrum-tailwind`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base), rota `?mock=1`,
snapshot semeado via `__statusPanel.setStatuses+refresh` (10 estados,
contagens 12/3/1/2/4/1/2/1/1/5) e fixture vazia, elemento
`[data-testid="state-spectrum"]` (PNGs 576×90 semeado, 576×43 vazio;
boundingBox 574×89/574×42).
PNGs fora do git (`/tmp/opencode/spectrum183-{antes,depois}-*.png`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Capturas **antes** (base `21512ab`, porta 4175): semeado/vazio × escuro/claro | semeado: 165 chars, sha256-16 `13d57d2b768cda80`; vazio: 32 chars, sha256-16 `1567904aab6111a4` (ambos temas) | PASS |
| 2 | Conversão das 9 regras scoped → utilities + remoção do `<style>` | `grep spectrum__` = 0 no componente; `data-testid`, `style="flex: …"`, `data-tone` e classes globais `ds-state-dot`/`ds-mono` intactos; `svelte-check` 0 erros | PASS |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture×tema | **AE = 0 (0) nas 4 comparações**; MD5 idênticos por par (semeado-escuro `c8b68e20…`, semeado-claro `08c1f78d…`, vazio-escuro `7f71654c…`, vazio-claro `21b02cc2…`); textos idênticos; leitura visual do par semeado-escuro confirma barra e legenda dos 10 estados corretas | PASS |
| 4 | `npm run check` + vitest dos componentes de status (dentro do gate) | limpos/verdes no passo 5 | PASS |
| 5 | `bash verify.sh` na worktree (gate completo local) | **verify: PASS** | PASS |

Passo 6 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto.

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (0 blocker/high/low in code; 1 LOW docs, 3 advisory).
The reviewer recomputed every utility against the generated production CSS (Tailwind
4.3.5), reproduced all four MD5 pairs/AE=0 on the capture artifacts, and re-ran
`svelte-check` + focused vitest (8/8) + production build at the head.

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW (docs) | Roadmap described `first:rounded-s-pill`; the code uses two `[&:first-child]:[border-*-start-radius:…]` arbitrary properties (effect-equivalent, verified in generated CSS) | roadmap wording corrected to the implemented form |
| 2 | ADVISORY | Spacing utilities (`gap-3`, `h-2.5`, `gap-y-2/x-4`) match `--ds-space-*` numerically via the default `--spacing` scale, not token-linked | documented by-design convention (`tokens.css` spacing bridge note, since cycle 153); no change |
| 3 | ADVISORY | First-child logical radii redundant given `rounded-pill` on all corners | harmless; mirrors the old rule structure 1:1 |
| 4 | ADVISORY | Evidence box dims (boundingBox 574×89/574×42) vs PNG measures (576×90/576×43) | corrected above with both measures named |

No code change in this round: the generated CSS, captures and suites already matched.
Round 2 re-review runs on the new head.

## ACR round 2 (new head, clean context) and final fix

Verdict: **correct-with-findings — advisory only** (0 blocker/high/low deterministic).
Independently reproduced: rule-by-rule computed equivalence (spacing scale, bridges,
arbitrary forms, `--tone` channel intact via untouched `components.css` `[data-tone]`
rules), AE = 0 and all four MD5 pairs on the capture artifacts, PNG dimensions
576×90/576×43 as now recorded, and no leftover `spectrum__` classes. Round cap (2)
reached for this low-risk presentation change.

| # | Sev | Finding | Fix |
|---|---|---|---|
| 1 | ADVISORY (docs) | Roadmap grouped `gap-y-2 gap-x-4` under the `@theme` bridge, but spacing utilities derive from Tailwind's default `--spacing` scale (numerically equal to `--ds-space-*`) | roadmap wording corrected |
| 2 | ADVISORY | First-child logical radii redundant given `rounded-pill` on all corners | kept: harmless and mirrors the old rule 1:1 (declared residual) |

The final commit changes validation docs only (no product code) on top of the
`verify.sh`-PASS content; local re-validation of the applicable gates
(`docs_gates.sh` + secrets) is recorded on the PR. Residual `[NV]`: full
`verify.sh` and remote CI are re-observed on the exact final head via the PR gate.
