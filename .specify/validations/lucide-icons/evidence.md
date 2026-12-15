# Evidence — lucide-icons (ciclo 181)

Base: `origin/dev` = `a790a0c`. Branch: `feature/181-lucide-icons`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base `origin/dev`),
rota `/design-system`, screenshot full-page. PNGs fora do git
(`/tmp/opencode/lucide181-{antes,depois}.png`), métricas aqui.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Captura **antes** (base `a790a0c`, porta 4175) | texto da página: 2279 chars, sha256-16 `09f8bef93e2429b2`; 19 ícones SVG; PNG 299.789 B (determinístico, mesmo tamanho dos pilotos dos ciclos 153/177) | PASS |
| 2 | Spec nova `lib/design/tests/Icon.spec.ts` antes da troca (RED) | classes lucide ausentes nos 9 casos mapeados representativos (falhas esperadas); fallback/aria já conformes | PASS (RED esperado) |
| 3 | `npm i lucide-svelte` (`^1.0.1`, lockfile atualizado) + reescrita dos internos do `Icon.svelte` (22 nomes→lucide, `unmanaged` custom, fallback `info`) | spec **13/13 PASS**; `svelte-check` **0 errors, 0 warnings**; nenhum call site alterado (`git diff --stat` só nos paths do ciclo) | PASS |
| 4 | Captura **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` + leitura visual dos dois PNGs | texto **idêntico** (sha256-16 `09f8bef93e2429b2`, 2279 chars); 19 ícones nos dois lados; AE = `346.939 (0.000119456)` — divergência só no desenho dos glifos; leitura visual confirma os 10 estados e componentes corretos, `unmanaged` idêntico (custom preservado), nenhum glifo faltante | PASS |
| 5 | Vitest focado + `svelte-check` | `Icon.spec` 13/13; tipos limpos | PASS |
| 6 | `bash verify.sh` na worktree (gate completo local) | **verify: PASS** — fmt/clippy/nextest/deny/audit, suíte Python pinada, docs_gates, npm ci, svelte-check, vitest, Playwright **56 passed** (incl. axe/contraste/design-system), secrets PASS (941 scanned, 0 findings) | PASS |

Passo 7 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto. Docs vivos atualizados no mesmo PR: bullet de styling do
`AGENTS.md` (lucide ligado; shadcn/`cn()` seguem ausentes) e gap da
trilha design-system no `ROADMAP.md`.
