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
| 3 | `npm --prefix apps/desktop run test:e2e` | 6/6 testes no head anterior (8fb590f); o head corretivo reexecuta no CI, pois o Vite local não iniciou sob a carga da máquina (outro projeto ocupa 4173 e o load average passou de 30) | PASS no head anterior; CI `[EV]` pendente |
| 4 | `bash verify.sh` (wrapper) | wrapper não concluído localmente: outro projeto na máquina mantém `127.0.0.1:4173` ocupado (flora Vite preview) e o Vite local não subiu sob carga. Componentes executados: fmt, clippy `-D warnings`, nextest 144/144, deny, audit, 4 gates SDD, `npm ci`, `svelte-check` 0 erros, Vitest 15/15, secrets 419/0. Gate completo e e2e ficam no CI. | PARTIAL local; CI `[EV]` pendente |
| 5 | Captura visual da janela Tauri | não executada: sem display/instalação Tauri; e2e headless cobre o DOM | `[NV]` justificado |
