# Evidence — availability-ui (ciclo 069)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/069-availability-ui` @ `origin/dev` (`398d978`)
- **Capturas**: `apps/desktop/test-results/overlay-hosts.png` (e2e; diretório gitignored).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 2 | `npx vitest run src/lib/stores/tests/overlay_availability.spec.ts` | `Tests 3 passed (3)` | PASS |
| 3 | `npx playwright test tests/e2e/overlay_availability.spec.ts` | `2 passed (19.0s)` — lista com motivo, oculta não instalados, estado vazio, falha como alerta | PASS |
| 4 | CI remota + ACR | observadas no PR | ver PR |
