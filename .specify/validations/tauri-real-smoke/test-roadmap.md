# Test Roadmap — tauri-real-smoke (ciclo 045)

Escopo: FR-001/FR-003 (painel real consulta o backend), item de backlog "janela Tauri real verificada" + "consulta real ao `rclone rcd` ponta a ponta no app" (ROADMAP M1/P1). Sem mudança de código de produto: script de smoke versionado + step de CI.

Pré-condições: `rclone`, `cargo`, `npm`, `Xvfb`, ImageMagick (`import`/`identify`/`convert`), python3; credenciais de teste geradas em processo (nunca impressas); portas efêmeras escolhidas via bind temporário.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bash scripts/ci/tauri_real_smoke.sh` sem `rclone` no PATH (`PATH` filtrado) | falha explícita nomeando o binário ausente, sem skip silencioso | sim |
| 2 | Mesmo comando completo (build frontend se preciso + `dist` do output do adapter, build debug Tauri, Vite dev :5173, `rcd` autenticado, app sob Xvfb :99) | `PASS` com tokens fixos: auth 200, app vivo após 15 s, screenshot PNG 1280×800 > 20 KB com mean não-branco/não-preto; screenshot salvo em `$SMOKE_OUT` | sim |
| 3 | Inspeção visual do screenshot local | painel VFS Observatory renderizado; entradas descobertas do mount temporário; estados degradados `Unavailable` contra upstream real aceitos e registrados | manual (agente) |
| 4 | `cargo fmt/clippy` Tauri + gates SDD + secrets (script sem segredo) | limpos; nenhum arquivo de produto alterado | sim |
| 5 | CI no head do PR (steps: apt rclone/xvfb/imagemagick + script + upload-artifact do screenshot) | GREEN no head exato; screenshot como artefato do run | sim |

Superfície: janela Tauri real (WebKitGTK sob Xvfb) — captura de tela é o artefato central (passos 2/3/5).
Rollback: remover script, steps da CI e esta pasta; nenhum código de produto muda.
