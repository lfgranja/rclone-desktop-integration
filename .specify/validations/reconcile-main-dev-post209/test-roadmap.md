# Test Roadmap — reconcile-main-dev-post209

- **Slug**: `reconcile-main-dev-post209`
- **Data**: 2026-12-04
- **Alvo**: restaurar `main` como ancestral de `dev` após o merge humano do PR #209 (`main = c4fc7a8`).
- **Superfície**: merge commit; nenhum código de produto.

## Passos

1. `git merge-base --is-ancestor origin/main origin/dev` → exit 0 após o merge.
2. `git rev-list --left-right --count origin/main...origin/dev` → `0 N` (sem commits exclusivos de `main`).
3. `git diff origin/dev...HEAD --stat` → somente docs de validação; árvore de produto idêntica à de `dev`.
4. Gates SDD/secrets; CI do PR no head exato.

## Critério de aceite

- Topologia restaurada; nenhum arquivo de código alterado; rollback por revert do merge.
