# Test Roadmap — reconcile main → dev pós-PR #282 (+ nota do ciclo 056)

- **Slug**: reconcile-main-dev-post282
- **Tipo**: GOVERNANÇA (reconciliação de topologia + nota de estado)
- **Âncora**: branch `docs/state-fecha-ciclo-056` @ merge de `origin/main` (merge do #282) sobre `a3b5bba`

## Passos

1. **Ancestralidade** — `git merge-base --is-ancestor origin/main HEAD` → exit 0; `git rev-list --left-right --count origin/main...HEAD` → `0 N`.
2. **Árvore** — `git diff a3b5bba HEAD -- . ':(exclude).specify/memory/STATE.md' ':(exclude).specify/validations/reconcile-main-dev-post282'` → vazio (a árvore de `main` é a de `dev` em `95f9a03`, ancestral).
3. **Gates baratos** — SDD completeness, task-id, converge append-only, DAG self-test → PASS.
4. **CI remota** + ACR independente no head exato antes do merge em `dev`.

## Rollback

Reverter o merge restaura a topologia anterior; nenhum efeito colateral.
