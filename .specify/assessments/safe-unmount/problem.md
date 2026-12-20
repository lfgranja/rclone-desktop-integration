# Problem Definition: unmount seguro com fila de uploads

- **Slug**: safe-unmount
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

O usuário desmonta ou fecha o app acreditando que os arquivos foram salvos, mas uploads ainda pendentes no cache de escrita podem ser cancelados pelo unmount - e não há nenhuma indicação disso na interface.

## Affected Users & Stakeholders

- Quem escreve em mounts com cache de escrita (ou adotou daemon com flags próprias).
- Suporte: relatos de arquivos "desaparecidos".

## Goals

- G1: antes de desmontar/parar, mostrar uploads pendentes (itens/bytes) quando a fila for observável.
- G2: oferecer "aguardar" (acelera e acompanha, com timeout e cancelar) e "desmontar mesmo assim" (nunca bloquear rígido).
- G3: nunca travar a UI nem esperar indefinidamente.
- G4: comportamento honesto quando a fila não é observável (cache off): sem falso "tudo salvo".

## Non-Goals

- Primitiva de dreno atômica (o rclone não tem).
- Garantia de sincronização (a fila só vê arquivos fechados).
- Motor de sync.

## Success Metrics

- Com fila pendente, o aviso aparece com números do `vfs/queue`.
- "Desmontar mesmo assim" mantém o comportamento nativo (retomada no próximo run).
- Nenhum deadlock; timeout sempre encerra.

## Cost of Inaction

Perda silenciosa de dados - o pior tipo de falha.

## Open Questions

- Timeout default do dreno?
- O gate na parada do daemon entra nesta fatia?
