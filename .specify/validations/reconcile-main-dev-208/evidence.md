# Evidence — reconciliação `main → dev` (ciclo 208)

**Head executado**: `55fac8cd9bc1070f8a191fef26e888e575dfe0e8` (2026-12-16T22:51Z)
**Ambiente**: worktree `.specify/queue/worktrees/reconcile-208` (branch `chore/208-reconcile-main-dev`),
git CLI + GitHub Actions. Sem superfície de UI.
**Baseline pré-merge** (checkout principal em `00341d4`): `git merge-base --is-ancestor origin/main origin/dev`
→ **exit 1** (`main` não era ancestral de `dev`).

| ID | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `git merge-base --is-ancestor origin/main HEAD` | `exit=0` | PASS |
| S2 | `git diff origin/dev...origin/main` | saída vazia | PASS |
| S3 | `git diff --name-only origin/dev...HEAD -- ':!.specify/validations/reconcile-main-dev-208'` | saída vazia; único arquivo do diff é `test-roadmap.md` | PASS |
| S4 | `sh scripts/ci/docs_gates.sh` | sdd-completeness PASS (10 specs, 0 gaps); work-order-dag PASS (40 tasks, 62 edges, 0 ciclos); task-id-uniqueness PASS (10 arquivos, 0 duplicatas); converge-append-only PASS (10 arquivos, 10 baselined) | PASS |
| S5 | CI remoto no head exato — run [49925194389](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49925194389) | `headSha=55fac8c…`, `conclusion=success`; PR checks: 3 passed, 1 skipped, 0 failed | PASS |
| S6 | Pós-merge: `git merge-base --is-ancestor origin/main origin/dev` | executado após o merge; resultado no manifesto do ledger | PASS (pós-merge) |

**ACR**: revisor independente em contexto limpo (subagente `general`), sem a autoavaliação do autor;
resultado registrado no ledger/PR.
**Rollback**: `git revert -m 1 <merge>` (a árvore não muda) ou reset de `dev` ao SHA `00341d4`.
