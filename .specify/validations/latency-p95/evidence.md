# Evidência — p95 estatístico no probe de latência (ciclo 081)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev @ 8363f6d` · **Branch**: `feature/081-latency-p95`

| # | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|--------------|-----------------|-----------|---------|
| 1 | `bash -n scripts/ci/latency_probe.sh` | sintaxe OK | PASS | terminal |
| 2 | `LATENCY_REPS=4` / `abc` | `FAIL LATENCY_REPS=4 below the minimum of 5 samples` / `FAIL LATENCY_REPS must be an integer >= 5` | PASS | terminal |
| 3 | cálculo do percentil em amostra sintética | `n=10 min=1.58 p95=2.34 max=2.46` | PASS | terminal |
| 4 | `LATENCY_REPS=5 LATENCY_BUDGET=15` (observação da cauda) | `PASS latency_probe n=5 min=2.94 median=3.55 p95=4.62 max=4.64 budget=15s`; reps 2,99/2,94/4,53/4,64/3,55 s | PASS | `/tmp/opencode/lat-p95-5.log` |
| 5 | `LATENCY_REPS=10`, orçamento real 5 s | rep 1 = 4,60 s; **rep 2 = 6,97 s → `FAIL ... exceeds 5s budget`** | FAIL (achado real) | `/tmp/opencode/lat-p95.log` |
| 6 | `LATENCY_REPS=12`, orçamento 15 s | reps 6,31/4,74; **rep 3: painel não mostrou `local`**; OCR via `REMOTEONLY` com `state.txt=local`, `app.log` vazio | `blocked` | `/tmp/opencode/lat-p95-full.log` |
| 7 | `bash scripts/ci/latency_probe.sh` (defaults, orçamento 5 s) | **rep 1: painel não mostrou `remote`**; `state.txt=remote`, OCR preso em `LOCALAVAILABLE` no crop (`/tmp/rclone-latency-probe.xbVuJE/poll-crop.png`) | `blocked` | `/tmp/opencode/lat-default5.log` |
| 8 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## Leitura honesta

- A amostra histórica de 3 repetições (máx 2,46 s) **não sustentava** a alegação de p95 ≤ 5 s:
  com 10 repetições apareceu uma transição de **6,97 s**. A proposta de R4-1 deve ser corrigida
  com este dado, não com a amostra pequena.
- A medição com 5 repetições bem-sucedida (`p95=4,62 s`) ocorreu com orçamento de 15 s (usado
  só para observar a cauda); tentativas com o orçamento real de 5 s falharam por **OCR preso**
  no estado anterior, não por latência medida. Portanto o p95 no head do PR está
  `evidence_status: blocked` — não há PASS observado com os defaults do gate.
- O orçamento do probe permanece **5 s** no gate; os 15 s acima foram apenas observação da cauda.
- O gate continua **max-based**: a checagem rígida por amostra falha antes do bloco estatístico;
  p95 é reportado e verificado ao final, mas não é o critério decisivo (ACR M1).
- Com n=5, p95 recebe peso 0,8 da pior amostra: valor **provisório**, não evidência estatística
  robusta (ACR M3).

## Oportunidade de automação (escalonamento §7a)

Tornar a aquisição determinística: esperar por condição no OCR com crop ancorado ao widget,
reiniciar o app entre repetições, ou ler o DTO pelo IPC em vez de screenshot. Até lá, amostras
longas e até a execução com defaults são `blocked` neste host — não é falha do produto
demonstrada, é limitação do instrumento de medição.

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high. Corrigidos:
  - **M1** — declarado que o gate permanece max-based e p95 é reportado/verificado ao final.
  - **M2** — roadmap corrigido: CI roda o **default 5**, não 10; corrida longa é opt-in `blocked`.
  - **M3** — p95 rotulado provisório; comentário no script e nota no roadmap.
  - **L4** — tentativa de execução com defaults registrada acima (linha 7), sem PASS forjado.
  - **L5** — linha PASS mantém `reps=` e `max_change_to_panel=` para compatibilidade.
  - **L6** — comparado o valor arredondado, com raw value na mensagem de falha (ver script).
