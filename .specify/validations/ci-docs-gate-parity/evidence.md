# Evidência — paridade dos gates de docs no CI (ciclo 076)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev` (`e549758`) · **Branch**: `feature/076-ci-docs-gate-parity`

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | `classify_changes.sh --self-test` | `SELF-TEST: PASS` com 22 casos, incluindo `full (docs/tool)`, `full (docs/data.json)`, `full (specs/001-x/example.rs)`, `full (docs/Tool.SH)`, `docs-only (docs/notes.webp)` | PASS | terminal |
| 2 | `sh scripts/ci/docs_gates.sh` | `sdd-completeness: PASS`; `work-order-dag: PASS (40 tasks, 62 edges)`; `task-id-uniqueness: PASS`; `converge-append-only: PASS (2 baselined)`; rc=0 | PASS | terminal |
| 3 | `verify.sh` | `sh scripts/ci/docs_gates.sh` substitui as 4 linhas python | PASS | `git diff verify.sh` |
| 4 | `ci.yml` | passo leve chama `sh scripts/ci/docs_gates.sh` | PASS | `git diff .github/workflows/ci.yml` |
| 5 | Parse YAML | `jobs: changes, verify_light, verify_heavy, verify` | PASS | terminal |
| 6 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high/medium.
- Low L1 corrigido: a denylist de extensões foi invertida para allowlist de conteúdo inerte
  (`md/txt/rst/adoc/png/webp/jpg/jpeg/svg/pdf/LICENSE`) e o bit executável força `full`;
  casos de self-test adicionados para extensãoless, `.json`, `.rs`, caixa alta e asset.
- Nota aceita: `docs_gates.sh` precisa ser commitado junto (é o que este PR faz).
