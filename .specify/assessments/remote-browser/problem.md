# Problem Definition: navegador e operações de remote

- **Slug**: remote-browser
- **Created**: 2026-12-21
- **Inputs used**: intake.md · research.md

## Problem Statement

Para criar uma pasta, mover, apagar ou copiar algo num remote, o usuário sai do app e volta ao terminal: o app mostra remotes e mounts, mas não navega no conteúdo nem executa operações, embora o daemon já as exponha via RC.

## Affected Users & Stakeholders

- Quem gerencia arquivos em remotes pela GUI.
- Suporte: operações feitas à mão no terminal, sem confirmação padronizada.

## Goals

- G1: navegar no conteúdo de um remote (listar e inspecionar).
- G2: executar operações (criar pasta, mover, apagar, copiar/sync) acionando o rclone via RC.
- G3: confirmação explícita para ações destrutivas; nunca apagar sem ela.
- G4: desabilitar o que o backend não suporta usando o mapa de capacidades (spec 019).
- G5: acompanhar cópias assíncronas pelo painel de transferências existente, sem motor de sync próprio.

## Non-Goals

- Motor de sync/conflitos próprio (anti-meta do projeto).
- Editar conteúdo de arquivos, upload/download interativo.
- Operações em massa sem confirmação.

## Success Metrics

- Listar e criar pasta funcionam num remote local.
- Apagar/mover exigem confirmação e reportam o resultado.
- Ação não suportada pelo backend aparece desabilitada, nunca falha.
- Cópia assíncrona aparece no painel de transferências.

## Cost of Inaction

O app segue observador; o terminal segue sendo necessário para o básico.

## Open Questions

Nenhuma aberta: o recorte (destrutivas com confirmação; sync como disparo único) é decidido no shape.
