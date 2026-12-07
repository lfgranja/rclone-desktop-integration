# Evidence — overlay-setup-ui (ciclo 059)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/059-overlay-setup-ui` @ `origin/dev` (`e5b3a3d`)
- **Capturas**: `apps/desktop/test-results/overlay-setup-installed.png` (gerada pelo e2e; o diretório `test-results/` é gitignored).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npx vitest run src/lib/stores/tests/overlay_setup.spec.ts src/lib/api/tests/overlay_setup.spec.ts` | `Tests 8 passed (8)` (4 do store + 4 da API) | PASS |
| 2 | `npx playwright test tests/e2e/overlay_setup.spec.ts` | `2 passed (18.0s)`; screenshot 92.9K | PASS |
| 3 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 4 | CI remota `verify.sh` @ `0df19b8` | SUCCESS (run 47834809267, 7m24s) | PASS |
| 4 | ACR independente | rodada 1 `correct-with-findings` sem blockers: 1 médio (payload não empacotado: botão pode falhar em produção) e lows (rótulo 'Ativa' overclaim, erro de suporte invisível, a11y, teste da API, mock parcial, evidência, escopo do converge) — rótulo/a11y/API/evidência/converge corrigidos no commit seguinte; payload/mock parcial registrados como pendência | PASS |

## Notas

- A seção vive no aside do painel, ao lado do aviso FR-007: com a integração ativa o aviso some (o suporte é re-lido via `onChanged`).
- O estado por item continua sendo o arquivo no disco (sem nova chave em `Preference`).
