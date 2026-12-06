# Test Roadmap — reconcile main → dev pós-PR #273

- **Slug**: reconcile-main-dev-post273
- **Tipo**: GOVERNANÇA (reconciliação de topologia; na base do merge, a árvore de `main` é idêntica à de `dev` em `e17decb` — o `origin/dev` corrente já inclui o PR #274, disjunto)
- **Âncora**: branch `docs/reconcile-post273` @ merge de `origin/main` (`bac634b`, PR #273) sobre `e17decb`

## Passos

1. **Ancestralidade** — após o merge: `git merge-base --is-ancestor origin/main HEAD` → exit 0; `git rev-list --left-right --count origin/main...HEAD` → `0 N`.
2. **Árvore** — `git diff origin/dev...HEAD --stat` (três pontos, contra a merge-base `e17decb`) → somente a nota de estado em `.specify/memory/STATE.md` e esta pasta de validação; nenhum arquivo de produto muda (a árvore de `main` no merge do #273 é a própria árvore de `dev` em `e17decb`; os 7 arquivos do #274 estão no lado `dev` atual, disjuntos, e combinam limpo no merge).
3. **Gates baratos** — SDD completeness, task-id uniqueness, converge append-only, DAG self-test → PASS.
4. **CI remota** — `verify.sh` verde no head exato do PR antes do merge em `dev`.

## Rollback

Reverter o merge de reconciliação restaura exatamente o estado anterior (`dev` sem o merge commit); nenhum efeito colateral.
