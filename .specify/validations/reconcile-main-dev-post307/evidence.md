# Evidence — reconcile main → dev pós-PR #307

- **Data**: 2026-12-08
- **Âncora**: branch `docs/reconcile-post307` (merge de `origin/main` `6d68f01` sobre `809fd15`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge (antes: exit 1, `main...dev` divergente) | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | somente a linha de promoção em `.specify/memory/STATE.md` e este arquivo | PASS |
| 3 | gates SDD | PASS (checados na sessão) | PASS (local) |
| 4 | CI remota + ACR | observadas no PR | ver PR |
