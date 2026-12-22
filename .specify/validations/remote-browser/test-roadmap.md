# Test roadmap: 020 remote-browser

**Escopo**: navegador e operações de remote (spec 020).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a sonda.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (guard de caminho: nunca escapa, idempotente; habilitação por feature; destrutivas marcadas).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de list/stat/mkdir/movefile/delete/sync-copy com paths e corpos fixados; entradas malformadas omitidas).
3. **Ao vivo**: sonda do fork confirma os seis endpoints `[EV] 2026-12-21`.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store do navegador), `test:e2e -- tests/e2e/remotes.spec.ts` (navegar, armar e executar o apagar).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Domínio (guard), infra (adapter), ponte Tauri (5 comandos), store e painel do navegador.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nada persiste.
