# Test roadmap — path-manager-tailwind (ciclo 185)

Escopo: converter as regras scoped do `PathManager.svelte` (`.paths`,
`__count`, `__body`, `__form`, `__input`, `__error`, `__empty`/`__hint`,
`__list`, `__item`, `__path`, `__remove`) para utilities Tailwind v4 com
valores idênticos dos tokens `--ds-*` via ponte `@theme` (`rounded-sm!`,
`bg-panel`, `font-mono`, `text-text-*`, `border-border`) e arbitrários
literais (`[overflow-wrap]` n/a; padding do item, `color-mix` do item),
removendo o `<style>`. Intactos: classes globais `ds-panel`/`ds-button`/
`ds-icon-button`/`ds-input`/`ds-mono`, todos os `data-testid`s
e a lógica do componente. Cascata conhecida: `.ds-icon-button` (global,
não-layered) define `width/height` de 44px — o scoped `__remove` vencia
por especificidade do hash; em utilities (layered) o tamanho do botão de
remover precisa de `!` cirúrgico (`size-[1.65rem]!`) para preservar os
1.65rem. `.ds-input` não tem regra em nenhum CSS (vestigial) — sem conflito. Forms finais (pós-ACR): `font-mono!`, `text-[length:…]!` (input + code),
`rounded-sm!`, `min-w-0` (code), `size-[1.65rem]!`, `border-transparent!`, `py-0` (input).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (base `origin/dev`, porta estrita 4175): Playwright headless, elemento `[data-testid="paths-panel"]`, viewport 1280×900 — fixtures: populado (`?mock=1&paths=` com 3 entradas, uma longa p/ ellipsis) escuro/claro, vazio (`?mock=1` sem paths), erro (submit de path inválido, escuro) | 4 PNGs base fora do git; texto/caixa registrados | Sim |
| 2 | Conversão regra a regra + remoção do `<style>` | `grep "paths__"` = 0 no componente; `svelte-check` limpo; `data-testid`s inalterados | Sim |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 nas 4 comparações**; textos e MD5 idênticos por par; leitura visual sem divergência (incl. tamanho 1.65rem dos botões remover) | Sim (leitura visual do agente) |
| 4 | Vitest dos componentes + `npm run check` | verdes | Sim |
| 5 | `bash verify.sh` na worktree | PASS completo | Sim |
| 6 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4173/4174/4175 livres; servidores próprios
`--strictPort`; venue headless (Anexo B via 1). Rollback: reverter o merge
(volta o `<style>` scoped; sem dados/contratos).
