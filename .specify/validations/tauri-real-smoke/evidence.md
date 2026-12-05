# Evidence — tauri-real-smoke (ciclo 045, 2026-12-05)

Venue: build focado local + CI GitHub como prova permanente (0.8). Binário: `rclone v1.75.2`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `RCLONE_BIN=/nonexistent-rclone bash scripts/ci/tauri_real_smoke.sh` | `FAIL rclone binary not found: /nonexistent-rclone (set RCLONE_BIN)`, exit 1 | PASS (explícito) |
| 2 | `SMOKE_OUT=/tmp/opencode/smoke045-run bash scripts/ci/tauri_real_smoke.sh` | PASS prerequisites → frontend assets → binary built → rcd authenticated (porta efêmera) → vite 200 → app vivo sob Xvfb :99 → `screenshot rendered (1280x800, 108994B, mean=4869)`; pós-ACR: reexecução completa PASS (`93728B, mean=4859`, token honesto `ipc=alive`, credencial temporária removida no cleanup, zero processos órfãos) | PASS |
| 3 | Inspeção visual do screenshot (leitura da imagem pelo agente) | VFS Observatory renderizado na janela real; descoberta IPC populou `alpha.txt`, `beta.txt`, `subdir` do mount temporário; estados `UNAVAILABLE` com timestamp/geração 14 — degradação esperada: daemon upstream real responde 404 ao shape fork `/vfs/file-status` | PASS |
| 4 | `bash -n` no script; gates SDD; secrets; fmt/clippy do crate Tauri | ver fechamento do ciclo (nenhum código de produto alterado) | PASS |
| 5 | CI no head do PR (steps novos + screenshot como artefato do run) | run 47579280128 PASS no head `458e837`; run 47580421777 PASS 5m01s no head final `605bbe9` (merge `ae6b527` em dev); artefato `tauri-real-smoke-screenshot` presente nos dois runs (~101 KB, confirmado via API) | PASS |
| ACR | revisão independente em sessão distinta | rodada 1: 1 High bloqueante (kill de grupo do app sem `setsid` nunca disparava — provado com repro) + médios; corrigidos: `setsid` no app, cleanup TERM→KILL com `wait`/reap, polling de renderização com deadline em vez de sleep fixo, `--strictPort`, credencial sob `umask 077` removida no cleanup, token final sem sobreafirmar descoberta; rodada 2: veredito final `correct`, zero blockers, reexecução independente PASS (109898B, screenshot inspecionado, zero órfãos) | PASS |

Observações honestas: o smoke prova janela+IPC+descoberta+transporte autenticado reais; **não** prova estados fork contra daemon real (indisponível upstream), mount FUSE, nem p95. Flags de software rendering (`WEBKIT_DISABLE_DMABUF_RENDERER`, `WEBKIT_DISABLE_COMPOSITING_MODE`, `LIBGL_ALWAYS_SOFTWARE`, `GDK_BACKEND=x11`) são necessárias para o WebKitGTK apresentar quadros sob Xvfb — sem elas o screenshot sai preto (observado na sonda).
