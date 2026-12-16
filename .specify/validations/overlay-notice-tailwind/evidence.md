# Evidence: utilities Tailwind no OverlayNotice (ciclo 191)

**Head**: `feature/191-overlay-notice-tailwind` @ 7646725 (código) · **Roteiro**: `test-roadmap.md` · **Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Capturas antes (baseline origin/dev 67f907e): Playwright headless, `?mock=1`, fixture `__overlayPanel.setSupport({available:false,...})`+`refresh()`, elemento `[data-testid=overlay-unavailable]`, viewport 1280×900, dark e light (init script de tema), `document.fonts.ready` + settle | 2 PNGs gerados (notice indisponível nos dois temas) | PASS | `screenshots/antes-*.png` |
| 2 | Conversão: 3 regras escopadas → utilities com valores idênticos dos tokens; `<style>` removido; `!` em border-color/background do painel e na cor do título (o `.ds-panel`/`.ds-panel__title` unlayered de `components.css` venceria utilities layered — mesma armadilha de cascata dos ciclos 189/190) | diff restrito a `OverlayNotice.svelte` | PASS | — |
| 3 | Capturas depois (mesmos parâmetros) + diff PIL (`ImageChops.difference`, AE = pixels divergentes) | **AE = 0 nos 2 pares; MD5 idênticos**: dark `220937c9e3130a558a2ac0e04ca47b7a`, light `db69a3d815b610f7e5439e959b240101` | PASS | `screenshots/depois-*.png` |
| 4 | `npm run check` + `test:unit` completo | svelte-check 0/0; unitários verdes incl. `overlay_notice.spec.ts` (indisponível/desponível/erro) | PASS | — |
| 5 | `bash verify.sh` | **VERIFY_EXIT=0**: fmt/clippy/nextest/deny/audit/Python 34/docs_gates/npm ci/svelte-check/vitest/playwright 58/secrets 991 PASS | PASS | log da sessão |
| 6 | ACR independente (rodada única, revisor de contexto limpo) | **PASS, 0 blockers** — AE/MD5 recomputados dos PNGs versionados (dark/light AE=0 byte-idênticos); 1 advisory informativo (`gap-2` por valor de `--spacing`), sem ação | PASS | comentário de review no PR #602 |
| 7 | PR + tríade | PR #602 mergeado como `aef0214` (recheck no head exato `8283171`); CI heavy verde run 49639211715 | PASS | PR #602 |

## Notas

- Estado disponível (notice ausente) e erro de leitura: cobertos pelo teste de componente existente (`overlay_notice.spec.ts`), não por screenshot pareado — o elemento não existe nesses estados nos dois lados.
- Janela Tauri/WebKitGTK real segue `[NV]` (registro do repo); a prova é no browser headless sobre o app em desenvolvimento, mesmo método dos ciclos 182–186/189/190.
