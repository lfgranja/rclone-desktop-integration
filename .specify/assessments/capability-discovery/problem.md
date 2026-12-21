# Problem Definition: descoberta de capacidades

- **Slug**: capability-discovery
- **Created**: 2026-12-21
- **Inputs used**: intake.md · research.md

## Problem Statement

O app mostra ações fixas e só descobre que o daemon não as suporta quando a chamada falha: um daemon antigo sem `core/transferred` mostra um histórico que nunca carrega, um backend sem suporte a move mostra um botão que erra, e não há como saber o que aquele daemon pode fazer antes de tentar.

## Affected Users & Stakeholders

- Quem roda daemons de versões diferentes (stock antigo, fork).
- Suporte: erros de "método não encontrado" que parecem bugs do app.

## Goals

- G1: mapear os métodos RC que o daemon serve (`rc/list`) e as features por fs (`operations/fsinfo`).
- G2: esconder ou desabilitar ações que o daemon comprovadamente não tem, com motivo visível.
- G3: quando a descoberta falha ou é desconhecida, mostrar a ação como hoje (degradação honesta, nunca fingir ausência).
- G4: nada de estado persistido - o mapa é da sessão.

## Non-Goals

- Implementar as operações do #7 (este é o habilitante).
- Persistir capacidades entre sessões.
- Mudar a API do daemon.

## Success Metrics

- Com o daemon respondendo, uma ação sem método é desabilitada com motivo, sem chamada.
- Descoberta indisponível → comportamento de hoje, sem erro novo na UI.
- O mapa nunca afirma capacidade que o daemon não anunciou.

## Cost of Inaction

Cada feature nova precisa inventar seu próprio jeito de degradar, e o usuário vê botões que falham.

## Open Questions

Nenhuma: o recorte do #7 fica fora.
