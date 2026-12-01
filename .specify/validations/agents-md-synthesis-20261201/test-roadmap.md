# Roteiro de testes — agents-md-synthesis-20261201

## Escopo
- Atualização doc-only de `AGENTS.md` na raiz para refletir estado verificado `dev @ d75a5a9` (PRs #175/#176/#177 mesclados) e síntese de scouts.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `git diff --stat origin/dev...HEAD` | apenas `AGENTS.md` e arquivos de validação | sim |
| 2 | `grep -n "^## " AGENTS.md` | 8 seções obrigatórias presentes | sim |
| 3 | `bash verify.sh` no worktree | `verify: PASS` | sim |
| 4 | Check remoto CI no PR | `verify.sh (MDMV satellite gate)` GREEN no head exato | sim |
