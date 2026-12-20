# Problem Definition: descoberta de capacidades

- **Slug**: rc-capabilities
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Hoje o app oferece ações sem saber se o daemon conectado (fork ou upstream, com este backend) as registra: o usuário só descobre no clique, com "método não encontrado" ou erro genérico.

## Affected Users & Stakeholders

- Qualquer usuário de ação dependente do daemon/backend.
- Suporte: erros sem motivo.

## Goals

- G1: saber, por sessão, quais métodos RC o daemon registra (`rc/list`).
- G2: saber, por fs, quais features o backend suporta (`fsinfo`), com resultado tri-estado.
- G3: UI que esconde o impossível, desabilita com motivo o não suportado e nunca habilita o não provado.
- G4: cache correto (sessão para o daemon, TTL para o fs) e nunca sondar no caminho do menu.

## Non-Goals

- Habilitar métodos perigosos pela presença (a allow-list do app manda).
- Persistir capacidades entre sessões.
- Matriz estática por versão como fonte de verdade.

## Success Metrics

- Uma ação não registrada nunca aparece habilitada.
- O caso `Features` capitalizado é lido corretamente (bug atual).
- Nenhuma sonda extra no caminho do menu.
- Falha de sonda ⇒ `Unknown` (não desliga tudo).

## Cost of Inaction

Cliques que falham e ações suportadas escondidas por engano (casing).

## Open Questions

- A matriz cobre só ações do menu/broker ou toda a UI?
