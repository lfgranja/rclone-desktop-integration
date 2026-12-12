# Concept: Congelar desvios com classificação auditável, sem remoção especulativa

- **Slug**: minimal-stack-deviations
- **Created**: 2026-12-12
- **Recommended option**: A — ADR curta de desvios em tiers + índice em AGENTS, sem tocar runtime/gates/labs

## Options

### Option A — Registrar e congelar: ADR curta em tiers com índice

- **Sketch**: o leitor encontra num único artefato curto (ADR no próximo número livre de `docs/adr/`, com ponteiro em `AGENTS.md`) cada item fora da stack classificado em tiers A–D: shipped necessário-condicional com âncora externa datada e gatilho, conveniência/glue aceita, dívida indocumentada sinalizada e legado inerte fora da contagem viva. Nenhum comportamento de produto, gate ou lab muda; desvio novo sem necessidade+gatilho deixa de passar despercebido.
- **Appetite**: small
- **Trade-offs**: fecha a pergunta com evidência e custo de um documento; satisfaz a cláusula de ADR da STACK para a classe Python sem criar burocracia central. Sacrifica a pureza imediata: conveniências e dívidas continuam existindo, agora nomeadas — e um registro sem dono/gatilho pode apodrecer como o R-01 do Tailwind.
- **Rabbit holes**: tentar "resolver" neste artefato a proveniência do `.so`, os pins ou o Tailwind; re-litigar contratos pinados das specs 003/004/005; transformar o índice em segunda fonte que diverge das ADRs.
- **O que a derruba**: surgir caminho Rust mantido p/ os loaders (gir `Nautilus-4` + exemplar `InfoProvider`, ou export de plugin/KIO suportado) — aí o item shipped cai de necessário para substituível e a remoção vira projeto próprio.

### Option B — Minimização ativa: remover conveniências e unificar tooling

- **Sketch**: programa de remoção — gates SDD/secrets e glue reescritos na stack, labs reduzidos ao mínimo, árvore legada apagada, build do Dolphin trazido ao CI — até sobrar só o estritamente inevitável, provado por tentativa de remoção.
- **Appetite**: large
- **Trade-offs**: maximiza pureza de linguagem no papel; na prática troca determinismo barato (stdlib Python lido em minutos) por reimplementações sem evidência de ganho, arrisca a prova de manager real que os labs únicos fornecem e contradiz o aceite explícito de bash-glue na STACK (`:43`) e a preservação decidida no ADR 0004.
- **Rabbit holes**: reescrever as 807 linhas de gates Python (subset dos 3.827 de `scripts/ci/`); container-vs-host dos labs sem evidência de preço; apagar legado com 9,9M de gerados e reabrir histórico; build Qt/KF6 em CI sem proveniência atual.
- **O que a derruba**: já está derrubada hoje — não há evidência local de que conveniência removível seja custo de produto, e há evidência contrária (labs são a única prova de comportamento real; MD-03/MD-04).

### Option C — Só o racional shipped do ciclo 108, resto grandfathered

- **Sketch**: cumprir apenas o handoff já aprovado no assess-mãe (por que Python/C++ nos shells) e deixar tooling, labs, legado e exceções documentadas fora da auditoria, como estão em AGENTS/specs esparsos.
- **Appetite**: small
- **Trade-offs**: barato e fecha a metade shipped da pergunta; mas deixa contraditas ativas (CMake, probes no CI-heavy, contagem stale) e dívidas indocumentadas invisíveis — exatamente o que o operador pediu para garantir que não escape.
- **Rabbit holes**: duplicar o artefato do ciclo 108 com escopo menor e cristalizá-lo como resposta completa.
- **O que a derruba**: o inventário D-01..D-17 — há desvio vivo fora dos shells (MD-06) que a pergunta do operador abrange.

### Option D — Não fazer nada (status quo disperso)

- **Sketch**: ADRs 0001–0006, bullets de AGENTS e specs seguem como estão; cada leitor re-deriva a fronteira quando precisa.
- **Appetite**: small
- **Trade-offs**: custo zero agora; perpetua a pergunta a cada ciclo e mantém prosa `[MT]` circulando como fato. É a baseline contra a qual o valor de A se mede.
- **Rabbit holes**: nenhum — é a ausência de decisão.
- **O que a derruba**: a própria evidência de contradições ativas (MD-04/MD-06) e a cláusula de ADR por cumprir para a classe Python.

## Recommendation

**Option A.** A pergunta do operador ("mínimos e estritamente necessários") se responde auditando, não apagando: o que é shipped está ancorado fora do repo (MD-02/MD-08), o que é conveniência é glue aceito pela STACK ou prova de lab insubstituível hoje (MD-03/MD-04), o legado já está morto por decisão registrada (MD-05) e o resto são dívidas nomeáveis (MD-06). B paga custo grande por pureza sem ganho de produto provado; C/D deixam a auditoria incompleta. A congela a fronteira com gatilhos e transforma "desvio novo" em ato deliberado.

## Fora do shape:

- Reescrever/remover qualquer superfície shipped, gate ou lab; apagar a árvore legada.
- Resolver proveniência/build do `.so` do Dolphin, necessidade dos pins exatos ou ligação do Tailwind (dívidas nomeadas p/ ciclos próprios).
- Novo gate/checker automático sobre o registro, além do índice+gatilhos que o specify definir com consumidor nomeado.
- Reabrir contratos pinados das specs 003/004/005 (embutido, predicado, 57 arquivos, broker).

## Assumptions to Validate

- A taxonomia em tiers A–D é aceita pelo operador/SWE como a definição de "desvio" (NC-1 resolvida no define, ratificada no decide); se Tier B/C forem excluídos da contagem, o artefato muda de escopo, não de veredito.
- Uma ADR curta satisfaz a cláusula Python da STACK (`:44`) para este satélite, dado o precedente ADR 0002/0005/0006 — a validar na specify contra a constituição local.
- Os loaders externos seguem como no recheck de 2026-12-12; os gatilhos nomeados (binding mantido, exemplar Rust, export suportado) são observáveis sem nova rodada de pesquisa quando dispararem.
- O registro terá consumidor nomeado (mantenedor via índice em AGENTS + gatilhos datados); sem isso, A degrada para D — a specify deve fixar dono e revisão.
