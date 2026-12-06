# Test Roadmap — reconcile main → dev pós-PR #278

- **Slug**: reconcile-main-dev-post278
- **Tipo**: GOVERNANÇA (reconciliação de topologia; main = dev + merge commit da promoção, árvores idênticas)
- **Âncora**: branch `docs/reconcile-post278` @ merge de `origin/main` (`d4d53f1`) sobre `cd6c356`

## Passos

1. **Ancestralidade** — `git merge-base --is-ancestor origin/main HEAD` → exit 0; `git rev-list --left-right --count origin/main...HEAD` → `0 N`.
2. **Árvore** — `git diff origin/dev...HEAD --stat` → somente a linha "Promoção" acrescentada ao bloco corrente de `.specify/memory/STATE.md` e esta pasta; nenhum arquivo de produto muda (a árvore de `main` é a de `dev` em `cd6c356`).
3. **Gates baratos** — SDD completeness, task-id uniqueness, converge append-only, DAG self-test → PASS.
4. **CI remota** — `verify.sh` verde no head exato do PR antes do merge em `dev`.
5. **ACR** independente antes do merge.

## Rollback

Reverter o merge de reconciliação restaura o estado anterior; nenhum efeito colateral.
