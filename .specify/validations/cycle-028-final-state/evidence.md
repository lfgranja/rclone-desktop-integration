# Evidence — cycle-028-final-state

- **Slug**: `cycle-028-final-state`
- **Data**: 2026-12-02
- **Head**: branch `fix/cycle-028-final-state`, base `84c0ac9`.

| Passo | Comando / ação | Saída | Status |
|---|---|---|---|
| Check | `npm run check` | 231 arquivos, 0 erros, 0 warnings | PASS `[EV]` |
| Unit | `npm run test:unit` | 8 arquivos / 21 testes | PASS `[EV]` |
| E2E guia | `npx playwright test tests/e2e/design_system.spec.ts` | 6/6, incluindo skip link e tema após reload | PASS `[EV]` |
| E2E completo | `npx playwright test` | 12/12 em porta isolada | PASS `[EV]` |
| Tema pré-paint | `apps/desktop/static/theme-init.js` + `<script src="/theme-init.js">` em `app.html` | script same-origin; `ThemeToggle` lê `documentElement.dataset.theme` | PASS `[EV]` |
| Documentos | inspeção de `STATE`/`ROADMAP`/`validate`/`release`/`converge` | `main 7cb3399`, `dev 84c0ac9`, design system sem 100% | PASS `[EV]` |

## Limitações

- `verify.sh` completo não foi executado localmente porque a porta 4173 está ocupada; CI é o gate autoritativo.
- Captura Tauri real, axe/leitor de tela e contraste medido permanecem `[NV]`.
- R4/R7/deploy não emitidos.
