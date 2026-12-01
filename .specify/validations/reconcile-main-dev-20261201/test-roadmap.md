# Roteiro de testes — reconcile-main-dev-20261201

## Escopo
- Reconciliação de topologia: trazer merge commit de `main` (`7fe5b00`, PR #174) para `dev`, tornando `main` ancestral de `dev` para próximas promoções.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 (após merge) | sim |
| 2 | `git diff --stat origin/dev...HEAD` | apenas arquivos de reconciliação/validação, sem alteração de produto | sim |
| 3 | `bash verify.sh` | `verify: PASS` | sim |
| 4 | Check remoto no PR | `verify.sh (MDMV satellite gate)` GREEN no head exato | sim |

## Rollback
- Revert não-forçado do commit de reconciliação em `dev` (se necessário); sem impacto de produto.
