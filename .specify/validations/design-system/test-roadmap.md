# Test Roadmap — design-system (VFS Observatory)

- **Slug**: `design-system`
- **Feature**: `specs/002-design-system/spec.md`
- **Tipo**: implementação de UI + documentação de sistema
- **Superfície**: webview Svelte/Tauri; modo mock determinístico `?mock=1`; rota viva `/design-system`
- **Pré-condições**: `dev` com o ciclo 027; Node 22/npm; Playwright Chromium; display disponível para captura
- **Rollback**: reverter o merge; os componentes antigos podem ser restaurados sem migração de dados

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 erros, 0 warnings | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | todos os testes, incluindo estados, painel e guia, passam | sim |
| 3 | `npm --prefix apps/desktop run test:e2e` | filtros, tema, rota do guia e overflow mobile passam | sim |
| 4 | `bash verify.sh` | fmt → clippy → nextest → deny → audit → gates SDD → frontend → secrets | sim; se 4173 estiver ocupada, componentes + e2e isolado com exceção registrada |
| 5 | Captura desktop 1440, light e mobile 390 | superfícies legíveis, sem overflow, skip link oculto | sim via browser/computer-use |
| 6 | Captura da rota `/design-system` | tokens, 10 estados e componentes visíveis | sim |
| 7 | Inspeção de teclado | skip link, foco visível, filtros e toggle alcançáveis | manual/assistida |
| 8 | Contraste e reduced-motion | AA nos pares principais; motion reduzido respeitado | parcial; cálculo automatizado pode ser complementado |

## Evidência

Preencher `evidence.md` com comando, saída, data/hora e caminho das capturas. R4 só é aprovado após a execução completa e capturas observadas.
