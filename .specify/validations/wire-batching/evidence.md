# Evidence — wire-batching (ciclo 051, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --locked --test wire_batching_probe` (10k paths) | servidor fake observou **4 requisições**, 200 apresentados, ciclo em 79ms (`wire_batching 10k paths: requests=4 presented=200 elapsed=79.46ms`) | PASS |
| 2 | Mesmo comando (100 paths × 3 repetições) | 2 requisições/ciclo (6 total); 100 apresentados/ciclo; ciclos de 10,6–11,9ms — todos ≪5s | PASS |
| 3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + fmt | limpo sob pedantic (correção de imports `rclone_domain::service`) | PASS |
| 4 | `cargo nextest run --workspace --locked` | `169 tests run: 169 passed, 3 skipped` (167 anteriores + 2 novos do fio, não ignorados) | PASS |
| 5 | CI no head do PR | run 47613960940 PASS no head `62eb13c`; run 47615464688 FAIL (clippy `type_complexity` no teste novo — gate funcionando); run 47616212677 PASS 7m41s no head final `1187f3c` (merge `7edc839` em dev), com artefatos de smoke/instalação limpa | PASS |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers): médios corrigidos — servidor registra o tamanho de cada lote no fio (assertado `[50,50,50,50]` / `[50;6]`) e cada repetição asserta `retry_delays` vazio, fechando o mascaramento por sintéticos; deadline do servidor 20s→10s; rodada 2 veredito final `correct` (reexecução independente: 10k 4 req/200 apresentados/83,7ms; reps ~11ms; clippy limpo) | PASS |

Delimitação: o fake responde instantaneamente em loopback, então as latências são piso de transporte — p95 com mudança real no VFS (SC-001 formal) e com daemon real seguem `[NV]`. O que está provado no fio é a regra estrutural do SC-007 (≤4 consultas/ciclo, nunca 1-por-arquivo) atravessando `StatusService` → `HttpRcClient` → HTTP.
