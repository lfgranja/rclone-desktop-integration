# Evidence — reconcile-main-dev-post205

- **Slug**: `reconcile-main-dev-post205`
- **Data**: 2026-12-04
- **Âncora**: `origin/main @ d796cd6` (merge do PR #205 por `lfgranja` em 2026-12-04T01:29:44Z); `origin/dev @ f18e630`; capturas no commit `fbd53c4`.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | `git merge-base --is-ancestor origin/main origin/dev` (antes) | exit 1; `rev-list --left-right --count` = `1 0` | RED (topologia) |
| 0 | `curl` nas duas capturas no commit `fbd53c4` | `200 image/png` | PASS |
| 1 | após o merge deste PR | ver bloco final do ciclo | A VERIFICAR |

## `[NV]`

- CI do PR no head exato; efeito de deploy em produção (não configurado).
