# Test roadmap: 022 bwlimit

**Escopo**: limite de banda em runtime pelo painel (spec 022).
**Pré-condições**: toolchain do repositório; fork pinado para a sonda.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (parser do rate: binário, `UP:DOWN`, `off`; proptest: aceito nunca inválido e idempotente).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contrato de `core/bwlimit`: consulta com corpo vazio, aplicação com `rate`, campos sempre lidos juntos).
3. **Ao vivo**: `core/bwlimit` no fork devolve `{rate, bytesPerSecond, bytesPerSecondTx, bytesPerSecondRx}` e canonicaliza (`1M` → `1Mi`) `[EV]`.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store: consulta uma vez, aplica, falha limpa).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comandos Tauri, cliente TS, store de transferências e painel.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nada persiste (o limite vale até o daemon reiniciar).
