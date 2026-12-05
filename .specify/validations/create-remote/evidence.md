# Evidence — create-remote

- **Slug**: `create-remote`
- **Data**: 2026-12-04
- **Âncora**: worktree `.specify/queue/worktrees/create-remote`, branch `feature/037-create-remote`, base `dev @ faa009e`; head do PR registrado após o push.
- **Ambiente**: rustc 1.100.0 (toolchain fixada), cargo-nextest 0.9.149, Node 22, Chromium do Playwright 1.65.1, `rclone v1.75.2` (Fedora 44).
- **Contrato**: `create_remote` (`{ name, provider, parameters }`, retorno unit); `name` e `provider` aparados; `parameters` encaminhados sem alteração; `"remote name is required"` para nome vazio/só espaços, antes da ponte; `"remote provider is required"` para provedor vazio/só espaços, antes da ponte; `"RC endpoint configuration is invalid"` para endpoint inválido/sem ponte; `"unable to create rclone remote"` para falha da ponte/RC; sem endpoint, credencial, nome ou valor de parâmetro em erro.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência de captura |
|---|---|---|---|---|
| 1 — Workspace Rust | `cargo nextest run --workspace --locked` | `Summary [3.449s] 167 tests run: 167 passed, 0 skipped` | PASS | saída de terminal desta sessão |
| 2 — IPC Tauri | `cargo fmt --manifest-path … --check`; `cargo clippy --manifest-path … --all-targets --locked -- -D warnings`; `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `fmt OK`; `cargo clippy: No issues found`; `cargo test: 28 passed (10 suites)` — 5 novos testes de `create_remote` (trim e encaminhamento exato de parâmetros, nome/provedor em branco com zero chamadas à ponte, quatro variantes de `StatusError` com mensagem única e sem valor de parâmetro, ponte ausente, endpoint inválido antes da criação) | PASS | saída de terminal desta sessão |
| 3 — Check do frontend | `npm --prefix apps/desktop run check` | `COMPLETED 246 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS` | PASS | saída de terminal desta sessão |
| 4 — Testes unitários | `npm --prefix apps/desktop run test:unit` | `Test Files 13 passed (13)`; `Tests 70 passed (70)` — +7 desde os 63 da base (store: sucesso, falha, rascunho vazio, sanitização e sobreposição redigida do mais longo para o mais curto; componente: formulário SSR e alerta de criação) | PASS | saída de terminal desta sessão |
| 5 — E2E | `npm --prefix apps/desktop run test:e2e` | `31 passed` — +2: criação preenche nome/tipo, envia e a linha aparece sem reload; falha simulada mostra `remotes-create-error` e não cria linha | PASS | saída de terminal desta sessão |
| 6 — Sonda RC real isolada | `rclone rcd --rc-addr 127.0.0.1:38107 --rc-no-auth --config /tmp/<tmp>/rclone.conf`; `POST /config/create {"name":"probe","type":"local","parameters":{}}`; `POST /config/listremotes`; `POST /config/delete {"name":"probe"}`; `POST /config/listremotes` | create: `{}`; listagem: `{"remotes":["probe"]}`; delete: `{}`; listagem final: `{"remotes":[]}`; `pgrep` final: `no orphans`. Config sob `/tmp`, removido ao final; nenhuma credencial usada | PASS | saída de terminal desta sessão |
| 7 — UI com `?mock=1` | Playwright cobre o formulário `remote-create-form` (nome, provedor, parâmetros `chave=valor`), criação com sucesso e alerta `remotes-create-error` na falha; nome/provedor vazio é coberto por teste de store (sem chamada ao cliente), não por e2e; inspeção visual humana não executada | comportamento verificado por E2E determinístico e teste de store; sem captura humana (ambiente headless, sem canal de upload de imagem no harness) | PASS (automatizado) | `apps/desktop/tests/e2e/remotes.spec.ts`; `apps/desktop/src/lib/stores/tests/remotes_store.spec.ts`; `docs/design-system/remotes-037-before.png` e `-after.png` |

## Notas de preenchimento

- Um passo só recebe PASS com saída observada registrada; nenhum `[NV]` foi promovido por inferência.
- A coluna “Referência de captura” aponta para a saída de terminal desta sessão; não há imagem anexada porque o ambiente é headless e o harness não expõe upload de imagem ao PR.
- Nenhum nome ou valor de parâmetro aparece em erro, log ou evidência; a sonda usa `local` com `parameters:{}`.
- O passo 6 registra explicitamente: `{}` de `/config/create`, presença de `"probe"` na listagem, `{}` de `/config/delete`, listagem final vazia, `--config` sob `/tmp` e ausência de `rclone rcd` remanescente.
- `[NV]` remanescente: janela Tauri real, RC autenticado de produção, R4/R7, release e deploy.

## Capturas antes/depois (adicionadas em 2026-12-04, pós-merge)

- Antes: `docs/design-system/remotes-037-before.png` (base `faa009e`; painel com remoção, sem formulário).
- Depois: `docs/design-system/remotes-037-after.png` (head `c5bded5`; formulário “Adicionar remote”).
- Produzidas em Chromium headless com `?mock=1`, três remotes fixos (`alpha`/`s3`/`broken`) e captura do elemento `remotes-panel`; não houve inspeção visual humana.
