# Test roadmap — overlay-hosts-tailwind (ciclo 186)

Escopo: converter as 6 regras scoped do `OverlayHosts.svelte`
(`.overlay-hosts__body`, `__list`, `__item`, `__name`, `__reason`,
`__error`) para utilities Tailwind v4 com valores idênticos dos tokens
`--ds-*` via ponte `@theme` (`gap-2`, `text-text-muted`, `text-text`,
`text-danger`, `text-[length:var(--ds-text-small)]` sem line-height
colateral, resets explícitos `m-0 p-0 list-none` sem preflight,
`min-h-11` = `--ds-touch-target`, `basis-full`), removendo o `<style>`.
A raiz mantém `ds-panel overlay-hosts`; `data-testid`s (`overlay-hosts`,
host, hosts-error, hosts-retry...), `data-tone`, badges globais e a lógica
do componente ficam intactos. Sem mudança de store/DTO.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (base `origin/dev`, porta estrita 4175): Playwright headless, `?mock=1`, hosts semeados via `__overlayAvailabilityPanel.setHosts+refresh` (dolphin available; nautilus needs-host-package com reason longo p/ wrap; thunar not-installed oculto) escuro/claro; fixture de erro via `setFailure('bridge offline')+refresh` (escuro); elemento `[data-testid="overlay-hosts"]`, viewport 1280×900, espera de layout estável + `document.fonts.ready` | 3 PNGs base fora do git; texto/caixa registrados | Sim |
| 2 | Conversão regra a regra + remoção do `<style>` | `grep overlay-hosts__` = 0 no componente; `svelte-check` limpo; `data-testid`s inalterados | Sim |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 nas 3 comparações**; textos e MD5 idênticos por par; leitura visual sem divergência | Sim (leitura visual do agente) |
| 4 | Vitest dos componentes de overlay + `npm run check` | verdes | Sim |
| 5 | `bash verify.sh` na worktree | PASS completo | Sim |
| 6 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4173/4174/4175 livres; servidores próprios
`--strictPort`; venue headless (Anexo B via 1). Rollback: reverter o merge
(volta o `<style>` scoped; sem dados/contratos).
