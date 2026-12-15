# Evidence — eta-humano (ciclo 180)

Base: `origin/dev` = `858b9ed`. Branch: `feature/180-eta-humano`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidor vite dev próprio em
porta estrita 4174 (processo da sessão, encerrado ao fim), rota `?mock=1`,
screenshot do elemento do painel de transferências (295×209).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Captura antes (head `858b9ed`): `shot-eta180.mjs` contra `127.0.0.1:4174/?mock=1` | PNG do painel (estado vazio determinístico do mock: "Nenhuma transferência em curso"), box 295×208.77, 11.4K, md5 `0f1374ff…` | PASS |
| 2 | Spec nova `transfersFormat.spec.ts` antes do helper (RED) | coleta falha: módulo `transfersFormat` inexistente (1 failed, 0 tests) | PASS (RED esperado) |
| 3 | `formatEta` + fiação em `describeTransfer`; caso `eta_seconds: 3725` no spec do painel; vitest focado | 2 arquivos, **22 testes PASS**; svelte-check **0 errors, 0 warnings** | PASS |
| 4 | Captura depois (mesmos parâmetros) + `compare -metric AE antes depois null:` | **AE = 0**, MD5 idêntico (`0f1374ff…`): fixture mock sem ETAs ≥60s → zero mudança visual; formato novo provado nos passos 2–3 | PASS |
| 5 | `bash verify.sh` na worktree (gate completo local) | **verify: PASS** — fmt/clippy/nextest/deny/audit, suíte Python pinada, docs_gates, npm ci, svelte-check, vitest, Playwright **56 passed**, secrets PASS (938 scanned, 0 findings) | PASS |

Passo 7 do roadmap (CI remoto no head exato do PR + ACR independente)
são executados sobre o PR e registrados nele; verde local não substitui
check remoto. Subproduto no mesmo PR: linha do `README.md` no `AGENTS.md`
(o ciclo 179 reescreveu o README como produto; a instrução antiga mandava
ignorá-lo como legado).

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (0 blocker, 0 high; 1 LOW, 2 advisory). The reviewer
executed the helper independently: all 12 band cases correct, nulls correct, and the DTO
guarantee re-checked (`parity.ts` `optionalNonNegativeInteger` throws on non-finite/
negative/non-integer, so production floats never reach the helper).

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW | Fractional `0 < eta < 1` floors to `~0s`, contradicting the no-fabricated-number rule (reachable only bypassing the DTO validator) | guard `total <= 0 → null` after flooring; spec gains `0.5` and `-Infinity` null cases (now 24 tests green) |
| 2 | ADVISORY | Step-4 AE=0 capture was over the empty mock panel (vacuous for the new format) | strengthened below with a seeded snapshot pair |

### Strengthened capture (supersedes step 4's empty-fixture note)

Seeded via the deterministic mock bridge (`window.__transfersPanel.setSnapshot(...)` +
`refresh()`), same fixture on both sides, headless Chromium, viewport 1280×900,
element screenshot 295×241.56:

- **Before** (base `858b9ed`, port 4175): `big.iso — 42% · 1.5 MiB de 1.0 GiB · 1.5 MiB/s · ~3725s` · `pequeno.txt — 10% · ~42s`
- **After** (this branch, port 4174): `big.iso — 42% · 1.5 MiB de 1.0 GiB · 1.5 MiB/s · ~1h02` · `pequeno.txt — 10% · ~42s`
- `compare -metric AE antes depois null:` → `175.62 (0.00246)` — pixels differ only where
  the long-ETA text changed; the sub-minute ETA and the rest of the panel are identical.

Post-fix local re-run: focused vitest **24/24 PASS** (2 files). Round 2 runs on the new head.

## ACR round 2 (new head, clean context) and final fix

Verdict: **correct-with-findings** (0 blocker-deterministic, 0 high; 2 LOW, 1 advisory) —
round cap (2) reached for this low-risk presentation change. Deterministic LOWs fixed in
the final commit without a further re-review round (declared; gate + CI re-verify):

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW | Fractional ≥1 silently floored (`61.9` → `~1m01`); unreachable in production (DTO validator throws on non-integers) but loose for the helper's standalone contract | `!Number.isInteger → null` guard; spec gains the `61.9` null case |
| 2 | LOW (docs) | Roadmap step-2 null table stale; evidence step numbering off by one | both texts corrected |
| 3 | ADVISORY | Converge entry did not mention the fractional guard; full-gate evidence predated the round-1 fix | wording updated (`não-inteiro`); full `verify.sh` re-run PASS on the final content (focused vitest 25/25, Playwright 56/56, secrets 940 scanned/0 findings) |

Residual after the final commit: none open beyond the declared `[NV]` (remote CI on the
exact final head, observed on the PR before merge).
