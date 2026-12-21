# Decision: transfer-history

- **Slug**: transfer-history
- **Decided**: 2026-12-21
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Jobs (`/job/list`) fica fora desta fatia; o invariante do ALVO permanece intocado. Gatilho: redesenho do contrato de jobs.
  2. Reset e unmountall exigem confirmação explícita na UI.
  3. Endpoint indisponível degrada honestamente (sem histórico falso).
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Painel mostra só o agora; dor #7 alta na varredura. |
| Evidence strength | strong | Sonda ao vivo do fork confirma os endpoints `[EV]`. |
| Value vs. inaction | strong | Histórico + reset + unmountall com esforço baixo. |
| Feasibility / appetite | strong | Aditivo ao painel existente, sem invariantes novos. |
| Strategic fit | adequate | Observabilidade e controle do daemon, não vira motor de sync. |
| Risk posture | adequate | unmountall é destrutivo em relação a mounts; confirmação obrigatória. |

## Verdict & Rationale

`go` condicional para o recorte A: as três capacidades são aditivas e comprovadas ao vivo; jobs fica separado por causa do invariante, com gatilho nomeado.

## Handoff to /speckit.specify

- **Concept**: A - histórico de `core/transferred`, reset de stats e unmountall confirmados.
- **Problem**: o painel é cego ao que terminou e não há como parar tudo.
- **In scope / out of scope**: histórico, reset, unmountall · fora: jobs, persistência, sync.
- **Success metrics**: histórico fiel, confirmações, degradação honesta.
- **Carried-forward open questions**: campos reais de `core/transferred` (contrato), confirmação do unmountall.
