# Problem Definition: operações de remote como jobs RC

- **Slug**: remote-operations
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

O usuário não consegue ver nem mexer nos arquivos de um remote pelo app: sem mount, ele só vê nomes de remotes, e qualquer copiar/mover/apagar exige o terminal (ou outro cliente).

## Affected Users & Stakeholders

- Quem gerencia remotes grandes (backup, nuvem) sem montar tudo.
- Suporte: operações feitas fora do app, sem visibilidade.

## Goals

- G1: navegar o remote (listar/stat) sem mount, um diretório por vez, com breadcrumb.
- G2: mutações de item único com preview e confirmação; destrutivas com dupla confirmação digitada.
- G3: copy/sync como job observável no painel existente, com dry-run antes de `sync/sync` e `max_delete`.
- G4: nunca motor de sync próprio; sempre acionar o rclone via RC.

## Non-Goals

- `core/command`/`backend/command`, `sync/sync` automático sem preview, paridade completa (lote, relatórios ricos).
- Lixeira/rollback (o rclone não tem por padrão).

## Success Metrics

- Um purge nunca ocorre sem preview + dupla confirmação e nunca na raiz sem digitar o nome.
- Jobs aparecem e podem ser parados; ids desambiguados por `executeId`.
- Nenhum `job/list` no loop contínuo.

## Cost of Inaction

O app fica só de observação; operações seguem no terminal.

## Open Questions

- O navegador de remote entra na UI principal ou em aba própria?
