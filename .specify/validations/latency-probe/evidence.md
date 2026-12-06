# Evidence — latency-probe (ciclo 052, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| Sonda | fake fork flip + OCR polling manual (protótipo em `/tmp`) | transições local→remoto refletidas em 3,80s / 3,63s / 4,45s (3 reps) | PASS (viabilidade) |
| 1 | `bash -n scripts/ci/latency_probe.sh` + corrida completa `SMOKE_OUT=/tmp/opencode/latency052c` | `PASS rep1 3.19s`, `rep2 2.76s`, `rep3 3.17s`, `max_change_to_panel=3.19s budget=5s` | PASS |
| 2 | Inspeção do screenshot final (`latency-shot.png`) | painel com entradas do mount e badges do estado remoto pós-flip | PASS |
| 3 | Primeira versão com OCR full-frame | rep3 mediu 5,40s (falha honesta) — overhead de OCR ~1s/poll identificado; correção: OCR só no crop do painel (sem resize, que degradava a leitura) + cadência 0,25s | PASS (medição corrigida, orçamento intacto) |
| 4 | Gates baratos (sintaxe, SDD, secrets) | a registrar no fechamento | `[NV]` até lá |
| 5 | CI no head do PR (step novo + artefato do screenshot) | a observar no head exato antes do merge | `[NV]` até o run |
| ACR | revisão independente em sessão distinta | a registrar no PR | `[NV]` até o parecer |

Delimitação: o tempo medido inclui o ciclo de polling de 2s do app, a cadência de captura do probe (0,25s + import/OCR do crop) e o render — é um teto honesto para mudança→visualização contra fake instantâneo. O p95 formal do SC-001 (≥3 repetições é atendido aqui como 3 flips; distribuição/VFS real) e a parte overlay seguem `[NV]`.
