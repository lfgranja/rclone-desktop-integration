# Evidence: utilities Tailwind no RemoteManager (ciclo 190)

**Head**: `feature/190-remote-manager-tailwind` @ 6e4af7f (código) · **Roteiro**: `test-roadmap.md` · **Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Capturas antes (baseline origin/dev 604c410): Playwright headless, `?mock=1`, fixtures via `window.__remotesPanel.setRemotes(...)`+`refresh()` (3 remotes: Connected/Disconnected/Invalid), vazio, erro de criação (`setCreateFailure` + submit); elemento `[data-testid=remotes-panel]`, viewport 1280×900, `document.fonts.ready` + settle | 4 PNGs gerados | PASS | `screenshots/antes-*.png` |
| 2 | Conversão: 26 regras escopadas → utilities com valores idênticos dos tokens; `<style>` removido; `@keyframes remotes-spin` global em `components.css` (lição do BLOCKER #598: Svelte escopa nomes em `<style>` de componente) | diff restrito a `RemoteManager.svelte` + `components.css` | PASS | — |
| 3 | Capturas depois (mesmos parâmetros) + diff PIL. 1ª rodada: altura +17 px nos 4 pares — diagnóstico por `getComputedStyle`: `font-size` dos controles computado 16 px (UA) porque `font: inherit` unlayered do `base.css` vence utilities layered; fix com `!` em font-size/family dos controles (precedente `PathManager`). Rodada final: **AE = 0 e MD5 idênticos nos 4 pares** — populado-dark `24cd428dde4967a4a0ede951ff8bc72a`, populado-light `77d67b4b178ddc8b5a836e0e63cf7ff1`, vazio-dark `c51aafec87e01aa0626ebb8b9380b6ca`, erro-dark `d11007facffda28c1d1d89d48b1bdeb2` | PASS | `screenshots/depois-*.png` |
| 4 | `npm run check` + `test:unit` completo | svelte-check 0/0; unitários 194/194 | PASS | — |
| 5 | `bash verify.sh` | Rodada 1: FAIL em 1 e2e (`remotes.spec` localizava `.remotes__name`, classe removida) — fix: `data-testid="remote-name-text"` no componente + seletor do teste. Rodada 2 no head final: **VERIFY_EXIT=0** (fmt/clippy/nextest/deny/audit/Python 34/docs_gates/npm ci/svelte-check/vitest/playwright 58/secrets 989) | PASS | logs da sessão |
| 6 | ACR independente (2 rounds, mesmo revisor de contexto limpo) | r1 PASS com 2 advisory (radius de foco dos controles; classes inertes) → corrigidos; r2 **PASS 0/0** com AE/MD5 recomputados dos PNGs versionados | PASS | comentários de review no PR #600 |
| 7 | PR + tríade | PR #600 mergeado como `de341b2` (recheck no head exato `00c4e29`); CI heavy verde run 49630171573 | PASS | PR #600 |

## Notas

- Spinner (`remotes-spin` 0.8s linear): `@keyframes` global em `components.css` ao lado de `status-spin`; componente sem `<style>`. Estado busy não entra nas fixtures assentadas — paridade da animação por resolução do nome no CSS gerado (verificado no ciclo 189 para o mesmo padrão).
- Resets: `base.css` global já zera margem/padding de `ul`/`p`; controles recebem `!` em font-size/family e no `border-radius` de `focus-visible` (onde regras unlayered do `base.css` — `font: inherit` e `:focus-visible` radius-xs — competiam com utilities layered; advisories da ACR rodada 1) — demais utilities sem `!`, como nos painéis migrados.
- Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo); a prova é no browser headless sobre o app em desenvolvimento, mesmo método dos ciclos 182–186/189.
