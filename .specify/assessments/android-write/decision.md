# Decision: Android write path no provider SAF

- **Slug**: android-write
- **Decided**: 2026-12-19
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. A fase de implementação comprova que o AAR pinado registra as operações de escrita necessárias; se não comprovar, o ciclo para e escala para um novo pin do fork (nunca simula a capacidade).
  2. O teste determinístico prova fail-closed: falha de escrita deixa o destino intacto.
  3. Os caminhos críticos são validados no device 2201117TY antes do merge da implementação.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | O provider só sobrescreve métodos de leitura (`[EV]` no código); o P4 pede estado de upload. |
| Evidence strength | adequate | Código e contrato de ids verificados; docs de SAF/RC são autoridades externas; superfície de escrita do AAR `[NV]`. |
| Value vs. inaction | strong | Sem escrita, o Android fica read-only e o usuário precisa de outra ferramenta. |
| Feasibility / appetite | adequate | Reusa o engine (RC genérico) e as validações existentes; uma spec própria, sem dependência de novo fork se a condição 1 passar. |
| Strategic fit | strong | É o P4 do produto e a metade que falta do gerenciamento de arquivos no Android. |
| Risk posture | adequate | Risco de perda de dados mitigado pelo staging fail-closed; reversível por ser uma feature isolada no provider. |

## Verdict & Rationale

`go` condicional: o problema é real e verificado, a arquitetura permite (chamada RC genérica já usada pela leitura), e o risco é mitigável pela estratégia de staging com fail-closed. As condições são verificáveis no specify/implement e nunca são presumidas.

## If go — Handoff to /speckit.specify

- **Concept**: Option A — SAF write over RC operations with staged content writes.
- **Problem**: o provider SAF Android não permite alterar arquivos; falta criar/editar/renomear/apagar.
- **Chosen approach**: Option A — metadados por operações RC, conteúdo por staging + upload no fechamento.
- **In scope / out of scope**: SAF write (create/delete/rename/open "w"/isChild) e colunas de estado honestas · fora: sync, conflitos, upload em background, UI de status, outras plataformas.
- **Success metrics**: escrita real pela DocumentsUI num remote real; falha deixa intacto; zero segredos; testes JVM + device.
- **Carried-forward open questions**: superfície de escrita do AAR `[NV]`; política de overwrite; o que as colunas mostram durante o upload.
