# Evidence — status-error-focus

- **Slug**: `status-error-focus`
- **Data**: 2026-12-04
- **Âncora**: base `dev @ 5cf3421`; head do PR após push.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | `246 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS` (2026-12-04) | PASS |
| 1b | `npm run test:unit` | 13 arquivos / 55 testes PASS, incluindo `status_panel_design` 7/7 com `tabindex="-1"` no heading (2026-12-04) | PASS |
| 2 | `npx playwright test tests/e2e/status_panel.spec.ts` (worktree, porta 4175) | 12/12 PASS; teste novo: foco vai ao `status-retry` na falha e ao `status-heading` na recuperação (2026-12-04) | PASS |
| 3 | e2e `does not steal focus from an input outside the panel` | 12/12 PASS: foco permanece em `path-input` após a falha (2026-12-04) | PASS |
| 4 | `cargo test --locked --test status_command` (worktree) | `2 passed (1 suite)` com `observed_at > 1_000_000_000_000` (2026-12-04) | PASS |
| 5 | gates SDD/secrets + CI | a preencher no PR | — |

## Decisão de design

O efeito observa a transição `erro ↔ sem erro`: na entrada do erro, foca o botão `Atualizar` (a ação de recuperação) salvo quando o foco está em `input`/`textarea`/`contenteditable` fora do painel — nesse caso não rouba o caret. Na saída, devolve o foco ao heading (`tabindex="-1"`) somente se o foco ainda estava no painel. O heading ganhou anel de foco visível por token `--ds-color-brand`.

## `[NV]`

- Janela Tauri real, R4/R7, deploy.
