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
| 4 — Testes unitários | `npm --prefix apps/desktop run test:unit` | `Test Files 13 passed (13)`; `Tests 59 passed (59)` — +4 em relação aos 55 da base | PASS | saída de terminal desta sessão |
| 5 — E2E | `npm --prefix apps/desktop run test:e2e` | `28 passed (2.6m)` — +2: remoção confirmada remove o nome e reduz a contagem; falha injetada mantém o nome e mostra o erro | PASS | saída de terminal desta sessão |
| 6 — Sonda RC real isolada | `rclone --config /tmp/tmp.UnV0H2ttzS/rclone.conf config create demo local`; `rclone rcd --rc-addr 127.0.0.1:38093 --rc-no-auth --config <tmp>/rclone.conf`; `POST /config/delete` `{"name":"demo"}`; `POST /config/listremotes` | antes: `{"remotes":["demo"]}`; delete: `{}`; depois: `{"remotes":[]}`; `pgrep` final: `no orphans`. Sonda complementar: `delete` de nome inexistente → `{}` com HTTP 200 (idempotente, sem erro). Config sempre sob `/tmp`, nunca a do usuário | PASS | saída de terminal desta sessão |
| 7 — UI com `?mock=1` | Playwright cobre botão `remote-remove`, confirmação (`page.on('dialog')`), desaparecimento do nome e erro de falha; inspeção visual humana não executada | comportamento verificado por E2E; sem captura humana (ambiente headless, sem canal de upload de imagem no harness) | PASS (automatizado) | `apps/desktop/tests/e2e/remotes.spec.ts` |

## Notas de preenchimento

- Passo 6: as três respostas de `/config/listremotes` foram registradas; o `--config` estava sob `/tmp` e foi removido ao final. Nenhum processo `rclone rcd` remanescente.
- Passo 7: a captura visual humana foi dispensada; o comportamento observável (confirmar, remover, erro) está coberto por asserções Playwright determinísticas.
- Um passo só recebe PASS com saída observada. Nenhum `[NV]` foi promovido por inferência.
- `[NV]` remanescente: janela Tauri real, RC autenticado de produção, R4/R7 e deploy.
