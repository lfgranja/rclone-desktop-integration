# Evidence — Nautilus sem glifo quebrado (ciclo 091)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/091-nautilus-emblem-guard` / `.specify/queue/worktrees/nautilus-emblem-guard`
- **Base**: `dev @ e20c720`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 20 tests ... OK` | PASS |
| 2 | Mutação: remover `if manager_namespace == "Nautilus": return` em cópia e rerodar | `FAILED (failures=1)` — só o teste do Nautilus | PASS (não-vacuo) |
| 3 | `bash scripts/ci/nautilus_overlay_validate.sh` no worktree (payload novo) | `PASS ... observed-no-draw` 2026-12-10T21:36:43Z, 0 px; **inspeção visual**: documentos em branco, **sem** o glifo cinza presente no ciclo 090 (recorte ampliado comparado) | PASS |
| 4 | `bash verify.sh` + crate Tauri | a preencher | a preencher |
