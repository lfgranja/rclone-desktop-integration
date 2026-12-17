# Roteiro de Testes — a11y-audit (002)

- **Escopo**: fechar os `[NV]` mensuráveis de acessibilidade da spec 002 — contraste medido, reflow em 320 px e árvore de acessibilidade por axe; tentar o leitor de tela real (Orca).
- **Superfície**: UI real (SvelteKit dev server) em navegador headless; display virtual para o Orca. **Automatizável**: sim, exceto a interpretação do leitor de tela.
- **Pré-condições**: `npm ci` em `apps/desktop` (ou `node_modules` equivalente ao lockfile), `svelte-kit sync`, Chromium do Playwright 1.65.1, porta 4173 livre.
- **Head**: `origin/dev` (worktree `a11y-evidence`).

## Passos

| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `npm run test:e2e -- tests/e2e/contrast.spec.ts tests/e2e/accessibility.spec.ts` | 12/12 PASS (contraste AA dos tokens nos 2 temas + axe sem violações no painel mock e em `/design-system`) | sim |
| 2 | `npm run test:e2e -- tests/e2e/design_system.spec.ts tests/e2e/remotes.spec.ts -g 'mobile layout has no horizontal overflow\|keeps the remote name readable'` | 2/2 PASS (320 px sem overflow no painel; remotes estreitos) | sim |
| 3 | Novo teste `design-system route has no horizontal overflow at 320px` em `design_system.spec.ts` | PASS | sim |
| 4 | Orca real sob Xvfb + dbus + at-spi, capturando anúncios em `--debug-file` | Anúncios do conteúdo da página | parcial (interpretação exige o SWE) |

## Rollback

Reverter o teste novo (`apps/desktop/tests/e2e/design_system.spec.ts`); nada mais é alterado em runtime. O servidor de dev é encerrado ao fim.

## Evidência

`evidence.md` neste diretório.
