# Test Roadmap: utilities Tailwind no StatusBar (ciclo 189)

**Escopo/IDs**: utilities em `StatusBar.svelte` (26 regras escopadas → utilities, `<style>` de classes removido; resta só `@keyframes` do spinner). Backlog: ROADMAP §5.3 (próximos painéis: StatusBar/RemoteManager/OverlayNotice), dívida 4 da ADR 0007 (parcial).

## Pré-condições

- Worktree `statusbar-189` @ `feature/189-statusbar-tailwind`, base `origin/dev` (16de689).
- Porta 4173 livre ou ocupante identificado (armadilha `reuseExistingServer`); load/fila cargo checados antes de rodar suítes.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (código-fonte `origin/dev`): fixtures semeadas via `window.__statusPanel` em `?mock=1` — populado dark/light, vazio dark, erro dark; screenshot do elemento `[data-testid=status-panel]`, viewport 1280×900, `document.fonts.ready` + espera de layout estável | 4 PNGs em `screenshots/antes-*.png` | sim (Playwright headless) |
| 2 | Conversão regra a regra para utilities com valores idênticos dos tokens `--ds-*`; resets explícitos só onde o CSS global venceria utility layered (sem preflight) | `<style>` sem regras de classe (só `@keyframes status-spin`); testids/markup intactos | sim |
| 3 | Capturas **depois** com fixtures/parâmetros idênticos + diff AE via PIL por par | **AE = 0** nos 4 pares (populado dark/light, vazio, erro) | sim |
| 4 | `npm run check` (svelte-check 0/0) + `test:unit` completo | verdes, incl. `status_panel.spec.ts`/`status_panel_design.spec.ts` | sim |
| 5 | `bash verify.sh` na worktree | PASS (incl. Playwright completo + axe) | sim |
| 6 | ACR independente sobre o diff (recomputa AE a partir dos PNGs versionados) | sem blocker/high | via subagente |
| 7 | PR para `dev` (Anexo D, capturas anexadas no corpo) + tríade no head exato ⇒ merge | CI verde ao vivo + roteiro + ACR | sim |

## Rollback

Reverter o merge do PR restaura o `<style>` anterior; nenhum estado/dado muda (migração puramente estrutural de classes).

## Notas de venue

Capturas em Chromium headless (Playwright), servidor Vite dev do próprio código, modo mock determinístico com fixtures semeadas pelo handle público `__statusPanel` — mesmo método dos ciclos 182–186. Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo).
