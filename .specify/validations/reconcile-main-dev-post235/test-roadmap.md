# Roteiro de testes — reconcile-main-dev-post235

## Objetivo
Reconciliar topologia `main -> dev` após o merge do PR #235 (`715dfb2`) em `main`, ausente em `dev` (`4b77732`).

## Escopo
- Sem mudança de código de produto.
- Diff de árvore `origin/dev..origin/main` não é vazio em commits mas o merge traz apenas o commit de merge de main; árvore de produto converge via merge.

## Roteiro
1. Confirmar topologia: `git rev-list --left-right --count origin/main...origin/dev` antes da reconciliação.
2. Confirmar merge limpo (`git merge origin/main` sem conflitos).
3. CI do PR (GitHub Actions `verify.sh`) deve passar no head da reconciliação.
4. ACR independente antes do merge em `dev`.

## Fora de escopo
- Nenhuma mudança funcional/UI.
- Nenhum deploy/merge em `main`.
