# Test Roadmap — panel-auto-refresh (ciclo 027)

- **Slug**: `panel-auto-refresh`
- **Tipo**: implementação (FR-003/FR-004; T018)
- **Escopo**: `apps/desktop/src/lib/stores/status.svelte.ts`, `apps/desktop/src/App.svelte`, `apps/desktop/src/lib/stores/tests/status_store.spec.ts`, `apps/desktop/tests/e2e/status_panel.spec.ts`
- **Pré-condições**: `dev` com o PR documental #185; Node 22/npm; Playwright Chromium instalado; `cargo nextest`/`deny`/`audit`
- **Superfície**: UI web (Svelte) em modo mock; janela Tauri capturada via `spectacle -a` no ciclo 027 (`tauri-window.png`), com servidor RC determinístico local.
- **Rollback**: reverter o commit; o refresh manual e o botão existentes continuam funcionando

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 erros, 0 warnings | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | 15/15 (5 arquivos; 5 testes de auto-refresh) | sim |
| 3 | `npm --prefix apps/desktop run test:e2e` | 6/6; novo teste atualiza o painel sem clicar em Atualizar | sim |
| 4 | `bash verify.sh` | `verify: PASS` (Rust + frontend + gates SDD + secrets) | sim; se a porta 4173 estiver ocupada por outro projeto, executar os componentes e o e2e em porta isolada, registrando a exceção |
| 5 | Inspeção do painel | estado aparece em até 2 s (intervalo) + latência da consulta, dentro do limite de 5 s | PASS `[EV]` — captura da janela Tauri em `tauri-window.png`; e2e headless cobre o DOM |

## Evidência

Preencher `evidence.md` com comando, saída e data/hora. A captura da janela Tauri foi feita via `spectacle -a` com servidor RC determinístico local e está em `tauri-window.png`; o e2e headless cobre o DOM.
