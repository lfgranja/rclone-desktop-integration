# Evidence — panel-auto-refresh (ciclo 027)

- **Slug**: `panel-auto-refresh`
- **Data**: 2026-12-01
- **Branch**: `feature/027-panel-auto-refresh`
- **Base**: `origin/dev @ a096205` (+ PR #185 quando mesclado)
- **Tipo**: implementação de UI (FR-003/FR-004; T018)

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 219 arquivos, 0 erros, 0 warnings | PASS |
| 2 | `npm --prefix apps/desktop run test:unit` | 5 arquivos, 15/15 testes (5 de auto-refresh: periódico, single-flight poll+manual, banner manual, stop) | PASS |
| 3 | `npm --prefix apps/desktop run test:e2e` | 6/6 no head anterior `8fb590f`; o CI do head `5a7b084` executou o gate completo, incluindo Playwright, com PASS (run 46782411194) | PASS (local anterior + CI) |
| 4 | `bash verify.sh` (wrapper) | **CI PASS** no head `5a7b084` (run https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46782411194, 4m32s). Localmente o wrapper não concluiu: outro projeto mantém `127.0.0.1:4173` ocupado (flora Vite preview) e o Vite local não subiu sob carga. Componentes locais: fmt, clippy `-D warnings`, nextest 144/144, deny, audit, 4 gates SDD, `npm ci`, `svelte-check` 0 erros, Vitest 15/15, secrets 419/0. | PASS no CI |
| 5 | Captura da janela Tauri | Janela real `rclone-desktop-integration` capturada em segundo plano com `spectacle -a` (somente a janela ativa, sem tela inteira); mostra `LocalAvailable`, `PendingUpload`, `Uploading 75%` e `Error`, com os botões `Atualizar`/`Ping` e `Nenhum remote configurado`. Dados vieram de um servidor RC determinístico em loopback (`127.0.0.1:5573`); o frontend foi servido pelo Vite com injeção temporária de `?paths=` (revertida antes do commit) e o binário embutiu um redirect local para o Vite. Não é instalação de produção nem prova de `rclone` real. | PASS `[EV]` — imagem em `tauri-window.png` |
