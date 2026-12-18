# Test Roadmap: setup-guidance — incremento 1 (frontend conduzido)

- **Slug**: setup-guidance · **Data**: 2026-12-17 · **Branch**: `feature/011-setup-guidance` · **Head do roteiro**: 1cb6eb6
- **Escopo deste incremento**: T008 (comandos manuais copiáveis) + parte de T006 (mapa de orientação fechado para os códigos de setup).
- **Requisitos cobertos**: FR-002; FR-004 parcial (códigos de setup; códigos OAuth pendentes).
- **Superfície**: UI Svelte (SPA), sem CLI/HTTP novo.

## Pré-condições

- `npm ci` em `apps/desktop` da worktree.
- Nenhum daemon/systemd real é necessário para os passos automatizados.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | sim |
| 2 | `npx vitest run src/lib/setup/tests/guidance.spec.ts src/lib/components/tests/first_run_setup.spec.ts` | 8/8 | sim |
| 3 | `npm run test:unit` | 29 arquivos, 219/219 | sim |
| 4 | Abrir a janela real e clicar "Copiar comando" com um bloco visível | texto do bloco no clipboard e rótulo "Copiado" | não nesta sessão (janela Tauri real `[NV]`) |
| 5 | Cenário systemd ausente (botão desabilitado) | ação não ofertada | não: depende do slice Rust T003/T007 |
| 6 | `oauth_port_unavailable` / authUrl copiável | código e URL com orientação | não: T012/T013 pendentes |

## Rollback

Reverter o commit `1cb6eb6` (sem migração/persistência envolvida).
