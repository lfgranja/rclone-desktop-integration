# Evidence — edit-remote

- **Slug**: `edit-remote`
- **Data**: 2026-12-04
- **Âncora**: worktree `.specify/queue/worktrees/edit-remote`, branch `feature/038-edit-remote`, base `dev @ 587ece3`; head do PR registrado após o push.
- **Ambiente**: rustc 1.100.0 (toolchain fixada), cargo-nextest 0.9.149, Node 22, Chromium do Playwright 1.65.1, `rclone v1.75.2` (Fedora 44).
- **Contrato**: `update_remote` (`{ name, parameters }`, retorno unit); nome e chaves aparados, valores intactos; chaves em branco descartadas; `"remote name is required"` para nome vazio, antes da ponte; `"at least one parameter is required"` quando não sobra chave não vazia, antes da ponte; `"RC endpoint configuration is invalid"` para endpoint inválido/sem ponte; `"unable to update rclone remote"` para falha da ponte/RC; sem endpoint, credencial, nome ou valor de parâmetro em erro.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência de captura |
|---|---|---|---|---|
| 1 — Workspace Rust | `cargo nextest run --workspace --locked` | `Summary [3.858s] 167 tests run: 167 passed, 0 skipped` | PASS | saída de terminal desta sessão |
| 2 — IPC Tauri | `cargo fmt --manifest-path … --check`; `cargo clippy --manifest-path … --all-targets --locked -- -D warnings`; `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `fmt OK`; `cargo clippy: No issues found`; `cargo test: 33 passed (11 suites)` — 5 novos testes de `update_remote` (trim de nome/chaves e valores intactos, nome vazio e todas as chaves em branco com zero chamadas à ponte, quatro variantes de `StatusError` com mensagem única e sem vazamento, ponte ausente, endpoint inválido antes do update) | PASS | saída de terminal desta sessão |
| 3 — Check do frontend | `npm --prefix apps/desktop run check` | `COMPLETED 246 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS` | PASS | saída de terminal desta sessão |
| 4 — Testes unitários | `npm --prefix apps/desktop run test:unit` | `Test Files 13 passed (13)`; `Tests 74 passed (74)` — +4 desde os 70 da base (store: sucesso, falha sanitizada, nome vazio e parâmetros vazios; componente: botão de edição por remote) | PASS | saída de terminal desta sessão |
| 5 — E2E | `npm --prefix apps/desktop run test:e2e` | `33 passed` — +2: editor abre, envia `nounc=true`, sem erro e a linha permanece; falha simulada mostra `remotes-update-error` e mantém a linha | PASS | saída de terminal desta sessão |
| 6 — Sonda RC real isolada | `rclone rcd --rc-addr 127.0.0.1:38117 --rc-no-auth --config /tmp/<tmp>/rclone.conf`; `POST /config/create {"name":"probe","type":"local","parameters":{}}`; `POST /config/update {"name":"probe","parameters":{"nounc":"true"}}`; `POST /config/get {"name":"probe"}`; `POST /config/delete {"name":"probe"}`; `POST /config/listremotes` | create: `{}`; update: `{}`; get: `{"nounc":"true","type":"local"}`; delete: `{}`; listagem final: `{"remotes":[]}`; `pgrep` final: `no orphans`. Config sob `/tmp`, removido ao final; nenhuma credencial usada | PASS | saída de terminal desta sessão |
| 7 — UI com `?mock=1` | Playwright cobre o botão `remote-edit`, o editor `remote-edit-params`, o envio e o alerta `remotes-update-error` na falha; inspeção visual humana não executada | comportamento verificado por E2E determinístico; sem captura humana (ambiente headless, sem canal de upload de imagem no harness) | PASS (automatizado) | `apps/desktop/tests/e2e/remotes.spec.ts`; `docs/design-system/remotes-038-before.png` e `-after.png` |

## Notas de preenchimento

- Um passo só recebe PASS com saída observada; nenhum `[NV]` foi promovido por inferência.
- Sem imagem anexada: ambiente headless e o harness não expõe upload de imagem ao PR.
- Nenhum nome ou valor de parâmetro aparece em erro, log ou evidência; a sonda usa `local` e `nounc=true` (não secreto).
- O passo 6 registra `{}` de create/update/delete, `nounc` refletido em `/config/get`, lista final vazia, config sob `/tmp` e ausência de `rclone rcd` remanescente.
- `[NV]` remanescente: janela Tauri real, RC autenticado de produção, R4/R7, release e deploy.

## Capturas antes/depois (adicionadas em 2026-12-04, pós-merge)

- Antes: `docs/design-system/remotes-038-before.png` (base `587ece3`; criação+remoção, sem edição).
- Depois: `docs/design-system/remotes-038-after.png` (head `22ea4e6`; botão `Editar` e editor inline).
- Produzidas em Chromium headless com `?mock=1`, três remotes fixos (`alpha`/`s3`/`broken`) e captura do elemento `remotes-panel`; não houve inspeção visual humana.
- **Observação visual (não coberta por teste):** na largura do aside (~296 px CSS) a linha quebra e as ações (`Editar`/remover) caem para a segunda linha, com o nome truncado. O `flex-wrap` foi necessário para o editor ocupar a linha inteira, mas o resultado visual é apertado; candidato a correção de UI em ciclo próprio.
