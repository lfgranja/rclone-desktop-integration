# Decision: VFS Observatory — design system e app shell

- **Slug**: design-system
- **Decided**: 2026-12-01
- **Verdict**: go
- **Veredito: go** (gate R1 — `specify` liberado)
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | problem.md (sim) | concept.md (sim)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | A camada visual existe `[EV]`, mas não há spec, testes dedicados, `PRODUCT.md`/`DESIGN.md` nem evidência de contraste/captura. O risco de deriva é concreto e observável nos arquivos. |
| Evidence strength | adequate | Design system MDMV e arquivos locais são `[EV]`; a implementação foi lida linha a linha nos pontos de token, shell, estados e tema. Contraste, capturas, fontes e 320 px seguem `[NV]` e são registrados como risco, não como fato. |
| Value vs. inaction | strong | Sem contrato, ajustes futuros reabrem cor, tipografia, foco e estados; o guia pode divergir do produto; a acessibilidade não é verificável. Formalizar custa pouco e protege a revisão. |
| Feasibility / appetite | strong | Sem novas dependências, sem backend/RC e com componentes já existentes; o trabalho é CSS/Svelte/testes/documentação. `[INF]` |
| Strategic fit | strong | Estende o design system MDMV ratificado (Sovereign Structuralism, modo Operate), preserva Svelte 5 Runes e a arquitetura Aroeira, e documenta a divergência de Tailwind em vez de escondê-la. |
| Risk posture | adequate | Riscos mapeados: evidência visual ausente, fontes de fallback, densidade em 320 px, divergência Tailwind e dependência de captura futura. Todos têm mitigação ou aceite explícito; nenhum bloqueia R1. |

## Verdict & Rationale

**Veredito: go.** O problema é real e a direção recomendada (Option A — VFS Observatory como extensão do MDMV) é coerente com a autoridade visual já ratificada. A evidência é suficiente para especificar: o código local demonstra tokens, shell, estados e guia, e a lacuna é de contrato/teste/documentação, não de capacidade técnica. O custo da inação é a consolidação de uma camada visual sem SSOT e sem verificação de acessibilidade.

A decisão carrega riscos explícitos, não os converte em fatos: **não há capturas nem contraste medido** (`[NV]`), a **densidade em 320 px** não foi observada, o **fallback de fonte** não foi avaliado visualmente e a **divergência Tailwind** em relação à stack/ADR 0001 é pré-existente (`AGENTS.md:159`). Esses itens entram em `spec.md`, `plan.md`, `tasks.md` e `analyze.md` como critérios de verificação e ressalvas aceitas.

## If needs-clarification

Não aplicável — veredito `go`. Itens de evidência pendente são carregados como risco:

- `[NV]` Medir contraste em ambos os temas e em todos os tons de estado antes de declarar WCAG 2.2 AA.
- `[NV]` Capturar shell e guia em 1440 px, 768 px e 320 px, em dark e light.
- `[NV]` Verificar disponibilidade real de Noto Sans / Noto Sans Mono no ambiente.
- `[EV]`/risco Registrar a divergência de Tailwind como dívida de conformidade da stack, sem introduzir dependência nesta feature.
