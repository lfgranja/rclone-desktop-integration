# Problem Definition: Desvios sem fronteira explícita entre necessário, conveniência e legado

- **Slug**: minimal-stack-deviations
- **Created**: 2026-12-12
- **Inputs used**: intake.md | research.md | user input

## Problem Statement

O repositório mantém código e tooling fora de Rust+Svelte em quatro classes observáveis — enviado ao usuário, exigido pelo gate, opt-in/CI e legado inerte — com justificativas desiguais: bordas impostas pelos managers convivem com conveniências aceitas e exceções documentadas sem necessidade registrada. Sem uma fronteira explícita entre o que é estritamente necessário, o que é conveniência tolerada e o que é dívida ou legado, qualquer afirmação de minimalidade é inverificável e a pergunta reabre a cada ciclo que toca shells ou gates.

## Affected Users & Stakeholders

- **Users**: mantenedor/operador do ALVO — precisa saber onde pode investir e o que não deve tocar; contribuidores futuros — herdam a dúvida sem o racional e repetem prosa stale como fato.
- **Stakeholders**: SWE — dono da stack padrão MDMV e de qualquer exceção deliberada; HQ (STACK/constituição) — autoridade que exige ADR por classe de desvio; ecossistemas GNOME/KDE — donos dos loaders que impõem as bordas shipped.

## Goals

- Todo item fora de Rust+Svelte estar classificado numa única classe (necessário-condicional, conveniência/glue, dívida indocumentada ou legado inerte), com a evidência que sustenta a classe.
- Nenhum desvio shipped ser afirmado necessário sem âncora externa datada e gatilho de revisão nomeado.
- Exceções já documentadas aparecerem com suas lacunas visíveis (justificativa ausente/contradita), nunca como grandfather silencioso.
- A contagem de "desvios vivos" excluir o que é inerente à stack (toolchain Node do Svelte) e o legado inerte Tier D.

## Non-Goals

- Reescrever ou remover superfícies shipped, gates ou labs neste ciclo de assess.
- Apagar a árvore legada ou reabrir a decisão de preservação do ADR 0004.
- Resolver a proveniência/build do `.so` do Dolphin, os pins exatos ou a ligação do Tailwind — são dívidas nomeadas, não entregáveis daqui.
- Contar formatos declarativos (TOML/YAML/JSON) ou a toolchain do próprio Svelte como desvio linguístico.

## Success Metrics

- Cobertura do inventário: 17 itens (D-01..D-17) e 14 exceções (E-01..E-14) classificados, zero fora das quatro classes (baseline: dispersos em ADRs/AGENTS/specs, sem artefato único).
- Zero desvios shipped sem âncora de necessidade + gatilho escritos (baseline: racional do ciclo 108 existe no assess-mãe, sem ADR/register entregue `[NV]`).
- Zero contradição conhecida repetida como fato: as 4 `[MT]` de MD-04/MD-06 listadas como dívida com dono/gatilho (baseline: 4 ativas na prosa).

## "Pronto parece" (comportamento observável)

Um leitor novo encontra, num único artefato indexado, por item fora da stack: em que classe ele vive, por que é necessário (ou por que é só conveniência/dívida), qual evidência o derrubaria e quando revisitar — e consegue dizer, sem re-derivar, quais desvios são vivos, quais são tolerados e quais já morreram.

## Cost of Inaction

Baixo em runtime, real em decisão: a pergunta recorre a cada ciclo de shell/gate; prosa contradita (CMake nunca configurado, probes "nunca no gate" rodando no CI-heavy, contagem de testes stale) induz manutenção errada; e a proveniência `[NV]` do `.so` shipped continua invisível para quem auditar releases.

## Open Questions

- NC-2 herdada do research (destino: decide): o objetivo é registrar+congelar os desvios com justificativa, ou remover ativamente os que não forem estritamente necessários?
- NC-3 herdada do research (destino: decide): exceções já documentadas entram na auditoria com lacunas sinalizadas, ou ficam grandfathered fora?
- NC-1 resolvida neste `define` pela adoção dos tiers A–D como escopo (A shipped, B gate, C opt-in/CI-heavy, D legado; Node/toolchain Svelte = inerente, não desvio).
- Restrições nomeadas: ADR obrigatório para a classe Python (`STACK_TECNOLOGICA_MDMV.md:44`); bash aceito só como glue (`:43`); `#![forbid(unsafe_code)]`; contratos pinados das specs 003/004/005; preservação do legado no ADR 0004.
