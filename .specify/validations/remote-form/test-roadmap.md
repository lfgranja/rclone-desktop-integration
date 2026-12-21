# Test roadmap: 018 remote-form

**Escopo**: formulário dinâmico de remote a partir do schema do daemon (spec 018).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a sonda.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (mapeamento de tipo, montagem do payload, proptest: só anunciados, sem vazios, trim).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contrato de `config/providers` com path fixado; opção sem nome descartada; provedor ausente = indisponível).
3. **Ao vivo**: sonda do fork devolve 69 provedores e as opções do s3 com tipos, obrigatoriedade e exemplos `[EV]`.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (validador, store e componente), `test:e2e -- tests/e2e/remotes.spec.ts` (formulário tipado envia os parâmetros).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comando Tauri, cliente TS, store e formulário no `RemoteManager`.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda registrada; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nada persiste (sem perfil salvo, nenhuma configuração é escrita).
