# Test roadmap — status-tile-tailwind (ciclo 184)

Escopo: converter as regras scoped do `StatusTile.svelte` (`.status-row`
+ `:last-child`/`:hover`, `__glyph`, `__identity`, `__path`, `__description`,
`__signals`, `__percentage`, `__stale`, `__observed`, `__trace`,
`__generation` e o bloco `@media (max-width: 620px)`) para utilities
Tailwind v4 com valores idênticos dos tokens `--ds-*` via ponte `@theme`
(`rounded-md`, `font-mono`, `text-text-*`, `border-border`, `text-warning`)
e arbitrários literais onde a forma é exata (`grid-template-columns`,
`color-mix` de hover/borda/fundo do glifo, `[background:var(--tone,…)]`,
`[transition:…]` com tokens de duração/easing, `[@media(max-width:620px)]:…`).
Remover o `<style>`. Intactos: `data-testid`s, `data-tone` (canal `--tone`
em `components.css`), classes globais `ds-mono`/`ds-badge`/`ds-progress`,
props e lógica do componente. Sem mudança de store/DTO.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas **antes** (base `origin/dev`, porta estrita 4175): Playwright headless, `?mock=1`, snapshot semeado via `__statusPanel.setStatuses+refresh` (6 entradas semeadas — 5 tiles apresentados, a Error+`stale` é excluída pela apresentação mock: Uploading c/ percentual+progresso, LocalAvailable, Error stale c/ observedAt fixo, RemoteOnly, Partial, PendingUpload) — fixtures: semeado escuro, semeado claro, hover no 1º tile (escuro), viewport 500px (escuro); elemento `[data-testid="status-panel"]` | 4 PNGs base fora do git; texto/caixa registrados | Sim |
| 2 | Conversão regra a regra + remoção do `<style>` | `grep status-row` = 0 no componente; `svelte-check` limpo; `data-testid`s inalterados | Sim |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 nas 4 comparações**; textos e MD5 idênticos por par; leitura visual sem divergência | Sim (leitura visual do agente) |
| 4 | Vitest dos componentes de status + `npm run check` | verdes | Sim |
| 5 | `bash verify.sh` na worktree | PASS completo | Sim |
| 6 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4173/4174/4175 livres; servidores próprios
`--strictPort`; venue headless (Anexo B via 1). `observedAt` fixo
(1700000000000) torna o relógio renderizado determinístico entre lados.
Rollback: reverter o merge (volta o `<style>` scoped; sem dados/contratos).
