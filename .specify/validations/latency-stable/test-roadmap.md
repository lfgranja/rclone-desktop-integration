# Roteiro de testes — estabilização do instrumento de latência (ciclo 082)

- **Slug**: `latency-stable`
- **Origem**: decisão D1/B do SWE — estabilizar o instrumento para que R4-2/R4-3 tenham medição longa confiável.
- **Escopo**: `scripts/ci/latency_probe.sh` e `.specify/validations/latency-stable/`.
- **Consumidor**: decisão R4-1 (ressalva) e medições futuras de SC-001/007.
- **Pré-condições**: toolchain do gate; `XDG_RUNTIME_DIR` apontado para o diretório do probe.
- **Superfície**: janela Tauri real sob Xvfb (venue 2),RC fork falso, aquisição por projeção.
- **Rollback**: `git revert` do merge; nenhum código de produto muda.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `bash -n` + `LATENCY_ACQUIRE=bogus` | sintaxe OK; fail-fast antes do build | sim |
| 2 | `LATENCY_ACQUIRE=projection LATENCY_REPS=10` no orçamento 5 s | `PASS latency_probe ... p95=... budget=5s` | sim |
| 3 | `LATENCY_ACQUIRE=projection LATENCY_REPS=12 LATENCY_BUDGET=15` | distribuição da cauda com p95 | sim |
| 4 | `LATENCY_ACQUIRE=ocr` (fallback) | caminho legado continua funcionando | sim |
| 5 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |

**Orçamento**: o gate conserva 5 s. Qualquer valor superior usado nadiagnóstico está marcado como tal na evidência.
