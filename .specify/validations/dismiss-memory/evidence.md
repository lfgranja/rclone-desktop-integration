# Evidence — dismiss-memory (ciclo 070)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/070-dismiss-memory` @ `origin/dev` (`2a9129d`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 2 | `npx playwright test tests/e2e/overlay_setup.spec.ts` | `3 passed (14.0s)` — inclui Pular → reload → continua dispensada → Mostrar reabre | PASS |
| 3 | CI remota + ACR | observadas no PR | ver PR |

## Notas

- Preferência de apresentação em `localStorage` (`vfs-observatory-overlay-setup-dismissed`), decidida na ADR 0006; o `Preference` Rust e as 6 chaves não mudam.
- Leitura tolerante a storage indisponível (lista reaparece; nunca quebra o painel).
