# Problem Definition: ferramentas de arquivo

- **Slug**: file-tools
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

O usuário não tem como auditar uma cópia ou medir uma pasta sem sair para o terminal: o app mostra transferências, mas não responde "os dois lados são iguais?", "qual o hash?", "quanto ocupa?".

## Affected Users & Stakeholders

- Quem faz backups grandes e precisa de confiança no resultado.
- Suporte: cópias "concluídas" sem verificação.

## Goals

- G1: `size` (com aviso de objetos sem tamanho), `hashsum`/`hashsumfile` (rotulado como linhas de hash) e `check` (dois caminhos, relatório resumido).
- G2: execução assíncrona com `job/status`, captura do output antes dos 60 s e teto de relatório com mensagem honesta.
- G3: nenhum número inventado; nenhum erro cru do daemon.
- G4: `copyurl` só com política de URL explícita; `cleanup` fora.

## Non-Goals

- Navegador de arquivos completo (check usa formulário de dois paths).
- copyurl sem política; cleanup.

## Success Metrics

- Cada ferramenta roda, mostra o relatório e nunca trava 5 s.
- `sizeless>0` e hash incompleto são rotulados.
- Relatório grande: "mostrando N de M".

## Cost of Inaction

Confiança em cópias fica na fé; pastas sem medida.

## Open Questions

- Teto do relatório (linhas/bytes)?
