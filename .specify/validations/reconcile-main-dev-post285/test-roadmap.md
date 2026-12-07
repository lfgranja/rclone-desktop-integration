# Test Roadmap — reconcile main → dev pós-PR #285

- **Slug**: reconcile-main-dev-post285
- **Tipo**: GOVERNANÇA (reconciliação de topologia)
- **Âncora**: branch `docs/reconcile-post285` @ merge de `origin/main` (`b8501ae`) sobre `6530a93`

## Passos

1. **Ancestralidade** — `git merge-base --is-ancestor origin/main HEAD` → exit 0.
2. **Árvore** — `git diff origin/dev...HEAD --stat` → somente a linha de promoção no bloco corrente de `.specify/memory/STATE.md` e esta pasta.
3. **Gates baratos** — SDD completeness, task-id, converge append-only, DAG self-test → PASS.
4. **CI remota** + ACR independente no head exato antes do merge em `dev`.

## Rollback

Reverter o merge restaura a topologia anterior.
