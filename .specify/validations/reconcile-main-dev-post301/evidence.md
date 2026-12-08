# Evidence — reconcile main → dev pós-PR #301

- **Data**: 2026-12-07
- **Âncora**: branch `docs/reconcile-post301` (merge de `origin/main` `d3ce6b7` sobre `d91ed2a`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | somente a linha de promoção em `.specify/memory/STATE.md` e este arquivo | PASS |
| 3 | gates SDD | PASS (checados na sessão) | PASS (local) |
| 4 | CI remota + ACR | observadas no PR | ver PR |
