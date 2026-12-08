# Evidence — reconcile main → dev pós-PR #320

- **Âncora**: `docs/reconcile-post320` (merge de `origin/main` `a2afc89` sobre `a0462b9`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | só a linha de promoção em STATE e este arquivo | PASS |
