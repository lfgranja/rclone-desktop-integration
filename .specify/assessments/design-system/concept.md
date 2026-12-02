# Concept: VFS Observatory — design system e app shell

- **Slug**: design-system
- **Created**: 2026-12-01
- **Recommended option**: Option A — VFS Observatory como extensão do design system MDMV
- **Status**: Draft

## Objetivo da Solução

Tornar a camada visual do satélite um **instrumento de operação** explícito, testável e documentado: tokens como contrato, componentes como vocabulário, shell como arquitetura de três regiões, estados como sinal redundante e guia vivo como SSOT demonstrável. A solução preserva a marca MDMV ratificada e o estado canônico do rclone; não cria um novo mundo visual.

## Options

### Option A — VFS Observatory como extensão do MDMV (escolhida)

- **Sketch**: Manter o arquétipo *Sovereign Structuralism* e adaptar o modo **Operate** ao satélite: OLED dark padrão, tema claro primeiro-classe, Noto Sans/Noto Sans Mono, azul `#0077B6` e azul-claro `#38BDF8` (dark) como marca, laranja `#F77F00` como acento de fila/atenção, painéis double-bezel, molas curtas. A camada é CSS puro com tokens `--ds-*`; o shell é rail/workspace/aside; os dez estados canônicos têm cor+ícone+rótulo+descrição; o guia `/design-system` renderiza os mesmos componentes.
- **Appetite**: small–medium (uma feature de UI, sem novas dependências) — `[INF]`.
- **Trade-offs**: Wins — coerência com a marca ratificada, baixo custo de adoção, sem dependências, reaproveita o que já existe, acessibilidade e tema claro tratados como requisitos. Sacrifices — CSS puro duplica parte do que utilitários Tailwind dariam; a divergência com ADR 0001 precisa ser registrada; sem capturas nesta wave, a evidência visual fica pendente.
- **Rabbit holes**: (1) tentar criar uma identidade "mais autoral" que rompa a marca MDMV; (2) transformar o guia em réplica estática que não usa os componentes reais; (3) adicionar ícones/fontes/dependências para "resolver" lacunas; (4) perseguir densidade de dashboard em vez de legibilidade de instrumento; (5) medir acessibilidade só por inspeção visual e declarar conformidade sem evidência.

### Option B — Mundo visual novo (greenfield)

- **Sketch**: Tratar o VFS Observatory como produto independente, com paleta, tipografia e componentes próprios, sem herdar o MDMV.
- **Appetite**: medium–large — `[INF]`.
- **Trade-offs**: Wins — liberdade total de direção. Sacrifices — rompe autoridade da marca, duplica decisões já ratificadas, exige novo guia/QA e aumenta risco de inconsistência com o restante do ecossistema; não há justificativa nos artefatos locais.
- **Rabbit holes**: reabrir cor/tipografia/motion sem need; criar uma segunda SSOT concorrente.

### Option C — Polimento mínimo sem sistema

- **Sketch**: Ajustar apenas o shell e alguns componentes visualmente, sem tokens/documentação/testes de design system.
- **Appetite**: small — `[INF]`.
- **Trade-offs**: Wins — entrega rápida. Sacrifices — mantém a deriva, não cria contrato verificável, não cobre tema claro/acessibilidade/estados e deixa o guia como código órfão.
- **Rabbit holes**: "depois a gente documenta"; correções pontuais que reintroduzem cores/raios hardcoded.

## Recommendation

**Option A.** É a única opção que atende ao problema (contrato verificável) sem violar a autoridade da marca e sem inventar uma identidade paralela. A implementação existente já aponta para ela; o trabalho de spec/plano é tornar o contrato explícito, testável e documentado, incluindo as ressalvas honestas (evidência visual ausente, densidade em 320 px, fallback de fonte e divergência de Tailwind).

## Open Questions Carried as Risks

- `[NV]` Contraste real nos dois temas e em todos os tons de estado — medir em navegador/webview.
- `[NV]` Comportamento em 320 px e com paths longos.
- `[NV]` Disponibilidade das fontes Noto no ambiente de execução.
- `[EV]`/risco Divergência Tailwind (stack/ADR) versus CSS puro (implementação e `AGENTS.md:159`).
