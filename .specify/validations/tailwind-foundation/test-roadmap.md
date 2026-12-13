# Roteiro — fundação Tailwind v4 (pós-axe)

**Escopo:** decisão da entrevista SWE de 2026-12-13, Item 2 — Tailwind **depois do axe** (baseline do ciclo 147 verde: zero violações nas duas superfícies). Esta fatia é a **fundação**: plugin `@tailwindcss/vite` ligado no build com apenas as layers `theme`+`utilities` importadas em `tokens.css` — **sem preflight/reset**, logo zero mudança visual esperada. A adoção de classes utilitárias por componente (e shadcn-svelte/lucide) é trabalho de ciclos seguintes sobre esta fundação.
**Referências oficiais:** guia SvelteKit do Tailwind v4 (plugin Vite) — tailwindcss.com/docs/guides/sveltekit.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm install -D tailwindcss @tailwindcss/vite` (v4) | devDeps pinados no lockfile | Sim |
| 2 | `plugins: [tailwindcss(), sveltekit()]` no `vite.config.ts` | Build usa o plugin | Sim |
| 3 | Imports `tailwindcss/theme.css` + `utilities.css` (layers) em `tokens.css`, sem preflight | CSS de saída com layers theme/utilities e banner v4 | Sim (`npm run build` + grep) |
| 4 | `svelte-check` + `vitest` + subconjunto e2e (axe + status + design-system) | 0 erros; suítes verdes; axe permanece zero | Sim |
| 5 | `bash verify.sh` raiz | PASS | Sim |

**Rollback:** reverter o PR (remove deps/plugin/imports); nenhum componente usa utilities ainda, então não há estado visual para desfazer.
