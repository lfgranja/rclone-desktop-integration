# Problem Definition: histórico de transferências + jobs

- **Slug**: transfer-history
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

O painel de transferências só mostra o "agora": quando uma cópia termina ou falha, ela some e o usuário não consegue saber depois o que aconteceu, com que arquivo, tamanho ou horário.

## Affected Users & Stakeholders

- Quem acompanha cópias grandes ou em lote e fecha o app depois.
- Suporte: "minha cópia terminou?" sem resposta.

## Goals

- G1: mostrar as transferências concluídas/falhas da sessão do rclone com nome, tamanho, o quê e tempos, deduplicadas.
- G2: rotular claramente "desta sessão do rclone" e nunca inventar persistência.
- G3: erro do daemon nunca é exibido como texto (só "falhou"), preservando a redação atual.
- G4: jobs consultáveis sob demanda, sem poll contínuo de `job/list`.
- G5: reset só por gesto explícito e escopado a `group`.

## Non-Goals

- Histórico persistente entre reinícios (exige decisão ADR 0008/constituição).
- `finishedIds` como histórico (acumula RPC, não transferências).
- Reset global.

## Success Metrics

- Uma transferência concluída pelo mount aparece no painel com nome/tamanho/tempo.
- Nenhum `/job/list` no loop de 2 s (o teste existente continua verde).
- Nenhum texto de erro do daemon na UI.
- Duplicatas do mesmo `(group,name,completed_at,what)` aparecem uma vez.

## Cost of Inaction

O usuário continua sem saber o que aconteceu e recorre a logs do rclone.

## Open Questions

- Exportação (opção C) entra nesta fatia?
