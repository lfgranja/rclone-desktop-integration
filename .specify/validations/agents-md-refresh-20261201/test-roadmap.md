# Roteiro de testes — agents-md-refresh-20261201

## Escopo
- Atualização documental de `AGENTS.md` na raiz do satélite `rclone-desktop-integration`.
- Sem mudança de código de produto, gate, CI, policy, baseline ou proteção.

## Pré-condições
- Worktree limpa, branch `docs/agents-md-refresh-20261201` baseada em `origin/dev@45dcd0a`.
- `bash verify.sh` disponível (gate autoritativo do ALVO).

## Passos

| # | Ação | Resultado esperado | Superfície | Automatizável | Captura |
|---|---|---|---|---|---|
| 1 | `git diff --stat origin/dev...HEAD -- AGENTS.md` | Somente `AGENTS.md` (e arquivos de validação desta mudança) alterados; sem código de produto | CLI | sim | saída terminal |
| 2 | `grep -n "^## " AGENTS.md` | 8 seções obrigatórias presentes | CLI | sim | saída terminal |
| 3 | `bash verify.sh` | `verify: PASS` | CLI | sim | log terminal |
| 4 | Verificar check remoto no head do PR | `verify.sh (MDMV satellite gate)` GREEN no head exato | GitHub Actions/gh | sim | URL do run |

## Rollback
- Revert do commit de docs em `dev` (revert não-forçado), sem impacto em código/gate.
