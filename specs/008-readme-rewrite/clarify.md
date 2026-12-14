# Clarify: readme-rewrite (R3 — máx. 3 esclarecimentos, um por vez)

**Data**: 2026-12-14 · **Origem**: NCs herdadas do assess (`intake.md` → `research.md` → `problem.md`)

## Q1 — Idioma e audiência do README novo (NC-1)

- **Pergunta**: PT-BR, EN ou bilíngue — e para quem primeiro (usuário Linux final, contribuidora, ambos)?
- **Estado da evidência**: convenção PT-BR/bilíngue documentada = `[NV]` (nenhuma fonte primária localizada no research). Precedente executável do repo: `AGENTS.md`, specs e o README atual em EN `[EV]`.
- **Resolução (default registrado, não fato)**: **EN-primary**, audiência dupla ordenada (primeiro o leitor Linux que instala/usa; contribuidora coberta pela seção de desenvolvimento + `CONTRIBUTING.md` linkado). Elemento PT-BR fica como decisão do operador a confirmar — se o operador mandar PT-BR-primary, reabrir o shape (a superfície de revisão muda; ver `concept.md` Option B, rabbit holes).
- **Efeito**: destrava FR-009; nenhuma métrica de sucesso depende de leitura em PT-BR.

## Q2 — Sinal de dano observado ao leitor (NC-2)

- **Pergunta**: existe evidência observada (issues de suporte, analytics, feedback) de leitores prejudicados pelo README atual?
- **Estado da evidência**: `[NV]` — nenhum sinal localizado nas superfícies buscadas; a issue #135/T039 é tracking interno, não evidência de demanda.
- **Resolução**: **risco nomeado, não-carregante**. O problema repousa em falsidade-por-inspeção `[EV]` (research C1–C3), não em dano medido; nenhuma métrica desta spec depende de Q2. Se o operador apontar uma superfície de feedback, research é reexecutável de forma barata (revisit: research).

## Q3 — Fronteira de afirmações permitidas (NC-3)

- **Pergunta**: quais afirmações estão `[NV]` hoje e fora do que o README pode dizer sem qualificação?
- **Estado**: **respondida no research com fonte** — lista `[NV]` compilada (`sources/capacidades-reais.md`, `sources/fit-local-restricoes.md`), reconciliada como **união conservadora WT∪HEAD** pelo orquestrador; releases até `v0.0.9-alpha` confirmadas remotamente via `gh` em 2026-12-14 `[EV]`.
- **Resolução**: a spec consome a fronteira como restrição (FR-005/FR-007, SC-004) e **a re-lê ao implementar** (assumption A3) — nunca promove item por inferência.
