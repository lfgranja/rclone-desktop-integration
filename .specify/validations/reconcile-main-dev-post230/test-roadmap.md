# Roteiro de testes — reconcile-main-dev-post230

## Objetivo
Reconciliar topologia `main -> dev` após o merge do PR #230 (`594458f`) em `main`, ausente em `dev` (`ea86a34`).

## Escopo
- Sem mudança de código de produto.
- Diff de árvore `origin/dev..origin/main` = vazio (`git diff --quiet` exit 0). [EV]
- Única diferença: commit de merge `594458f` presente em `main` e ausente em `dev`.

## Roteiro
1. Confirmar topologia: `git rev-list --left-right --count origin/main...origin/dev` = `1 0`; `git merge-base --is-ancestor origin/main origin/dev` = exit 1 antes da reconciliação. [EV]
2. Confirmar árvore idêntica: `git diff --quiet origin/dev..origin/main` = exit 0. [EV]
3. CI do PR (GitHub Actions `verify.sh`) deve passar no head da reconciliação.
4. ACR independente antes do merge em `dev`.

## Fora de escopo
- Nenhuma mudança funcional/UI.
- Nenhum deploy/merge em `main`.
