# Idea Intake: descoberta de capacidades (rc/list, fsinfo)

- **Slug**: rc-capabilities
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #9)
- **Type**: improvement

## Idea (as captured)

> "rc/list."

## Restated

Perguntar ao daemon conectado o que ele realmente expõe (`rc/list`, `operations/fsinfo`) e esconder/desabilitar na UI o que não existe, em vez de falhar com "método não encontrado" - o app fica à prova das diferenças entre fork e upstream.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: o app já sofreu com método ausente (`/vfs/file-status` só no fork; "Command not found").

## First-Glance Unknowns

- [NEEDS CLARIFICATION: rc/list custa nada? cachear por sessão?]
- [NEEDS CLARIFICATION: matriz de features (método → capacidade) fica onde?]
- [NEEDS CLARIFICATION: o que fazer quando o método some no meio da sessão?]
