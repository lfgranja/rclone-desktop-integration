# Evidence — agents-md-drift-fix-20261201

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `git diff --cached --stat` antes do commit | `AGENTS.md | 8 ++++----` + `test-roadmap.md` + `evidence.md` (3 files, 24 insertions(+), 4 deletions(-)) | PASS [EV] | terminal |
| 2 | `grep -n "build.rs\|18df0ee\|4 arquivos/10" AGENTS.md` | 3 linhas corrigidas; afirmação antiga "registra apenas" ausente | PASS [EV] | terminal |
| 3 | `bash verify.sh` | Não executado localmente: máquina em load ~30–40 nesta sessão (timeouts de clippy/E2E); CI é o gate autoritativo para docs-only | [NV] | CI |
| 4 | CI remoto PR #184 | Pendente no head atual | [NV] | - |
