# Roteiro — Nautilus sem glifo quebrado (ciclo 091)

- **Escopo**: a extensão Python não chama `add_emblem` sob o namespace Nautilus; Nemo/Caja inalterados. Fecha o resíduo visual do ciclo 090 (glifo cinza de imagem ausente em cada arquivo projetado no Nautilus).
- **Consumidor**: usuário do Nautilus com a família Python ativada.
- **Fora**: fazer o Nautilus desenhar emblemas (mecanismo não provado); loader do host; Wayland real.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 20 tests ... OK` (inclui Nautilus-nunca-adiciona e Nemo/Caja-ainda-pintam) | sim |
| 2 | Mutação: remover o guard no namespace e rerodar | 1 falha (o teste do Nautilus) — prova não-vacuidade | sim (manual) |
| 3 | `bash scripts/ci/nautilus_overlay_validate.sh` (payload do worktree) | PASS tripwire (0 px coloridos) + captura inspecionada visualmente **sem** o glifo cinza | sim (lab) |
| 4 | `bash verify.sh` + crate Tauri (fmt/clippy/test) | PASS nos dois workspaces | sim |
