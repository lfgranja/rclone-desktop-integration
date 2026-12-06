# Evidence — reconcile main → dev pós-PR #273

- **Data**: 2026-12-06 (sessão do ciclo 054)
- **Âncora**: branch `docs/reconcile-post273` (merge de `origin/main` @ `bac634b` sobre `e17decb`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 (verificado após o merge, antes do push) | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | Somente `.specify/memory/STATE.md` (nota do topo) + `.specify/validations/reconcile-main-dev-post273/`; merge commit sem mudança de árvore | PASS |
| 3 | gates baratos (SDD/task-id/converge/DAG) | `sdd-completeness: PASS (spec_dirs=2 gaps=0 baselined=0)`; `task-id-uniqueness: PASS (duplicates=0)`; `converge-append-only: PASS (files=2 baselined=2)`; `self-test: PASS (7/7)` — rerodados no head do PR (saída colada na sessão e no comentário de fixes) | PASS (local) |
| 4 | CI remota `verify.sh` | `[NV]` até o run no head exato do PR; merge só após SUCCESS observado | PENDENTE no remoto |

## Contexto herdado

- PR #274 (assess de overlays) fundido em `dev` como `8047ea5` (head `60286f5`, CI run 47664297320 SUCCESS; ACR 2 rodadas, final `correct`).
- PR #273 (`dev → main`, ciclo 053) fundido pelo SWE como `bac634b`; esta reconciliação restaura `origin/main` ancestral de `dev`.
