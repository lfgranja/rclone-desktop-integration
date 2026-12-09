# Evidência — repaginação CI/CD path-aware (ciclo 074)

- **Issue**: [#329](https://github.com/lfgranja/rclone-desktop-integration/issues/329)
- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Data de abertura**: 2026-12-09 (UTC)

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | Parse YAML + grafo de jobs | `jobs: changes, verify_light, verify_heavy, verify`; `verify` needs `[changes, verify_light, verify_heavy]`, `if: always()`, name `verify.sh (MDMV satellite gate)` | PASS | terminal colado no PR |
| 2 | `classify_changes.sh --self-test` | `SELF-TEST: PASS` | PASS | terminal |
| 3 | Tabela-verdade do agregador | `success/success/skipped → PASS`; `success/skipped/success → PASS`; `success/success/failure → FAIL`; `success/skipped/skipped → FAIL`; `failure/skipped/skipped → FAIL`; `success/skipped/cancelled → FAIL`; `success/failure/success → FAIL` | PASS | terminal |
| 4 | PR shared (este ciclo) | a preencher | pendente | `gh pr checks` |
| 5 | PR docs-only | a preencher | pendente | `gh pr checks` |
| 6 | PR com falha plantada | a preencher | pendente | `gh pr checks` |
| 7 | Push pós-merge em `dev` | a preencher | pendente | `gh run list` |

## Baseline (item 1 da instrução)

- 30 runs de PR do `ci.yml` analisados em 2026-12-08: **p50 8,7 min**, p90 15,3 min,
  min 2,4, max 36,2 (runner-minutes/PR ≈ 8,7, um runner por run).
- Repositório público (`private=false`), `dev` sem proteção e sem ruleset: nenhum
  contexto requerido existe hoje; o nome histórico do job é preservado ainda assim.
