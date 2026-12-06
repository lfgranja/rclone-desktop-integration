# Evidence — wire-batching (ciclo 051, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --locked --test wire_batching_probe` (10k paths) | servidor fake observou **4 requisições**, 200 apresentados, ciclo em 79ms (`wire_batching 10k paths: requests=4 presented=200 elapsed=79.46ms`) | PASS |
| 2 | Mesmo comando (100 paths × 3 repetições) | 2 requisições/ciclo (6 total); 100 apresentados/ciclo; ciclos de 10,6–11,9ms — todos ≪5s | PASS |
| 3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + fmt | limpo sob pedantic (correção de imports `rclone_domain::service`) | PASS |
| 4 | `cargo nextest run --workspace --locked` | `169 tests run: 169 passed, 3 skipped` (167 anteriores + 2 novos do fio, não ignorados) | PASS |
| 5 | CI no head do PR | a observar no head exato antes do merge | `[NV]` até o run |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers): médios corrigidos — servidor registra o tamanho de cada lote no fio (assertado `[50,50,50,50]` / `[50;6]`) e cada repetição asserta `retry_delays` vazio, fechando o mascaramento por sintéticos; deadline do servidor 20s→10s | PASS |

Delimitação: o fake responde instantaneamente em loopback, então as latências são piso de transporte — p95 com mudança real no VFS (SC-001 formal) e com daemon real seguem `[NV]`. O que está provado no fio é a regra estrutural do SC-007 (≤4 consultas/ciclo, nunca 1-por-arquivo) atravessando `StatusService` → `HttpRcClient` → HTTP.
