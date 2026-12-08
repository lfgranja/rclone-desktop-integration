# Evidence — reconcile main → dev pós-PR #323

- **Âncora**: `docs/reconcile-post323` (merge de `origin/main` `1254f9d` sobre `e399c08`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | só a linha de promoção em STATE e este arquivo | PASS |
