# Roteiro de testes — agents-md-drift-fix-20261201

## Escopo
- Correção docs-only de `AGENTS.md`: estado verificado para `dev @ 18df0ee`; observação stale do `build.rs` substituída pelo fato pós-PR #179; contagens de Vitest atualizadas (4 arquivos/10 testes) + proptest (PR #182); linha de Important Files com store/remotes.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `git diff --stat origin/dev` | apenas `AGENTS.md` + validação | sim |
| 2 | `grep -n "build.rs\|18df0ee\|4 arquivos/10" AGENTS.md` | afirmações corrigidas presentes; nenhuma menção a "registra apenas" | sim |
| 3 | `bash verify.sh` | `verify: PASS` (docs-only; CI autoritativo) | sim |
| 4 | CI remoto PR head exato | GREEN | sim |
