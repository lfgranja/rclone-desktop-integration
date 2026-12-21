# Problem Definition: histórico de transferências e desmontar tudo

- **Slug**: transfer-history
- **Created**: 2026-12-21
- **Inputs used**: intake.md · research.md

## Problem Statement

O painel de transferências mostra apenas o agora: transferências concluídas somem sem histórico, os contadores do daemon não podem ser zerados pela UI, e desmontar todos os remotes exige repetir a ação remote a remote.

## Affected Users & Stakeholders

- Quem acompanha cópias longas e quer ver o que terminou (e limpar a lista).
- Quem quer parar tudo antes de fechar o daemon.
- Suporte: relatos de "sumiu" quando a transferência termina e sai da lista.

## Goals

- G1: histórico das transferências concluídas do daemon, com nome, tamanho e desfecho.
- G2: zerar os contadores do daemon com ação explícita e confirmação.
- G3: desmontar todos os remotes com uma ação explícita e confirmação.
- G4: nada de estado local persistido - o daemon é a verdade.

## Non-Goals

- Lista de jobs do daemon (`/job/list`): invariante do ALVO fixa zero chamadas; reabrir exige redesenho do contrato.
- Motor de sync próprio.
- Apagar arquivos ou alterar remotes no unmountall além do que o rclone faz.

## Success Metrics

- O histórico exibe o que `core/transferred` devolve, sem inventar números.
- Reset e unmountall só após confirmação explícita; a UI reflete o resultado.
- Endpoint indisponível degrada honestamente (sem histórico falso).

## Cost of Inaction

O painel continua cego ao que terminou e o usuário não tem como parar tudo de uma vez.

## Open Questions

- NC-1: jobs entra? Resolvida no decide: sai deste escopo com gatilho nomeado.
