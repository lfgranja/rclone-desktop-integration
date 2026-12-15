# Test roadmap — overlay-setup-tailwind (ciclo 182)

Escopo: converter as 8 regras scoped do `OverlaySetup.svelte` para utilities
Tailwind v4 com valores idênticos dos tokens `--ds-*` (padrão dos ciclos
152–153/177: ponte `@theme`, `text-[length:var(--ds-text-small)]` sem
line-height colateral, resets explícitos sem preflight, `min-h-11` =
`--ds-touch-target`), removendo o bloco `<style>`. Classes globais `ds-*` e
todos os `data-testid` intactos; nenhum call site, DTO ou store muda.
Subprodutos: `.specify/feature.json` → `specs/008-readme-rewrite` (identidade
vigente) e comentário obsoleto do `svelte.config.js` (afirma Tailwind não
ligado; está ligado desde o ciclo 152).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (base `origin/dev`): servidor próprio porta estrita 4175, Playwright headless, `?mock=1`, elemento `[data-testid="overlay-setup"]`, viewport 1280×900 — tema escuro (default) e tema claro (`localStorage vfs-observatory-theme=light` via init script) | 2 PNGs base fora do git; texto interno registrado (hash) | Sim |
| 2 | Conversão classe a classe (mapa no commit) + remoção do `<style>` | `grep overlay-setup__` = 0 no componente; `svelte-check` limpo; nenhum `data-testid` alterado | Sim |
| 3 | Capturas **depois** (head do ciclo, porta 4174, mesmos parâmetros, os dois temas) + `compare -metric AE antes depois null:` por tema | **AE = 0 nos dois temas**; texto interno idêntico (hash igual); leitura visual dos 4 PNGs sem divergência | Sim (leitura visual do agente) |
| 4 | Vitest dos componentes de overlay + `npm run check` | verdes (painéis existentes + axe/contraste do gate) | Sim |
| 5 | `bash verify.sh` na worktree | PASS completo (fmt/clippy/nextest/deny/audit/python/docs/npm/check/vitest/playwright/secrets) | Sim |
| 6 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4173/4174/4175 livres; servidores próprios
`--strictPort`; venue headless (Anexo B via 1). Rollback: reverter o merge
(volta o `<style>` scoped; sem dados/contratos).
