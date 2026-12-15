# Evidence: utilities Tailwind no StatusBar (ciclo 189)

**Head**: `feature/189-statusbar-tailwind` @ f118ea3 (código) · **Roteiro**: `test-roadmap.md` · **Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Capturas antes (baseline origin/dev 16de689): Playwright headless, `?mock=1`, fixtures via `window.__statusPanel.setStatuses(...)`+`refresh()`, elemento `[data-testid=status-panel]`, viewport 1280×900, `document.fonts.ready` + 600 ms de settle | 4 PNGs gerados (populado dark/light, vazio dark, erro dark via `setFailure('bridge offline')`) | PASS | `screenshots/antes-*.png` |
| 2 | Conversão: 26 regras escopadas → utilities com valores idênticos dos tokens; `<style>` reduzido a `@keyframes status-spin`; markup/testids/`ds-*` intactos | diff restrito a `StatusBar.svelte` | PASS | — |
| 3 | Capturas depois (mesmos parâmetros) + diff PIL (`ImageChops.difference`, AE = pixels divergentes) | **AE = 0 nos 4 pares; MD5 idênticos**: populado-dark `49439c55b233ece229bc22112987f10e`, populado-light `d9e3884ddab518b401c1e98803a517a4`, vazio-dark `36c79e6a1669e21191300a6920bd8289`, erro-dark `129be26e579e2049819c390528972d57` (tamanhos 632×738 / 632×738 / 632×562 / 632×431) | PASS | `screenshots/depois-*.png` |
| 4 | `npm run check` + `test:unit` completo | svelte-check 0 erros/0 avisos; unitários 194/194 na rodada final (status_panel + design inclusos) | PASS | — |
| 5 | `bash verify.sh` | **VERIFY_EXIT=0**: fmt/clippy/nextest/deny/audit/Python 34/docs_gates/npm ci/svelte-check/vitest/playwright 58/secrets 987 PASS | PASS | log da sessão do ciclo 189 |
| 6 | ACR independente (2 rounds, mesmo revisor de contexto limpo) | r1 REQUEST CHANGES (1 BLOCKER spinner/`@keyframes` escopado + 2 advisory focus-visible/`rounded-full`) → corrigidos; r2 **APPROVE 0/0** com AE/MD5 recomputados dos PNGs versionados | PASS | comentários de review no PR #598 |
| 7 | PR + tríade | PR #598 mergeado como `52b3e9e` (recheck no head exato `1ab6b92`); CI heavy verde run 49612432677 | PASS | PR #598 |

## Notas

- Spinner (`status-spin` 0.8s linear): `@keyframes` movido para `components.css` global (o Svelte escopa nomes de keyframes em `<style>` de componente, o que mataria a referência — BLOCKER da ACR rodada 1); `animate-[status-spin_0.8s_linear_infinite]` resolve o nome global (verificado no CSS do build). `<style>` do componente removido por inteiro. Estado busy não entra nas fixtures assentadas — paridade de timing provada por resolução da animação, não por captura.
- Resets: `base.css` global já zera margem/padding de `ul`/`p` (paridade sem resets novos), como nas regras originais.
- Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo); a prova é no browser headless sobre o app em desenvolvimento, mesmo método dos ciclos 182–186.
