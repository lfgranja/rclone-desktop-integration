# Test roadmap — lucide-icons (ciclo 181)

Escopo: ligar `lucide-svelte` (prescrito pela stack; perna "lucide" da dívida 4
da ADR 0007) substituindo os paths internos do `lib/design/Icon.svelte`.
API pública intacta (`name`, `size=18`, `label`, `stroke=1.6`), call sites
intocados, fallback de nome desconhecido → `Info` (comportamento atual).
Mapa nome→lucide: check→Check, upload→Upload, clock→Clock, layers→Layers,
cloud→Cloud, cloud-off→CloudOff, alert→TriangleAlert, info→Info,
restart→RotateCcw, remote→Server, file→File, sun→Sun, moon→Moon,
refresh→RefreshCw, arrow-right→ArrowRight, filter→Filter, pulse→Activity,
link→Link, external→ExternalLink, spark→Sparkles, grid→LayoutGrid, close→X.
`unmanaged` permanece path custom (sem equivalente fiel no lucide: janela com
barra e divisor) — híbrido documentado no componente. Sem mudança de
DTO/store/RC/contratos.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Captura **antes**: base `origin/dev` em servidor próprio (porta estrita 4175), Playwright headless Chromium, rota `/design-system`, screenshot full-page 1280×900 + texto interno | PNG base fora do git; texto integral registrado (hash/linhas) | Sim |
| 2 | Spec nova `lib/design/tests/Icon.spec.ts` (RED antes da troca): render server-side de nomes conhecidos, desconhecido e com `label` | svg presente com viewBox 24; `label` → role=img+aria-label; sem label → aria-hidden; desconhecido → mesmo svg do `info` | Sim |
| 3 | `npm i lucide-svelte` na worktree + reescrita dos internos do `Icon.svelte` (mapa acima; `unmanaged` custom) | spec verde; `svelte-check` 0 erros; nenhum call site alterado | Sim |
| 4 | Captura **depois** (mesmos parâmetros do passo 1, head do ciclo) + leitura visual dos PNGs antes/depois + `compare -metric AE` | texto interno **idêntico**; pixels divergentes só nos glifos trocados (lucide stroke-2 default passa `strokeWidth={stroke}`); nenhum glifo faltante/quebrado | Sim/Não (leitura visual é do agente) |
| 5 | `npm --prefix apps/desktop run check` + vitest focado (`Icon.spec`, painel, design-system) | tipos e testes verdes (incl. axe/contraste do gate) | Sim |
| 6 | `bash verify.sh` na worktree | PASS completo (fmt/clippy/nextest/deny/audit/python/docs/npm/check/vitest/playwright/secrets) | Sim |
| 7 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: portas 4174/4175/4173 livres; servidores próprios com
`--strictPort` (nunca o browser do operador; venue headless, Anexo B).
Docs no mesmo PR: bullet de styling do `AGENTS.md` (lucide passa a ligado;
shadcn/`cn()` seguem ausentes) e gap da trilha design-system no `ROADMAP.md`.
Rollback: reverter o merge (volta aos paths custom; `package.json`/lock junto).
