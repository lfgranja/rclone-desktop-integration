# Evidence — remote-removal

- **Slug**: `remote-removal`
- **Data**: 2026-12-04
- **Âncora**: worktree `.specify/queue/worktrees/remote-removal`, branch `feature/036-remote-removal`, rebase sobre `dev @ 1e73a8d` (head do PR registrado após push).
- **Ambiente**: rustc 1.100.0, cargo-nextest 0.9.149, Node 22, Chromium Playwright 1.65.1, `rclone v1.75.2` (Fedora 44).
- **Contrato**: `remove_remote` (`{ name }`, retorno unit); `"remote name is required"` para nome vazio/só espaços, antes da ponte; `"RC endpoint configuration is invalid"` para endpoint inválido/sem ponte; `"unable to remove rclone remote"` para falha da ponte/RC; sem endpoint, credencial ou valor de parâmetro em erro; nome aparado e enviado aparado.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência de captura |
|---|---|---|---|---|
| 1 — Workspace Rust | `cargo nextest run --workspace --locked` | `Summary [2.271s] 167 tests run: 167 passed, 0 skipped` | PASS | saída de terminal desta sessão (2026-12-04) |
| 2 — IPC Tauri | `cargo fmt/clippy --manifest-path … --check/-D warnings`; `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `cargo clippy: No issues found`; `cargo test: 23 passed (9 suites)` — 5 novos testes de `remove_remote`, incluindo trim (`"  s3  "` → `"s3"`), nomes em branco sem chamada à ponte, quatro variantes de `StatusError` com mensagem fixa e ausência de endpoint/token/senha | PASS | saída de terminal desta sessão |
| 3 — Check do frontend | `npm --prefix apps/desktop run check` | `COMPLETED 246 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS` | PASS | saída de terminal desta sessão |
| 4 — Testes unitários | `npm --prefix apps/desktop run test:unit` | `Test Files 13 passed (13)`; `Tests 63 passed (63)` — +8 desde os 55 da base (4 do incremento + 4 da correção da ACR: corrida de refresh, `removalError`, SSR e mapeamento da API) | PASS | saída de terminal desta sessão |
| 5 — E2E | `npm --prefix apps/desktop run test:e2e` | `29 passed (1.5m)` — remoção confirmada (contagem de diálogo + mensagem), cancelamento mantém a linha, falha persiste após um ciclo de poll | PASS | saída de terminal desta sessão |
| 6 — Sonda RC real isolada | `rclone --config /tmp/tmp.UnV0H2ttzS/rclone.conf config create demo local`; `rclone rcd --rc-addr 127.0.0.1:38093 --rc-no-auth --config <tmp>/rclone.conf`; `POST /config/delete` `{"name":"demo"}`; `POST /config/listremotes` | antes: `{"remotes":["demo"]}`; delete: `{}`; depois: `{"remotes":[]}`; `pgrep` final: `no orphans`. Sonda complementar: `delete` de nome inexistente → `{}` com HTTP 200 (idempotente, sem erro). Config sempre sob `/tmp`, nunca a do usuário | PASS | saída de terminal desta sessão |
| 7 — UI com `?mock=1` | Playwright cobre botão `remote-remove`, confirmação (`page.on('dialog')`, contagem de eventos e mensagem contendo o nome do remote), cancelamento (linha permanece e nenhum erro de remoção é exibido) e falha (erro em `remotes-remove-error` ainda visível após mais de um ciclo de poll de 2 s) | comportamento verificado por E2E determinístico; nenhuma inspeção visual humana foi executada (ambiente headless) | PASS (automatizado) | `apps/desktop/tests/e2e/remotes.spec.ts`; `docs/design-system/remotes-036-before.png` e `-after.png` |

## Notas de preenchimento

- Passo 6: as três respostas de `/config/listremotes` foram registradas; o `--config` estava sob `/tmp` e foi removido ao final. Nenhum processo `rclone rcd` remanescente.
- Passo 7: nenhuma captura ou inspeção visual humana foi realizada; o comportamento observável (confirmar com mensagem, cancelar mantendo a linha, remover, erro persistente após o poll) está coberto por asserções Playwright determinísticas.
- Um passo só recebe PASS com saída observada. Nenhum `[NV]` foi promovido por inferência.
- `[NV]` remanescente: janela Tauri real, RC autenticado de produção, R4/R7 e deploy.

## Capturas antes/depois (adicionadas em 2026-12-04, pós-merge)

- Antes: `docs/design-system/remotes-036-before.png` (base `9aec551`; painel só com badges, sem ação por remote).
- Depois: `docs/design-system/remotes-036-after.png` (head `67663c4`; botão de remover por linha).
- Produzidas em Chromium headless com `?mock=1`, três remotes fixos (`alpha`/`s3`/`broken`) e captura do elemento `remotes-panel`. A dispensa anterior por “sem canal de upload” foi substituída pela captura versionada no repositório; não houve inspeção visual humana.
