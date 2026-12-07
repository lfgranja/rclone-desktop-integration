# Evidence — reconcile main → dev pós-PR #298

- **Data**: 2026-12-07
- **Âncora**: branch `docs/reconcile-post298` (merge de `origin/main` `3b553b0` sobre `f116772`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | somente a linha de promoção em `.specify/memory/STATE.md` e este arquivo | PASS |
| 3 | gates SDD | PASS (checados na sessão) | PASS (local) |
| 4 | CI remota + ACR | observadas no PR | ver PR |

## Contexto

- PR #298 (`dev → main`, ciclo 059) fundido pelo SWE (`3b553b0`); `main...dev = 1 3` antes.
- PR #299 (harness de regressão) fundido em `dev` como `f116772`.
