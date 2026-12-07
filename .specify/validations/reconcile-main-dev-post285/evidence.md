# Evidence — reconcile main → dev pós-PR #285

- **Data**: 2026-12-07
- **Âncora**: branch `docs/reconcile-post285` (merge de `origin/main` @ `b8501ae` sobre `6530a93`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | `.specify/memory/STATE.md` (+1 linha) + esta pasta | PASS |
| 3 | SDD/task-id/converge/DAG | PASS (gates baratos) | PASS (local) |
| 4 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Contexto

- PR #285 (`dev → main`, ciclo 056) fundido pelo SWE como `b8501ae`, deixando `main` 1 commit à frente de `dev`.
- PR #286 (detecção de capacidade, ciclo 057) fundido em `dev` como `6530a93` antes desta reconciliação.
