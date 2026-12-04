# Test Roadmap — observed-at-panel

- **Slug**: `observed-at-panel`
- **Data**: 2026-12-04
- **Alvo**: FR-002 — o registro de estado deve conter o timestamp da última observação; o painel deve exibi-lo por arquivo.
- **Superfície**: painel desktop (`StatusTile`) e DTO IPC `StatusDto`.
- **Pré-condições**: `dev @ d3ba1ae`.

## Passos

1. Tauri: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` — `StatusDto` carrega `observed_at` do `PathStatus` e o teste do comando o expõe.
2. Frontend: `npm run check`; `npm run test:unit` — `tauri.ts` aceita/valida `observed_at` opcional; `StatusTile` renderiza `data-testid="status-observed"` com `datetime` ISO e hora local `HH:MM:SS` quando presente; ausente quando não há timestamp.
3. E2E: `npx playwright test tests/e2e/status_panel.spec.ts` — arquivo com `observedAt` mostra o horário; payload sem o campo não quebra.
4. Gates SDD/secrets; CI no PR.
5. Captura do painel com o horário visível.

## Critério de aceite

- O horário é textual (não só relativo), com `datetime` legível por máquina; a grade não regride em 320 px.
- Campo aditivo: clientes/testes antigos sem `observed_at` continuam funcionando.
- Rollback: revert do merge; o horário desaparece e o DTO volta ao formato anterior.
