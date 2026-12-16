# Test Roadmap: utilities Tailwind no RemoteManager (ciclo 190)

**Escopo/IDs**: utilities em `RemoteManager.svelte` (26 regras escopadas → utilities; `<style>` removido com `@keyframes remotes-spin` globalizado em `components.css`). Backlog: ROADMAP §5.3 (restam `RemoteManager`/`OverlayNotice`), dívida 4 da ADR 0007 (parcial). Padrão dos ciclos 177/182–186/189.

## Pré-condições

- Worktree `remotemanager-190` @ `feature/190-remote-manager-tailwind`, base `origin/dev` (604c410).
- Porta 4173 livre ou ocupante identificado; carga da máquina checada antes de suítes (flake de cold-start do webServer sob load é conhecido).

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (código `origin/dev`): fixtures via `window.__remotesPanel.setRemotes(...)`+`refresh()` em `?mock=1` — populado dark/light (Connected/Disconnected/Invalid), vazio dark, erro de criação dark (submit com `setCreateFailure`); elemento `[data-testid=remotes-panel]`, viewport 1280×900, `document.fonts.ready` + settle | 4 PNGs em `screenshots/antes-*.png` | sim (Playwright headless) |
| 2 | Conversão regra a regra para utilities com valores idênticos dos tokens `--ds-*`; `@keyframes remotes-spin` para `components.css` global (nome não escopado — lição do BLOCKER da ACR #598) | zero `<style>` no componente; testids/markup intactos | sim |
| 3 | Capturas **depois** (mesmos parâmetros) + diff AE via PIL por par | **AE = 0** nos pares | sim |
| 4 | `npm run check` + `test:unit` completo | verdes, incl. `remote_manager.spec.ts` | sim |
| 5 | `bash verify.sh` | PASS | sim |
| 6 | ACR independente (recomputa AE dos PNGs versionados; confere regra a regra) | sem blocker/high | via subagente |
| 7 | PR para `dev` (Anexo D, capturas antes/depois no corpo) + tríade no head exato ⇒ merge | CI verde ao vivo + roteiro + ACR | sim |

## Rollback

Reverter o merge do PR restaura o `<style>` anterior; nenhum estado/dado muda (migração estrutural de classes; `@keyframes` global é aditivo e inofensivo mesmo revertido o componente).

## Notas de venue

Capturas em Chromium headless (Playwright), servidor Vite dev do próprio código, modo mock determinístico com fixtures semeadas pelo handle público `__remotesPanel` — mesmo método dos ciclos 182–186/189. Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo).
