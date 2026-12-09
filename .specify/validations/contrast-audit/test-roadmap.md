# Roteiro de testes — contraste AA dos tokens (ciclo 078)

- **Slug**: `a11y-contrast-audit`
- **Origem**: `PRODUCT.md`, `validate.md` e `ROADMAP.md` registram "contraste medido" como `[NV]`; a constituição e o design system exigem WCAG 2.2 AA.
- **Escopo**: `apps/desktop/src/lib/design/contrast.ts` (novo utilitário), testes de matemática em
  Vitest, matriz no navegador real via Playwright e o token `--ds-color-text-muted` (dark).
- **Consumidor**: design system / painel de status (badge e indicador de estado).
- **Pré-condições**: Node 22 + Chromium do Playwright (já usado pela suíte e2e).
- **Superfícies**: biblioteca (contrato puro) e UI real (`/design-system`) nos temas escuro e claro.
- **Rollback**: `git revert` do merge; nenhum estado persistido.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `vitest run src/lib/design/tests/contrast.spec.ts` | 6/6 testes de matemática (21:1, simetria, alpha, hex inválido) | sim (local) |
| 2 | `playwright test tests/e2e/contrast.spec.ts` | 10/10 (5 matrizes × 2 temas), lendo os tokens computados | sim (local/CI) |
| 3 | Medição antes da correção | dark `text-muted` sobre `elevated` = **4,39:1** (falha AA) | sim |
| 4 | Medição depois de `#8492a6` | **4,63:1** (passa AA) e demais pares inalterados | sim |
| 5 | `svelte-check` | 0 erros, 0 warnings | sim |
| 6 | Suíte unit completa | 110/110 | sim |
| 7 | Suíte e2e completa | verde (um flake conhecido de `overlay_setup` sob carga; isolado 3/3) | sim |
| 8 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |
