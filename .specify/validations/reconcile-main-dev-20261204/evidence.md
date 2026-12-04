# Evidence — reconcile-main-dev-20261204

- **Slug**: `reconcile-main-dev-20261204`
- **Data**: 2026-12-04
- **Âncora**: `origin/main @ 0c40d89` (merge do PR #200 por `lfgranja` em 2026-12-03T23:31:49Z); `origin/dev @ 56272a9`.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | `git merge-base --is-ancestor origin/main origin/dev` (antes) | exit 1 → `MAIN_NOT_IN_DEV` | RED (topologia) |
| 0 | `git rev-list --left-right --count origin/main...origin/dev` | `1 0` | RED (main 1 à frente) |
| 1 | após o merge (PR #203) | `main=0c40d89` ancestral de `dev`; merge `4fe0b29`; `rev-list --left-right --count` = `0 3` | PASS |

## `[NV]`

- CI do PR no head exato; efeito de deploy em produção (não configurado).
