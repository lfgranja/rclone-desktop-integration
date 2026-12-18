# Evidence: setup-guidance — incremento 1

Head: `1cb6eb6` · Data: 2026-12-17 · Ambiente: worktree `.specify/queue/worktrees/setup-guidance`, Node 22, dependências via `npm ci`.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal (sem UI) |
| 2 | `npx vitest run src/lib/setup/tests/guidance.spec.ts src/lib/components/tests/first_run_setup.spec.ts` | `Test Files 2 passed (2) · Tests 8 passed (8)` | PASS | terminal |
| 3 | `npm run test:unit` | `Test Files 29 passed (29) · Tests 219 passed (219)` | PASS | terminal |
| 4 | Copiar comando na janela real | não executado nesta sessão | `[NV]` | — |
| 5 | Systemd ausente na UI | depende de T003/T007 (Rust) | `[NV]` | — |
| 6 | OAuth `oauth_port_unavailable` / authUrl copiável | depende de T012/T013 | `[NV]` | — |

## Rodada 2 (2026-12-17) — slice Rust da US1 (T003/T007/T009)

Head: `fcebcc0` + working tree (worktree `setup-guidance`) · Toolchain Rust 1.100.0 · Target reutilizado do checkout principal para builds incrementais.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 5 | `cargo fmt --all -- --check` e `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | sem diff | PASS | terminal |
| 6 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | 122 passed; 0 failed (12 binários) | PASS | terminal |
| 7 | `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings` | `Finished` sem warnings | PASS | terminal |
| 8 | `cargo nextest run -p rclone-infra --locked` (CARGO_TARGET_DIR do principal) | 196 passed, 7 skipped | PASS | terminal |
| 9 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal |
| 10 | vitest alvo (guidance, FirstRunSetup, api setup, setup store) | 4 arquivos, 21/21 | PASS | terminal |
| 11 | Janela real: systemd ausente, copiar comando, parada do daemon | não executado nesta sessão | `[NV]` | — |

## Rodada 3 (2026-12-17) — US3 modal + e2e

Head: `69936bd` (worktree `setup-guidance`).

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 12 | `cargo test` crate Tauri (após wrapper AppHandle) | 38 + 39 + bins, 0 failed | PASS | terminal |
| 13 | `svelte-check` | 0 erros, 0 avisos | PASS | terminal |
| 14 | `npx playwright test tests/e2e/daemon_close_prompt.spec.ts` | 1 passed (manter ⇒ true; parar ⇒ false; texto sem promessa de login) | PASS | terminal |
| 15 | Gating real (pergunta só com daemon iniciado nesta sessão; adoção na abertura seguinte; adotado sem pergunta) | coberto só por código/teste Rust do ramo manter; sem teste do handler | `[NV]` | — |
| 16 | Round-trip real do evento/modal na janela Tauri | não executado nesta sessão | `[NV]` | — |
| 17 | `npx playwright test tests/e2e/oauth_wizard_guidance.spec.ts` | 2 passed: `oauth_port_unavailable` mostra 53682 + fallback manual; após `open_failed` a URL segue copiável com orientação | PASS | terminal |
| 18 | `npx playwright test tests/e2e/systemd_unavailable_setup.spec.ts tests/e2e/oauth_wizard_guidance.spec.ts` | 3 passed: systemd indisponível não oferta subir daemon e mantém o comando manual copiável | PASS | terminal |
| 19 | Independent Test US1 (T011) | coberto na forma automatizada pelos passos 18 e 6; variante em janela real: `[NV]` | PASS (parcial) | terminal |
| 20 | Independent Test US2 (T017) | coberto na forma automatizada pelos passos 2, 17 e pelo teste do teardown no fake RC; janela real e login real: `[NV]` | PASS (parcial) | terminal |

## Rodada 4 (2026-12-18) — gate completo (T024)

| Passo | Comando | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 21 | `bash verify.sh` (CARGO_TARGET_DIR do principal) | `EXIT=1`; `sdd-completeness: FAIL (spec_dirs=11 gaps=1 baselined=0 strict_from=88)`; `011-setup-guidance: assessment, release` | FAIL estrutural (esperado com o ciclo incompleto) | log `/tmp/opencode/verify-011.log` |

Causa: `scripts/ci/check_sdd_completeness.py` exige, por slug exato do diretório da spec (`setup-guidance`), pastas irmãs em `.specify/assessments/`, `.specify/validations/` e `.specify/releases/`. Existem validação (`setup-guidance`) e assessment sob outro slug (`setup-guidance`), sem release. O gate para antes dos estágios pesados, então o restante do `verify.sh` segue não executado nesta rodada. Próximo passo para destravar: reconciliar o slug do assessment e produzir `release.md` ao fim do ciclo (T025) — não preencher artefato de release antes de o ciclo fechar.

## Rodada 5 (2026-12-18) — gate completo GREEN

| Passo | Comando | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 22 | `bash verify.sh` (`CARGO_TARGET_DIR` do principal, `nice`) | **EXIT=0** · `verify: PASS` · 65 e2e passed · `secrets-hygiene: PASS (scanned 1195, 0 findings)` · `sdd-completeness/converge-append-only` PASS | PASS | log `/tmp/opencode/verify-011c.log` |

Nota: o gate só passou depois de reconciliar o slug do assessment, produzir `validate.md`/`release.md` e registrar o `converge.md` novo no baseline append-only (entrada única, sem tocar nas demais).

| 23 | `bash verify.sh` em `5334d17` (2 tentativas) | Rust/docs/secrets/vitest verdes (226/226), mas `Error: Timed out waiting 60000ms from config.webServer` na subida do Vite do Playwright | FAIL ambiental `[NV]` | logs `/tmp/opencode/verify-011d.log`, `/tmp/opencode/verify-011e.log` |

## Rodada 6 (2026-12-18) — e2e isolado GREEN

| Passo | Comando | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 24 | `npx playwright test` com dev server pré-subido (reuse) | **65 passed (1.6m)** no head `3a83c33` | PASS | terminal |

Combinação de evidência do gate no head atual: as duas execuções de `verify.sh` em `5334d17` provaram Rust, docs gates, secrets e vitest (226/226) verdes, falhando apenas no boot do Vite para o Playwright; este passo isolado prova o estágio e2e restante. A soma cobre todos os estágios, mas não é um único `verify.sh` verde no mesmo head `[INF]` — reexecutar quando a carga permitir.

## Notas

- O `node_modules` compartilhado do checkout principal apresentou `devalue` ausente; o incremento usou `npm ci` próprio na worktree (isolado, sem tocar no alheio).
- Nenhuma mudança de comportamento em runtime foi declarada além do bloco de orientação, do botão de copiar, do check `systemd` no diagnóstico e da parada honesta do daemon.
