# Test roadmap — spectrum-tailwind (ciclo 183)

Escopo: converter as regras scoped do `StateSpectrum.svelte` (`.spectrum`,
`.spectrum__bar`, `.spectrum__segment` + `:first-child`, `.spectrum__empty`,
`.spectrum__legend`, `.spectrum__legend-item`, `.spectrum__count`,
`.spectrum__none`) para utilities Tailwind v4 com valores idênticos dos
tokens `--ds-*` via ponte `@theme` (`rounded-pill`, `font-mono`,
`text-text-*`); espaçamentos (`gap-y-2 gap-x-4`) seguem a escala default
`--spacing`, numericamente igual a `--ds-space-*` (convenção em `tokens.css`), arbitrários onde a forma é literal
(`color-mix`, `repeating-linear-gradient`, `[background:var(--tone,...)]`,
`[&:first-child]:[border-*-start-radius:…]`), removendo o `<style>`. O `style="flex: …"` inline
dos segmentos, o `data-tone`, o `data-testid="state-spectrum"` e as classes
globais `ds-state-dot`/`ds-mono` ficam intactos. Sem mudança de store/DTO.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (base `origin/dev`, porta estrita 4175): Playwright headless, `?mock=1`, snapshot semeado via `__statusPanel.setStatuses+refresh` (10 estados, contagens variadas) e fixture vazia (`setStatuses([])`), elemento `[data-testid="state-spectrum"]`, viewport 1280×900, temas escuro e claro | 4 PNGs base fora do git (2 fixtures × 2 temas); texto/caixa registrados | Sim |
| 2 | Conversão regra a regra + remoção do `<style>` | `grep spectrum__` = 0 no componente (exceto `data-testid`); `svelte-check` limpo | Sim |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture×tema | **AE = 0 nas 4 comparações**; texto idêntico (hash igual por fixture); leitura visual dos PNGs sem divergência | Sim (leitura visual do agente) |
| 4 | Vitest focado (status panel/spectrum) + `npm run check` | verdes | Sim |
| 5 | `bash verify.sh` na worktree | PASS completo | Sim |
| 6 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4173/4174/4175 livres; servidores próprios
`--strictPort`; venue headless (Anexo B via 1). Rollback: reverter o merge
(volta o `<style>` scoped; sem dados/contratos).
