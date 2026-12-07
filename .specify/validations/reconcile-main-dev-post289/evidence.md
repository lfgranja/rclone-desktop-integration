# Evidence — reconcile main → dev pós-PR #289

- **Data**: 2026-12-07
- **Âncora**: branch `docs/reconcile-post289` (merge de `origin/main` @ `a059aaa` sobre `7b2dde5`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | `.specify/memory/STATE.md` (+1 linha) + esta pasta | PASS |
| 3 | SDD/task-id/converge/DAG | PASS (gates baratos) | PASS (local) |
| 4 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Contexto

- PR #289 (`dev → main`, ciclo 057) foi fundido pelo SWE às 2026-12-07T08:19:28Z (`a059aaa`, head `4dcf17c`) **antes** dos merges #291/#292 desta sessão, deixando `main` 1 commit à frente de `dev` (`main...dev = 1 0`).
- Esta reconciliação precede a promoção do ciclo 058 (#291 núcleo de ativação + #292 nota).
