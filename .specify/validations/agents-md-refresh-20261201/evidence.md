# Evidence — agents-md-refresh-20261201

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `git diff --stat origin/dev...HEAD -- AGENTS.md` (worktree docs-agents-md, 2026-12-01T05:04:xxZ) | `3 files changed, 104 insertions(+), 51 deletions(-)`; arquivos: `AGENTS.md`, `.specify/validations/agents-md-refresh-20261201/evidence.md`, `.specify/validations/agents-md-refresh-20261201/test-roadmap.md` | PASS | terminal local |
| 2 | `grep -n "^## " AGENTS.md` (mesmo worktree) | 8 seções: Project Overview, Architecture & Data Flow, Key Directories, Development Commands, Code Conventions & Common Patterns, Important Files, Runtime/Tooling Preferences, Testing & QA | PASS | terminal local |
| 3 | `bash verify.sh` local (async bg_3, worktree) | Execução local iniciada; resultado final não capturado nesta transcrição antes do push da evidência. Cobertura autoritativa provida pelo check remoto do passo 4 no head exato. | [NV] local / coberto por passo 4 | bg_3 (local) |
| 4 | GitHub Actions `verify.sh (MDMV satellite gate)` no head exato `d670406f262ffcd61187954898f60e912fc7bc2b` (PR #175) | `status=COMPLETED, conclusion=SUCCESS, startedAt=2026-12-01T05:04:33Z, completedAt=2026-12-01T05:08:08Z` | PASS [EV] | https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46580304746/job/142412876163 |
