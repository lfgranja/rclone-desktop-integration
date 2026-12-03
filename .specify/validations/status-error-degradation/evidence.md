# Evidence — status-error-degradation

- **Slug**: `status-error-degradation`
- **Data**: 2026-12-03
- **Âncora**: base `origin/dev @ 5d950ec`; head do PR `[EV]` após push.
- **Ambiente**: Node v22.23.1, npm 10.9.8, Chromium do Playwright; Vite dev em `127.0.0.1:4173`.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | `npm ci` (worktree `apps/desktop`) | `added 98 packages in 59s` | PASS |
| 1 | `npm run check` | `COMPLETED 237 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS` | PASS |
| 2 | `npm run test:unit` | `Test Files 9 passed (9)` / `Tests 29 passed (29)` | PASS |
| 3 | `npx playwright test` (1ª execução) | `16 passed`, `paths.spec.ts` falhou por timeout de clique | FLAKY |
| 3b | `npx playwright test tests/e2e/paths.spec.ts` isolado | `4 passed (37.5s)` | PASS |
| 3c | `npx playwright test` (2ª execução) | `17 passed (1.4m)` | PASS |
| 4 | Spec alvo (`status_panel.spec.ts`) dentro das execuções | cenário novo “degrades to an explicit error and recovers after a retry” passou | PASS |
| 5 | Chromium headless, `?mock=1&paths=/mnt/photos/sync.jpg`, `setFailure('RC indisponível')` | texto do alerta: `INDISPONÍVEL · Não foi possível consultar o estado · RC indisponível · Use Atualizar para tentar novamente.`; captura em `/tmp/status-error.png` (fora do git) | PASS |
| 6 | Gates SDD/secrets no head `bdb30ae` (2026-12-03) | `sdd-completeness: PASS (spec_dirs=2 gaps=0 baselined=0 strict_from=88)`; `work-order-dag: PASS (files=1 tasks=40 edges=62 cycles=0)`; `task-id-uniqueness: PASS (tasks_files=2 duplicates=0 baselined=0)`; `converge-append-only: PASS (files=2 baselined=2)`; `secrets-hygiene: PASS (scanned 466, 0 findings)` | PASS |

## Observações

- A falha da 1ª execução do Playwright foi isolada: o mesmo spec passou sozinho e a suíte completa passou na repetição. Não há relação causal com a mudança; o cenário de paths não toca o store de status. Registrado como flake de paralelismo/ambiente, não como RED do produto.
- O texto do erro é a mensagem do cliente (sem endpoint/credencial); o erro de transporte Rust já é degradado no domínio e continua coberto pelos testes existentes.
- Captura visual: o arquivo `/tmp/status-error.png` foi observado localmente; anexá-lo ao PR exige upload manual (a CLI `gh` não publica anexos de imagem). O PR usa a prova determinística de DOM (`data-testid="status-error"` + ausência de `status-tile`).

## `[NV]`

- CI remoto no head exato: observado apenas após push.
- Anexo de imagem no PR: não publicado (`[NV]`).
