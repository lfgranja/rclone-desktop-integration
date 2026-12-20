# Idea Research: unmount seguro com fila de uploads

- **Slug**: safe-unmount
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para bloquear/avisar o unmount enquanto houver uploads pendentes?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/unmount-gate.md`.

## Users & Demand

Dor #2 (desmontar antes do write-back perde arquivos) é a de maior impacto; pedidos por unmount seguro existem desde 2022 (#8767/#6490/#7091).

## Prior Art

O rclone expõe `vfs/queue` e `vfs/queue-set-expiry`, mas **não** tem `vfs/sync`/`vfs/wait`; o mantenedor recomenda consultar o RC antes de desmontar; `mount/unmount` cancela a fila e retoma no próximo start. Nenhum concorrente citado implementa dreno.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- `vfs/queue` só lista arquivos **fechados**; fila zero ≠ sincronizado `[EV]`.
- Cache off (default do app): fila vazia, sem `diskCache` `[EV]`.
- O app hoje desmonta sem checar a fila e para o daemon sem checar a fila `[EV]` (repo).
- Backoff até 5 min e erros permanentes nunca zeram a fila → timeout/cancelamento obrigatórios `[EV]`.

## Evidence Against the Idea

Bloqueio rígido é falso gate (não vê writers abertos, não vê nada com cache off); dreno pode nunca terminar; espera na thread de eventos travaria a UI.

## Síntese

`go` condicional para um fluxo **avisar + drenar com escape** (e o mesmo gate na parada do daemon), nunca bloqueio rígido: mostrar itens/bytes da fila, botão "Aguardar" que acelera `queue-set-expiry` e faz polling com timeout/cancelar, e "Desconectar mesmo assim" que preserva o comportamento nativo (retomada no próximo run). Condicionado a #3 (mount-options) para que a fila exista (cache > off). `kill`: bloqueio rígido e qualquer espera síncrona na thread de eventos.

## Gaps & Open Questions

- `[NV]` a superfície do fork pinado para `vfs/queue`/`vfs/stats`.
- `[NEEDS CLARIFICATION: timeout default do dreno?]`
- `[NEEDS CLARIFICATION: o gate na parada do daemon é desta fatia ou separado?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, forum.rclone.org) sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (branch `confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/unmount-gate.md` §6 (S1 rc, S9 mount docs, S2 código, S3-S8 issues/fórum, repo).
