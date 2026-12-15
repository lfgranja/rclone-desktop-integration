# Test Roadmap: utilities Tailwind no OverlayNotice (ciclo 191)

**Escopo/IDs**: utilities em `OverlayNotice.svelte` (3 regras escopadas → utilities; `<style>` removido). Backlog: ROADMAP §5.3 (último painel scoped restante), dívida 4 da ADR 0007 (parcial — fecha a lista de painéis operacionais). Padrão dos ciclos 177/182–186/189/190.

## Pré-condições

- Worktree `overlaynotice-191` @ `feature/191-overlay-notice-tailwind`, base `origin/dev` (67f907e).
- Porta 4173 livre ou ocupante identificado; carga da máquina checada antes de suítes.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (código `origin/dev`): fixture `__overlayPanel.setSupport({available:false,badge:false,percentage:false})`+`refresh()` em `?mock=1`, elemento `[data-testid=overlay-unavailable]`, dark e light (init script de tema), viewport 1280×900, `document.fonts.ready` + settle | 2 PNGs em `screenshots/antes-*.png` | sim (Playwright headless) |
| 2 | Conversão regra a regra para utilities com valores idênticos dos tokens `--ds-*`; `!` em border-color/background/título onde o `.ds-panel`/`.ds-panel__title` unlayered venceria utilities layered | `<style>` removido; markup/testids intactos | sim |
| 3 | Capturas **depois** (mesmos parâmetros) + diff AE via PIL por par | **AE = 0** nos 2 pares | sim |
| 4 | `npm run check` + `test:unit` completo (incl. `overlay_notice.spec.ts`: disponível→ausente, erro→ausente) | verdes | sim |
| 5 | `bash verify.sh` | PASS | sim |
| 6 | ACR independente (recomputa AE dos PNGs versionados; confere regra a regra e cascade) | sem blocker/high | via subagente |
| 7 | PR para `dev` (Anexo D, capturas antes/depois no corpo) + tríade no head exato ⇒ merge | CI verde ao vivo + roteiro + ACR | sim |

## Rollback

Reverter o merge do PR restaura o `<style>` anterior; nenhum estado/dado muda (migração estrutural de classes).

## Notas de venue

Capturas em Chromium headless (Playwright), servidor Vite dev do próprio código, modo mock determinístico com fixture semeada pelo handle público `__overlayPanel` — mesmo método dos ciclos anteriores. Estado disponível (notice ausente) é coberto pelo teste de componente existente, não por screenshot pareado. Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo).
