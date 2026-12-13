# Roteiro — adoção piloto de utilities (Tailwind, pós-fundação)

**Escopo:** decisão da entrevista SWE Item 2 (Tailwind depois do axe), fatia de adoção 1 — sobre a fundação do ciclo 152, ligar a ponte de tema e migrar **uma superfície contida** (o layout do `/design-system`: container `.guide`, corpo, seções e cabeçalhos) de CSS scoped para utilities, com valores idênticos aos tokens. Prova: par antes/depois pixel-idêntico + axe zero (baseline do ciclo 147).
**Venue de captura:** Playwright headless (Chromium), viewport 1280×900, full-page, servidor vite dev do próprio worktree na porta estrita 4174; mesmos parâmetros antes/depois.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Captura "antes" (`/design-system` na base) | PNG base 1280×2269 | Sim |
| 2 | Ponte `@theme inline` (`--ds-*` → slots Tailwind) em `tokens.css` | Utilities resolvem os tokens em dark/light | Sim |
| 3 | Substituir regras scoped de `.guide`/`.guide__body`/`.guide__section`/`.guide__section-head` por utilities equivalentes | Markup com classes; regras removidas | Sim (manual dirigido) |
| 4 | Captura "depois" (mesmos parâmetros) + `compare -metric AE` | **0 pixels diferentes** | Sim |
| 5 | `svelte-check` + unit + e2e (axe/design-system/status) + `verify.sh` | Tudo verde; axe zero mantido | Sim |

**Rollback:** reverter o PR (utilities saem, regras scoped voltam); pixel-prova garante que não há estado visual intermediário.
