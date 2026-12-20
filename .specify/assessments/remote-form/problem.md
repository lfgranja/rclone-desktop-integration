# Problem Definition: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Criar um remote hoje significa decorar nomes de parâmetros e digitá-los como `chave=valor` num textarea, sem tipos, defaults ou ajuda - e um typo só aparece como erro críptico do backend (ou pior, vira um remote meio-configurado).

## Affected Users & Stakeholders

- Quem adiciona a primeira conta ou troca de provedor.
- Suporte: erros de parâmetro sem contexto.

## Goals

- G1: no criar, escolher o provider de uma lista e preencher campos tipados com defaults/ajuda/exemplos do próprio rclone.
- G2: nunca exibir nem pré-preencher segredo (`Sensitive` ou `IsPassword`).
- G3: manter o editor bruto como fallback rotulado.
- G4: não quebrar o wizard OAuth existente.

## Non-Goals

- Editar valores existentes com read-back (defer).
- Generalizar o wizard OAuth para perguntas arbitrárias (fatia própria).
- Substituir o editor bruto.

## Success Metrics

- Um remote criado pelo formulário tem os mesmos parâmetros que o texto livre equivalente.
- Campos sensíveis aparecem mascarados e nunca são preenchidos.
- O OAuth segue funcionando pelo wizard.
- Fallback rotulado quando o schema falha.

## Cost of Inaction

Setup de remotes continua sendo a maior fonte de erro de uso.

## Open Questions

- O cache do schema é por sessão apenas?
