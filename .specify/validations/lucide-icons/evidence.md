# Evidence — lucide-icons (ciclo 181)

Base: `origin/dev` = `a790a0c`. Branch: `feature/181-lucide-icons`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base `origin/dev`),
rota `/design-system`, screenshot full-page. PNGs fora do git
(`/tmp/opencode/lucide181-{antes,depois}.png`), métricas aqui.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Captura **antes** (base `a790a0c`, porta 4175) | texto da página: 2279 chars, sha256-16 `09f8bef93e2429b2`; 19 ícones SVG; PNG 299.789 B (determinístico, mesmo tamanho dos pilotos dos ciclos 153/177) | PASS |
| 2 | Spec nova `lib/design/tests/Icon.spec.ts` antes da troca (RED) | classes lucide ausentes nos 9 casos mapeados representativos (falhas esperadas); fallback/aria já conformes | PASS (RED esperado) |
| 3 | `npm i lucide-svelte` (`^1.0.1`, lockfile atualizado) + reescrita dos internos do `Icon.svelte` (22 nomes→lucide, `unmanaged` custom, fallback `info`) | spec **13/13 PASS**; `svelte-check` **0 errors, 0 warnings**; nenhum call site alterado (`git diff --stat` só nos paths do ciclo) | PASS |
| 4 | Captura **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` + leitura visual dos dois PNGs | texto **idêntico** (sha256-16 `09f8bef93e2429b2`, 2279 chars); 19 ícones nos dois lados; AE = `346.939 (0.000119456)` — divergência só no desenho dos glifos; leitura visual confirma os 10 estados e componentes corretos, `unmanaged` idêntico (custom preservado), nenhum glifo faltante | PASS |
| 5 | Vitest focado + `svelte-check` | `Icon.spec` 13/13; tipos limpos | PASS |
| 6 | `bash verify.sh` na worktree (gate completo local) | **verify: PASS** — fmt/clippy/nextest/deny/audit, suíte Python pinada, docs_gates, npm ci, svelte-check, vitest, Playwright **56 passed** (incl. axe/contraste/design-system), secrets PASS (941 scanned, 0 findings) | PASS |

Passo 7 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto. Docs vivos atualizados no mesmo PR: bullet de styling do
`AGENTS.md` (lucide ligado; shadcn/`cn()` seguem ausentes) e gap da
trilha design-system no `ROADMAP.md`.

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (0 blocker-deterministic; 1 LOW deterministic, 1 LOW
package, 2 advisory). The reviewer inspected the locked lucide-svelte 1.0.1 tarball
(integrity matches the lockfile), re-ran the AE metric on the capture PNGs (reproduced
`346.939 (0.000119456)` exactly), and verified aria semantics, name completeness
(23 old PATHS = 22 lucide + custom `unmanaged`), and mapping semantics against sources.

| # | Sev | Finding (verified) | Fix / disposition |
|---|---|---|---|
| 1 | LOW | Scoped `.ds-icon` CSS hash lands only on the literal unmanaged `<svg>`; lucide branch loses `flex:none; overflow:visible` (latent shrink/clip in tight flex rows) | `:global(.ds-icon)` with explanatory comment; spot-check capture after the fix: text hash identical, AE ≈ 0 vs the previous after-capture (`0.532026 (1.83184e-07)`) |
| 2 | LOW | `lucide-svelte` is deprecated upstream in favor of `@lucide/svelte`; the stack doc (`STACK_TECNOLOGICA_MDMV.md`) prescribes `lucide-svelte` by name, so the author followed the stack | kept `lucide-svelte` (stack prescribes it by name); migration belongs with a stack-doc change — registered as follow-up here, not swapped unilaterally against the normative stack |
| 3 | ADVISORY | Spec asserted only 9/22 lucide names and never `strokeWidth` forwarding | table extended to all 22 names (lucide 1.x renders `filter` as `lucide-funnel`) + stroke-width case; 27/27 PASS |
| 4 | ADVISORY | ADR 0007 debt-4 row stale for the lucide leg | row updated: Tailwind + lucide wired; shadcn/`cn()` remain open |

Post-fix re-runs at the final content: focused `Icon.spec` 27/27 PASS; `svelte-check`
0 errors; full `verify.sh` PASS (Playwright 56/56, secrets 942 scanned/0 findings).
Round 2 runs on the new head.

## ACR round 2 (new head, clean context) and final pins

Verdict: **correct-with-findings — advisory only** (no blocker/high/low deterministic).
Independently reproduced: `:global(.ds-icon)` scope (only Icon.svelte renders that class;
`ds-icon-button` is a distinct token), aria attributes byte-identical to `origin/dev`,
name completeness (literals + ternaries + `states.ts` meta ⊆ mapped set), spec 27/27 and
`svelte-check` 0/0 at `c2329c1`, both AE metrics reproduced exactly on the capture PNGs,
and secrets hygiene re-run (942 scanned, 0 findings). Round cap (2) reached.

| # | Sev | Finding | Fix |
|---|---|---|---|
| 1 | ADVISORY | Spec did not assert the `ds-icon` class on the lucide branch (no regression pin for the `:global` fix) | `ds-icon` assertion added to every mapped-name case |
| 2 | ADVISORY | Labelled-semantics case covered only the lucide branch, not custom `unmanaged` | labelled `unmanaged` case added (role/label, glyph preserved) |

Post-fix at the final content: `Icon.spec` **28/28 PASS**; full `verify.sh` PASS
(Playwright 56/56, secrets 942 scanned/0 findings). Residuals declared: the lucide-svelte
deprecation disposition (stack prescribes the name; migration rides a future stack-doc
change) and the `[NV]` items already named in the roadmap (text-hash extraction method
and PNGs live outside git; client hydration beyond SSR).
