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

Passos 6–7 do roadmap (CI remoto no head exato do PR + ACR independente)
são executados sobre o PR e registrados nele; verde local não substitui
check remoto. Subproduto no mesmo PR: linha do `README.md` no `AGENTS.md`
(o ciclo 179 reescreveu o README como produto; a instrução antiga mandava
ignorá-lo como legado).
