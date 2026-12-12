# Problem Definition: Três linguagens nos plugins de shell sem racional registrado

- **Slug**: shell-plugin-languages
- **Created**: 2026-12-12
- **Inputs used**: intake.md | research.md | user input

## Problem Statement

O produto mantém código in-process em três linguagens — Rust no núcleo, Python nas extensões GNOME e C++ nos plugins do Dolphin — sem nenhum documento que explique por que cada superfície usa a linguagem que usa, de modo que a pergunta "é obrigatório?" não tem resposta ancorada no repo e cada troca de contexto reabre a dúvida.

## Affected Users & Stakeholders

- **Users**: mantenedor/operador do ALVO — precisa decidir onde investir manutenção; contribuidores futuros — herdam a dúvida sem o racional.
- **Stakeholders**: SWE — dono da stack padrão (Rust+Svelte) e de qualquer exceção deliberada (ex.: `unsafe` novo); ecossistemas GNOME/KDE — donos dos loaders que impõem os contratos.

## Goals

- Cada superfície declarar, com fonte, se a linguagem atual é imposta pelo loader/ABI, escolha histórica, ou convenção — e o que a trocaria.
- Nenhuma troca de linguagem ser feita por estética sem caminhos de emblemas+ações equivalentes provados nas duas famílias.

## Non-Goals

- Unificar linguagens como fim em si.
- Trocar o mecanismo de entrega (embutido vs payload) sem decisão própria de produto.
- Reescrever superfícies fora do escopo shell (painel Svelte segue Svelte).

## Success Metrics

- Racional registrado e citável por superfície (loader → linguagem → alternativa rejeitada com motivo) (baseline hoje: inexistente).
- Zero superfícies com linguagem inexplicada no inventário (baseline: 2 de 2 inexplicadas por escrito).

## Cost of Inaction

Baixo em runtime, real em decisão: a dúvida recorre a cada ciclo que toca shells (como neste), e sem o racional qualquer proposta de unificação renasce sem a evidência já coletada.

## Open Questions

- NC-2 herdada do research: o objetivo é só registrar o racional (recomendado) ou há compromisso de migração? — cabe ao decide com a pergunta ao operador embutida no veredito.
- Restrições nomeadas: `#![forbid(unsafe_code)]` nas crate roots; contratos pinados das specs 003/004/005 (embutido, predicado, 57 arquivos); carregadores são código dos managers, não do produto.

## "Pronto parece" (comportamento observável)

Um leitor novo abre o repo, encontra por superfície qual loader a carrega, por que aquela linguagem é a suportada (ou a melhor troca), e qual evidência derrubaria a decisão — sem precisar re-pesquisar KDE/GNOME.
