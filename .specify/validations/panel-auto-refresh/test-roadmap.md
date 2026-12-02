# Test Roadmap — panel-auto-refresh (ciclo 027)

- **Slug**: `panel-auto-refresh`
- **Tipo**: implementação (FR-003/FR-004; T018)
- **Escopo**: `apps/desktop/src/lib/stores/status.svelte.ts`, `apps/desktop/src/App.svelte`, `apps/desktop/src/lib/stores/tests/status_store.spec.ts`, `apps/desktop/tests/e2e/status_panel.spec.ts`
- **Pré-condições**: `dev` com o PR documental #185; Node 22/npm; Playwright Chromium instalado; `cargo nextest`/`deny`/`audit`
- **Superfície**: UI web (Svelte) em modo mock; janela Tauri real não é executável headless neste ambiente (`[NV]`)
- **Rollback**: reverter o commit; o refresh manual e o botão existentes continuam funcionando

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 erros, 0 warnings | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | 13/13 (3 novos testes de auto-refresh) | sim |
| 3 | `npm --prefix apps/desktop run test:e2e` | 6/6; novo teste atualiza o painel sem clicar em Atualizar | sim |
| 4 | `bash verify.sh` | `verify: PASS` (Rust + frontend + gates SDD + secrets) | sim; se a porta 4173 estiver ocupada por outro projeto, executar os componentes e o e2e em porta isolada, registrando a exceção |
| 5 | Inspeção do painel | estado aparece em até 2 s (intervalo) + latência da consulta, dentro do limite de 5 s | parcial: e2e headless; captura visual da janela Tauri `[NV]` |

## Evidência

Preencher `evidence.md` com comando, saída e data/hora. A captura visual da janela Tauri não é possível sem display/instalação; o e2e headless prova o comportamento DOM e será registrado como evidência.
