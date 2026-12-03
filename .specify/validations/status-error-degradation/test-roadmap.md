# Test Roadmap — status-error-degradation

- **Slug**: `status-error-degradation`
- **Data**: 2026-12-03
- **Alvo**: FR-018/FR-019 — quando a consulta de status falha, o painel não pode apresentar estados anteriores como vigentes; deve degradar para indisponível com ação de nova tentativa e recuperar no próximo sucesso.
- **Superfície**: UI desktop (Svelte/Vite, `?mock=1` para e2e) + store em memória. Sem alteração de contrato IPC, Rust ou RC.
- **Pré-condições**: `dev @ 5d950ec`; worktree `.specify/queue/worktrees/status-error-degradation`; `npm ci` em `apps/desktop`.

## Passos

1. `cd apps/desktop && npm run check` — svelte-check/TS estrito.
2. `npm run test:unit` — cobre `StatusStore` (erro, limpeza de `statuses`/`visibleStatuses`, `refreshing=false`, recuperação, sem unhandled rejection em poll) e SSR de `StatusBar` (alerta + retry, sem tiles antigos).
3. Vite dev em `127.0.0.1:4173`; `npx playwright test`.
4. `npx playwright test tests/e2e/status_panel.spec.ts` (spec alvo): falha → `status-error` visível e zero `status-tile`; limpar falha + `setStatuses` + clique em `Atualizar` → tile retorna e alerta desaparece.
5. Captura visual do estado de erro (Playwright/Chromium) com `__statusPanel.setFailure('RC indisponível')`.
6. Gates determinísticos do repo e secrets no head final.

## Critério de aceite

- `svelte-check` 0 erros/0 warnings; Vitest e Playwright verdes no head final.
- Nenhuma apresentação de estado antigo após falha (`statuses`/`visibleStatuses` vazios, `error` não nulo).
- Botão `Atualizar` continua acionável durante o erro; sucesso limpa `error` e repovoa.
- Nenhuma mudança em comandos Tauri, portas de domínio ou RC; sem segredo/endpoint no texto de erro.
- Rollback: revert do merge commit; comportamento anterior (silencioso) retorna.
