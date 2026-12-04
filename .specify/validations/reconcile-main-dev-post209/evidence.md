# Evidence — reconcile-main-dev-post209

- **Slug**: `reconcile-main-dev-post209`
- **Data**: 2026-12-04
- **Âncora**: `origin/main @ c4fc7a8` (merge do PR #209 por `lfgranja` em 2026-12-04T02:34:50Z); `origin/dev @ 5e50cce`.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | `git merge-base --is-ancestor origin/main origin/dev` (antes) | exit 1; `rev-list --left-right --count` = `1 0` | RED (topologia) |
| 1 | após o merge deste PR | ver bloco final do ciclo | A VERIFICAR |

## `[NV]`

- CI do PR no head exato; efeito de deploy em produção (não configurado).
