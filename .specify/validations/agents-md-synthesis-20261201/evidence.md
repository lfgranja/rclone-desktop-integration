# Evidence — agents-md-synthesis-20261201

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `git diff --stat` (worktree, antes do commit) | `AGENTS.md | 124 +++++++++++++++++++++++++++++---------------------------------` (1 file, 58+/66-) | PASS [EV] | terminal local |
| 2 | `grep -n "^## " AGENTS.md` | 8 seções: Project Overview, Architecture & Data Flow, Key Directories, Development Commands, Code Conventions & Common Patterns, Important Files, Runtime/Tooling Preferences, Testing & QA | PASS [EV] | terminal local |
| 3 | `bash verify.sh` (worktree, CARGO_TARGET_DIR compartilhado) | Em execução (bg_35) no momento da abertura do PR; resultado será registrado antes do merge. | [NV] | bg_35 |
| 4 | CI remoto PR | Pendente | [NV] | - |
