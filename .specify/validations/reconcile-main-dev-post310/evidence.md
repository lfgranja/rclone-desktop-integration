# Evidence — reconcile main → dev pós-PR #310

- **Data**: 2026-12-08
- **Âncora**: branch `docs/reconcile-post310` (merge de `origin/main` `dd2573c` sobre `b57d483`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | somente a linha de promoção em `.specify/memory/STATE.md` e este arquivo | PASS |
| 3 | gates SDD | PASS (checados na sessão) | PASS (local) |
