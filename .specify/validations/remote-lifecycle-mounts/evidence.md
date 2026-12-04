# Evidence — remote-lifecycle-mounts

- **Slug**: `remote-lifecycle-mounts`
- **Data**: 2026-12-04
- **Âncora**: base `dev @ 4fe0b29`; head do PR registrado após push.
- **Ambiente**: rustc 1.100.0, cargo-nextest 0.9.149, Node v22.23.1, Chromium Playwright, rclone v1.75.2.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | sonda real `POST /mount/listmounts` em `rclone rcd` vazio | `{"mountPoints":[]}` | PASS (shape vazio) |
| 0b | tentativa de mount real via `POST /mount/mount` (`local:` → `/tmp/...`) | HTTP 500 `failed to mount FUSE fs: fusermount: exit status 1` | `[NV]` (sem permissão FUSE no host) |
| 1 | `cargo nextest run --workspace --locked` | `163 tests run: 163 passed` (10 novos de mounts/lifecycle) | PASS |
| 2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 2 | `cargo fmt --all -- --check` | sem diff | PASS |
| 3 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | sem diff | PASS |
| 3 | `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `13 passed (7 suites)` | PASS |
| 4 | `npm run check` (apps/desktop) | `COMPLETED 239 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 4 | `npm run test:unit` | `Test Files 10 passed (10)` / `Tests 38 passed (38)` | PASS |
| 5 | `npx playwright test` (Vite 4173 manual) | `19 passed` (4 spec files, inclui `remotes.spec.ts` e o auto-refresh sem clique) | PASS |
| 6 | Chromium `?mock=1`, `setRemotes` gdrive/s3/broken; store agora carrega no mount e repete a cada 2 s (margem para o contrato de 5 s) | badges `CONECTADO`, `DESCONECTADO`, `INVÁLIDO`; captura `/tmp/remotes-lifecycle.png` (fora do git) | PASS |
| 7 | gates SDD (4) + secrets | 4 PASS; `secrets-hygiene: PASS (scanned 489, 0 findings)` | PASS |

## Semântica verificada

- `Connected` = existe mount em `/mount/listmounts` cujo `Fs` começa com `<remote>:` (comparação case-sensitive, nome não vazio).
- `Disconnected` = remote configurado, sem mount correspondente.
- `Invalid` = nome vazio.
- Nenhuma mutação RC, shell-out, credencial no IPC/log ou estado operacional persistido.

## TDD / RED

- Para a capacidade nova, o RED significativo é a ausência dos tipos/comando no baseline: os testes novos referenciam `MountEntry`/`project_remote_lifecycles`/`remote_lifecycles` e não compilam antes da implementação. O RED executável registrado no ciclo anterior (chunked) permanece o modelo para correções; aqui a falha pré-implementação é de compilação, não de asserção.

## `[NV]`

- Shape não vazio de `/mount/listmounts` em mount real (FUSE negado neste host); o fake usa o shape documentado (`Fs`/`MountPoint`).
- Janela Tauri real (o e2e usa `?mock=1`), R4/R7, release e deploy.
- Anexo de imagem no PR (upload manual).

## Agentic Code Review

- `AcrLifecycle204` (contexto limpo, modelo distinto): o diff commitado do head `0c39f45` foi considerado correto (semântica, parser, portas, UI, testes). Achados ficaram no hunk de auto-refresh adicionado durante a revisão:
  - **P2** — refreshes sobrepostos: `refresh()` não tinha single-flight e podia corromper `remotes`/`error`/`refreshing`. Corrigido: `runRefresh` compartilha `inFlight`, ticks e refresh manual fazem join.
  - **P3** — o poll de fundo acendia “Carregando remotes…” a cada 5 s. Corrigido: `startAutoRefresh` chama `runRefresh(false)`; só o refresh manual marca `refreshing`.
  - Lacunas de teste não bloqueantes (Fs `remote:` exato, múltiplos mounts do mesmo remote, Invalid via IPC) ficam registradas para o próximo ciclo.
- Reexecução após as correções: svelte-check 239/0/0; Vitest 38/38; Playwright 19/19.
