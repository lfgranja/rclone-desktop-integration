# Test Roadmap — status-error-focus

- **Slug**: `status-error-focus`
- **Data**: 2026-12-04
- **Alvo**: acessibilidade do estado de erro do painel (FR-018/FR-019). Quando a consulta falha e o corpo do painel é substituído pelo alerta, o foco de teclado não pode ficar órfão; ao recuperar, o usuário deve voltar ao contexto da lista.
- **Superfície**: `StatusBar.svelte` (UI), e2e com `?mock=1`.
- **Pré-condições**: `dev @ 5cf3421`.

## Passos

1. `npm run check` e `npm run test:unit` — o heading do painel tem `tabindex="-1"` e o SSR mantém o alerta/retry.
2. E2E: focar um chip de filtro (dentro do painel), provocar falha via `__statusPanel.setFailure`, verificar `document.activeElement` = botão `status-retry`; limpar a falha + clicar em retry, verificar foco no heading do painel.
3. E2E: com foco em um input do PathManager (fora do painel), provocar falha e verificar que o foco **não** é roubado.
4. Subproduto: reforçar a asserção Tauri `observed_at > 1_000_000_000_000` (o tick do fake é 1), para falhar se o DTO regredir ao tick do adaptador.
5. Gates SDD/secrets e CI no PR.

## Critério de aceite

- Nenhuma perda de foco quando o corpo do painel é substituído; recuperação devolve o foco ao heading.
- Digitação fora do painel nunca é interrompida.
- Rollback: revert do merge; o comportamento anterior (foco órfão) retorna.
