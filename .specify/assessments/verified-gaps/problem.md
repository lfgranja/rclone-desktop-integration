# Problem Definition: verified-gaps

- **Slug**: verified-gaps
- **Created**: 2026-12-22
- **Inputs used**: intake.md · research.md

## Problem Statement

O escopo entregue tem quatro frentes não verificadas: o app Android não consegue mostrar status por arquivo porque o fork não expõe status sem mount; temas do Dolphin seguem sem prova enquanto a lista já foi provada mas o registro diz o contrário; quatro testes baratos que as ACRs prometeram não existem; e o e2e agregado depende de um servidor aquecido localmente.

## Affected Users & Stakeholders

- Quem mantém o projeto: confiança nos registros e nos testes.
- Usuários Android: status por arquivo indisponível (exibido honestamente).
- Quem roda o gate localmente: flake do e2e.

## Goals

- G1: decidir com evidência o que fazer em cada frente.
- G2: fechar o que é barato e verificável agora (testes, timeout, registro).
- G3: manter bloqueados o que depende de gatilho, sem inventar trabalho.

## Non-Goals

- Trabalho Go no fork para destravar o Android (fora deste repo).
- Empacotar o plugin Dolphin.
- Mudar a semântica do gate e2e para preview sem SDD.

## Success Metrics

- Cada frente com veredito + próxima ação concreta.
- O lote barato virando incremento mesclado.

## Cost of Inaction

Registros errados (Dolphin) e lacunas de teste acumulando falso-verde.

## Open Questions

Nenhuma: os eixos responderam.
