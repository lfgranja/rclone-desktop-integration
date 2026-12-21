# Concept: transfer-history

- **Slug**: transfer-history
- **Created**: 2026-12-21
- **Recommended option**: A

## Options

### Option A - Histórico + reset + desmontar tudo (sem jobs)
Painel com as transferências concluídas de `core/transferred`; botões confirmados para `core/stats-reset` e `mount/unmountall`.
- Prós: usa só API existente, não toca o invariante do `/job/list`, esforço baixo, fecha a dor #7.
- Contras: sem inspeção de jobs individuais.

### Option B - Incluir jobs (`job/list`)
Lista de jobs com ids e estado.
- Prós: mais visibilidade do daemon.
- Contras: viola o invariante do ALVO (zero chamadas a `/job/list`); exige redesenho do contrato de transferências antes.

### Option C - Do nothing
- Prós: zero risco. Contras: a dor continua e o custo é baixo.

## Recommendation

**A**, com o recorte de jobs explicitamente separado: quando o contrato de jobs for redesenhado (ex.: `runningIds` consumido por um fluxo de parada por grupo, não por polling), reavalia-se.

## Out of Scope (for the recommended option)

Lista de jobs; persistência de histórico entre execuções do daemon; sync próprio.

## Assumptions to Validate

- `core/transferred` devolve itens com campos suficientes para o histórico (nome, tamanho, desfecho) - validar no adapter com contrato.
- `mount/unmountall` não exige parâmetro e a UI reflete o resultado pelo refresh existente.
