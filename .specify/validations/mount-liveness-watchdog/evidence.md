# Evidence — mount-liveness-watchdog (fatia P1: detecção)

- **Data**: 2026-12-23
- **Venue**: host local (Fedora 45); mount FUSE real de diretório local via
  `rclone` upstream 1.76.1; sem display.
- **Head de código**: branch `feature/024-mount-liveness-watchdog` (base
  `origin/dev = 9df9f11`).
- **Escopo desta entrega**: detecção por mount (domínio → DTO → painel) e o
  probe limitado. Ações (desmontar/remontar) e aviso in-app são o próximo
  incremento (P2/P3).

## Comandos e resultados `[EV]`

```text
cargo nextest run -p rclone-domain --locked
  → 177 passed, 0 skipped (7 unitários + 6 invariantes proptest novos de liveness)

cargo nextest run --workspace --locked
  → 422 passed, 8 skipped

cargo fmt --all -- --check            → limpo
cargo clippy --all-targets --locked -- -D warnings → No issues found

cargo check/clippy/test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
  → exit 0; test results 6 + 2 + 6 passed

npm --prefix apps/desktop run check
  → svelte-check found 0 errors and 0 warnings

npm --prefix apps/desktop run test:unit -- \
  src/lib/api/tests/vfs_health.spec.ts \
  src/lib/components/tests/vfs_health_panel.spec.ts \
  src/lib/stores/tests/vfs_health_store.spec.ts
  → 16 passed (9 + 2 + 5)

RCLONE_BIN=/usr/bin/rclone cargo test -p rclone-infra --locked \
  --test real_hung_mount -- --ignored
  → 1 passed (6.04 s)
```

## Prova ao vivo do mount travado `[EV]`

O teste `real_hung_mount` monta um diretório local com `rclone mount --rc`,
confirma que o mount saudável responde a `vfs/stats`, congela o processo com
`SIGSTOP` e mede o probe:

- mount saudável: `vfs/stats` responde `Ok`;
- mount paralisado: `vfs/stats` retorna `Err` e o tempo ficou abaixo de 8 s
  (teto rígido do transporte RC, 5 s, exposto como `RC_IO_TIMEOUT_MS`);
- o processo é retomado e encerrado no cleanup.

Isso fecha, no nível do probe, o SC-001/SC-004 da spec 024: um mount que não
responde é observável e a espera é limitada.

## Propriedades de domínio `[EV]`

`proptest` (6 propriedades): disconnect sempre vence; observação saudável e
rápida é `Responsive`; falha nunca é saudável; `StaleAfterResume` só depois de
uma retomada mais nova que o último sucesso; `Responsive` nunca alcança metade
do orçamento (arredondada para cima); a classificação é monotônica no tempo
decorrido. O limite com orçamento ímpar tem teste unitário próprio.

## Limites

- A UI não foi exercitada contra um mount travado real; a prova é do probe e
  do classificador, não de uma interação com a janela.
- `Disconnected` e `StaleAfterResume` são classificáveis e testados no domínio,
  mas a fiação no app (detecção de suspensão e de morte do daemon no meio do
  probe) é P2; nesta fatia o app produz `Responsive`/`Slow`/`Unresponsive`.
- O probe não tem cancelamento próprio: o teto é o timeout do transporte RC
  (5 s), e probes sequenciais de mounts travados podem somar essa espera.
- Ações de restart (desmontar/remontar com fila e opções) e aviso in-app
  (P2/P3) ficam para o próximo incremento.
- `[NV]`: gate remoto do PR até o run verde.

## Rollback

Reverter os commits da branch; nenhum estado do operador é tocado (o teste usa
mount próprio em diretório temporário).
