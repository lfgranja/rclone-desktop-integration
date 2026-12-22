# Test roadmap: 021 file-tools

**Escopo**: ferramentas read-only e revogação de link (spec 021).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...`.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (modelo do relatório, medida e linhas de hash; documento nunca inventado).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de check/hashsum/size/publiclink-unlink com paths e corpos fixados; linhas malformadas rejeitadas).
3. **Ao vivo**: sonda do fork confirma os métodos e as formas reais `[EV]` (`sources/rc-endpoints.md`).
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store das ferramentas), `test:e2e -- tests/e2e/remotes.spec.ts` (relatório real e revogação confirmada).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Domínio (relatório), infra (adapter), ponte Tauri (4 comandos), store e painel.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nada persiste.
