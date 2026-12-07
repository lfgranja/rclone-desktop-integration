# Evidence — reconcile main → dev pós-PR #294

- **Data**: 2026-12-07
- **Âncora**: branch `docs/reconcile-post294` (merge de `origin/main` sobre `7ba335d`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | somente a linha de promoção em `.specify/memory/STATE.md` e este arquivo de evidência | PASS |
| 3 | gates SDD | PASS (checados na sessão) | PASS (local) |
| 4 | CI remota + ACR | observadas no PR | ver PR |

## Contexto

- PR #294 (`dev → main`, ciclo 058) fundido pelo SWE; `main...dev = 1 5` antes da reconciliação.
- PR #295 (UI de integrações) e #296 (nota) fundidos em `dev` nesta sessão.
