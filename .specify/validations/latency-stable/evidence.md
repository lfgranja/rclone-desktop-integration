# Evidência — estabilização do instrumento de latência (ciclo 082)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev @ b9c068d` · **Branch**: `feature/082-latency-stable`
- **Decisão do SWE (D1, A+B)**: aprovar R4-1 com ressalva datada; estabilizar o instrumento no próximo ciclo.

| # | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|--------------|-----------------|-----------|---------|
| 1 `[EV]` | `bash -n scripts/ci/latency_probe.sh` (2026-12-09T20:24Z) | sintaxe OK | PASS | terminal |
| 2 `[EV]` | `LATENCY_ACQUIRE=bogus` (2026-12-09T20:24:12Z) | `FAIL LATENCY_ACQUIRE must be projection or ocr` (fail-fast, antes do build) | PASS | terminal |
| 3 `[EV]` | `LATENCY_ACQUIRE=projection LATENCY_REPS=10` (2026-12-09T20:31–20:32Z, orçamento 5 s) | reps 1–7: 1,34/1,91/1,96/1,69/1,83/1,93/1,18 s; **rep 8: 5,89 s → FAIL exceeds 5s budget** | FAIL (cauda observada) | `/tmp/opencode/lat-projection.log` |
| 4 `[EV]` | `LATENCY_ACQUIRE=projection LATENCY_REPS=12 LATENCY_BUDGET=15` (2026-12-09T20:33–20:34Z, diagnóstico da cauda) | `PASS latency_probe n=12 min=1.36 median=1.73 p95=2.10 max=2.16 reps=12 max_change_to_panel=2.16s budget=15s` | PASS (diagnóstico) | `/tmp/opencode/lat-projection-tail.log` |
| 5 `[EV]` | `LATENCY_ACQUIRE=projection LATENCY_REPS=10` (2026-12-09T20:34–20:35Z, orçamento real 5 s) | `PASS latency_probe n=10 min=1.55 median=1.89 p95=2.08 max=2.10 reps=10 max_change_to_panel=2.1s budget=5s` | PASS | `/tmp/opencode/lat-projection-confirm.log` |
| 6 `[EV]` | leitor com schema/TTL/roots simulados (2026-12-09) | `fresh -> RemoteOnly`; `expired/future/schema -> ""`; `out_of_roots -> ""` | PASS | terminal |
| 7 `[EV]` | `LATENCY_ACQUIRE=projection LATENCY_REPS=10` após as correções da ACR (2026-12-09T20:39–20:40Z, orçamento real 5 s) | `PASS latency_probe n=10 min=1.45 median=1.85 p95=2.15 max=2.21 reps=10 max_change_to_panel=2.21s budget=5s` | PASS | `/tmp/opencode/lat-final.log` |
| 8 `[NV]` | Gate completo do PR | pendente | pendente | `gh pr checks` |

## Leitura honesta

- O instrumento deixou de estar `blocked`: a aquisição via projeção (`overlay-projection.json`,
  escrito pelo próprio app a cada ciclo de status, ADR 0005) acompanhou 12 transições seguidas
  sem OCR preso. O fallback OCR segue disponível via `LATENCY_ACQUIRE=ocr`.
- A cauda de **5,89 s** na rep 8 da primeira corrida é real e permanece registrada: não foi
  atribuída a erro de medição sem prova. As corridas seguintes ficaram entre 1,18 e 2,21 s,
  com p95 2,08–2,15 s. O orçamento do gate continua 5 s; o valor 15 s aparece apenas na
  corrida diagnóstica de cauda, marcado como tal.
- Consequência para R4-1: a ressalva da aprovação deve dizer que SC-001 tem p95 **2,15 s**
  em amostra estável de 10 (2,10 s em 12), com **uma transição de 5,89 s** observada em
  corrida anterior — acima do limite pontual. Nada de "praticamente feito".

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high. Corrigidos:
  - **M1** — o leitor da projeção agora valida `schemaVersion == 1`, `generatedAtMs <= now <= expiresAtMs`
    e `roots` antes de aceitar um estado (ADR 0005: stale/futuro/fora dos roots = sem badge).
  - **M2** — `rm -f "$PROJECTION"` no início: o retry da CI (`SMOKE_OUT` compartilhado) não reaproveita
    snapshot da tentativa anterior.
  - **L3** — rótulos `[EV]`/`[NV]` e timestamps nas linhas da tabela.
