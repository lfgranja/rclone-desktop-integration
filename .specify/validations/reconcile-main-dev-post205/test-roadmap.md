# Test Roadmap — reconcile-main-dev-post205

- **Slug**: `reconcile-main-dev-post205`
- **Data**: 2026-12-04
- **Alvo**: restaurar `main` como ancestral de `dev` após o merge humano do PR #205 (`main = d796cd6`) e herdar o branch preservado `docs/cycle-032-remotes-captures` (capturas antes/depois).
- **Superfície**: merge commit + PNGs de documentação; nenhum código de produto.

## Passos

1. `git merge-base --is-ancestor origin/main origin/dev` → exit 0 após o merge.
2. `git rev-list --left-right --count origin/main...origin/dev` → `0 N` (sem commits exclusivos de `main`).
3. `git diff origin/dev...HEAD --stat` → merge de topologia, 2 PNGs e docs de validação; nenhum arquivo de código.
4. Os URLs crus das capturas continuam `200 image/png` no commit herdado.
5. Gates SDD/secrets; CI do PR no head exato.

## Critério de aceite

- Topologia restaurada e capturas versionadas em `dev` (branch preservado deixa de ser necessário após o merge).
- Nenhum código de produto alterado; rollback por revert do merge.
