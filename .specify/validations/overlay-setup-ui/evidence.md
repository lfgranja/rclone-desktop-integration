# Evidence — overlay-setup-ui (ciclo 059)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/059-overlay-setup-ui` @ `origin/dev` (`e5b3a3d`)
- **Capturas**: `apps/desktop/test-results/overlay-setup-installed.png` (gerada pelo e2e; artefato local, não commitada por ser binária).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npx vitest run src/lib/stores/tests/overlay_setup.spec.ts` | `Tests 4 passed (4)` | PASS |
| 2 | `npx playwright test tests/e2e/overlay_setup.spec.ts` | `2 passed (18.0s)`; screenshot 92.9K | PASS |
| 3 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 4 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Notas

- A seção vive no aside do painel, ao lado do aviso FR-007: com a integração ativa o aviso some (o suporte é re-lido via `onChanged`).
- O estado por item continua sendo o arquivo no disco (sem nova chave em `Preference`).
