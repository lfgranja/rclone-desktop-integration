# Test Roadmap — reconcile-main-dev-20261204

- **Slug**: `reconcile-main-dev-20261204`
- **Data**: 2026-12-04
- **Alvo**: restaurar a topologia `main` ancestral de `dev` após o merge humano do PR #200 (`main = 0c40d89`, merge de `dev = 56272a9`).
- **Superfície**: merge commit/topologia; nenhum código de produto.

## Passos

1. `git merge-base --is-ancestor origin/main origin/dev` → exit 0 após o merge.
2. `git rev-list --left-right --count origin/main...origin/dev` → `0 N` (main sem commits exclusivos).
3. `git diff origin/dev...<head>` → somente docs de validação; árvore de produto idêntica à de `dev`.
4. Gates SDD/secrets; CI do PR no head exato.

## Critério de aceite

- `main` volta a ser ancestral de `dev`; nenhum arquivo de código alterado.
- CI verde; rollback por revert do merge em `dev` (não recomendado, reabre a topologia).
