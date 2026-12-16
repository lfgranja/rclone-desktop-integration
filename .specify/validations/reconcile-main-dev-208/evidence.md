# Evidence — reconciliação `main → dev` (ciclo 208)

**Passos executados em**: `55fac8cd9bc1070f8a191fef26e888e575dfe0e8` (2026-12-16T22:51Z)
**Head que carrega este arquivo**: `d00c594` + o commit de correção do ACR (o CI do head final é
verificado no PR #638 imediatamente antes do merge; este arquivo não pode citar o run de um head que
ainda não existia quando foi escrito).
**Ambiente**: worktree `.specify/queue/worktrees/reconcile-208` (branch `chore/208-reconcile-main-dev`),
git CLI + GitHub Actions. Sem superfície de UI.
**Baseline pré-merge** (checkout principal em `00341d4`): `git merge-base --is-ancestor origin/main origin/dev`
→ **exit 1** (`main` não era ancestral de `dev`).

**Correção de premissa (ACR advisory 1)**: `git diff origin/dev...origin/main` vazio prova que `main`
não adiciona conteúdo além do merge-base (`168a679`), **não** que as árvores de `dev` e `main` sejam
idênticas. `git diff origin/dev origin/main` = 23 arquivos, 16 inserções, 791 deleções (`dev` tem
docs/media mais novos). O que importa para este PR é que o merge é content-neutral, provado por S9.

| ID | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `git merge-base --is-ancestor origin/main HEAD` | `exit=0` | PASS |
| S2 | `git diff origin/dev...origin/main` | saída vazia (main não adiciona conteúdo além do merge-base) | PASS |
| S3 | `git diff --name-only origin/dev...HEAD -- ':!.specify/validations/reconcile-main-dev-208'` | saída vazia; no diff só os arquivos de validação (`test-roadmap.md`, `evidence.md`) | PASS |
| S4 | `sh scripts/ci/docs_gates.sh` | sdd-completeness PASS (10 specs, 0 gaps); work-order-dag PASS (40 tasks, 62 edges, 0 ciclos); task-id-uniqueness PASS (10 arquivos, 0 duplicatas); converge-append-only PASS (10 arquivos, 10 baselined) | PASS |
| S5 | CI remoto — run [49925194389](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49925194389) em `55fac8c`; run [49925388657](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49925388657) em `d00c594` | ambos `conclusion=success`; docs-only: classifier pass, docs-only checks pass, satellite gate pass, heavy gate skipped | PASS |
| S6 | Pós-merge: `git merge-base --is-ancestor origin/main origin/dev` | executado após o merge; resultado no manifesto do ledger | PASS (pós-merge) |
| S7 | `git merge-base --is-ancestor origin/dev HEAD` | `exit=0` (sem reescrita de história) | PASS |
| S8 | `git show --no-patch --format='%h parents=%p' f3c3c27` | `f3c3c27 parents=00341d4 26a99f1` (merge real, dois parents) | PASS |
| S9 | `git diff --stat 00341d4 f3c3c27` | saída vazia (merge content-neutral) | PASS |

**ACR**: revisor independente em contexto limpo (subagente `general`, sem a autoavaliação do autor):
**APPROVE, 0 blockers, 3 advisories** (premissa das árvores, evidência presa ao head anterior,
roteiro sem checks de ancestralidade/parents/content-neutrality) — os três endereçados neste commit.
**Rollback**: `git revert -m 1 <merge>` (a árvore não muda) ou reset de `dev` ao SHA `00341d4`.
