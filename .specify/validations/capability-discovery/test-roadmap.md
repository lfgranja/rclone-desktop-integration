# Test roadmap: 019 capability-discovery

**Escopo**: mapa de capacidades do daemon e dos remotes consumido pela UI (spec 019).
**Pré-condições**: toolchain do repositório; fork pinado para a sonda.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (fail-open: vazio nunca esconde; conhecido esconde só o ausente; proptest).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de `rc/list` e `operations/fsinfo` com paths fixados; feature só com `true`; nome ausente = indisponível).
3. **Ao vivo**: `rc/list` devolve `commands[].Path` e `operations/fsinfo` devolve `Features`/`Hashes` no fork `[EV]`.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store de capacidades), `test:e2e` quando houver cenário de mock.
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comandos Tauri, cliente TS, store de capacidades e consumidores (transferências, provedor, perfil).

## Automação

Passos 1–2 e 5 em testes; 3 é sonda registrada; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nada persiste (o mapa vale a sessão).
