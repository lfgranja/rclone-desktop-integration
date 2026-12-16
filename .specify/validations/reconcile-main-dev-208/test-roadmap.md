# Test roadmap — reconciliação `main → dev` (ciclo 208)

**Escopo**: mudança topológica pura. `origin/main` não adiciona conteúdo além do merge-base
(`git diff origin/dev...origin/main` vazio; merge-base `168a679`) — isso **não** significa que as
árvores de `dev` e `main` sejam idênticas: `git diff origin/dev origin/main` é não vazio (23 arquivos;
`dev` tem docs/media mais novos). O merge de `main` em `dev` é content-neutral, provado por
`git diff 00341d4 <merge>` vazio. Falta apenas o merge commit de promoção na história de `dev`,
pré-requisito do check de promoção do `AGENTS.md` (`main` ancestral de `dev`).
**Pré-condições**: `origin/dev = 00341d4`, `origin/main = 26a99f1`, checkout limpo exceto
`-.en.vtt` preservado.
**Superfícies**: git/CLI + CI remoto. Sem UI.
**Rollback**: o merge não altera árvore; reverter é `git revert -m 1 <merge>` (ou reset de `dev`
ao SHA anterior antes do merge).

| ID | Passo (ação) | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|
| S1 | `git merge-base --is-ancestor origin/main HEAD` no head do PR | exit 0 (antes do merge: exit 1) | CLI | sim |
| S2 | `git diff origin/dev...origin/main` | saída vazia (conteúdo já reconciliado) | CLI | sim |
| S3 | `git diff --name-only origin/dev...HEAD -- ':!.specify/validations/reconcile-main-dev-208'` | saída vazia (só docs de validação no diff) | CLI | sim |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | CLI | sim |
| S5 | CI remoto no head exato do PR (`gh pr checks`) | contexto obrigatório verde | CI | sim |
| S6 | Pós-merge: `git merge-base --is-ancestor origin/main origin/dev` | exit 0 | CLI | sim |
| S7 | `git merge-base --is-ancestor origin/dev HEAD` | exit 0 (sem reescrita de história) | CLI | sim |
| S8 | `git show --no-patch --format='%p' <merge>` | dois parents: `00341d4 26a99f1` | CLI | sim |
| S9 | `git diff --stat 00341d4 <merge>` | saída vazia (merge content-neutral) | CLI | sim |

**Evidência**: `.specify/validations/reconcile-main-dev-208/evidence.md` com head SHA, comandos e
saídas. **ACR**: revisor independente com contexto limpo, sem a autoavaliação do autor.
