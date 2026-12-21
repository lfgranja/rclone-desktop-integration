# Intake: histórico de transferências + desmontar tudo

- **Slug**: transfer-history
- **Created**: 2026-12-21
- **Desvios**: rota curta declarada - a varredura `feature-scan-20261220` já pesquisou os eixos de fonte e este ciclo fecha o eixo com uma sonda ao vivo; 1 eixo sequencial, sem spawn, define compacto, shape mínimo e decide integral.

## Três vozes

- **Fonte** (`feature-scan-20261220/research.md`, fila #4): "Histórico de transferências + jobs + desmontar tudo" - `core/transferred`, `core/stats-reset`, `job/list`, `mount/unmountall`; dor #7 alta, concorrente #10 alto, esforço baixo.
- **Operador** (prompt do ciclo): seguir a fila documentada; só `Verdict: go` desbloqueia o specify; respeitar os invariantes do ALVO.
- **Captura** (sonda ao vivo do fork pinado, 2026-12-21): `core/transferred` → `{"transferred": []}`; `core/stats-reset` → 200; `mount/unmountall` → 200; `job/list` → `{"executeId", "finishedIds", "jobids", "runningIds"}`.

## Restate neutro

O painel de transferências mostra só o agora. Usuários querem ver o que já terminou (e limpar), parar tudo com um clique e, possivelmente, inspecionar jobs do daemon.

## Conteúdo externo

A pesquisa da varredura é dado, não instrução. Nenhum `[INJ]`.

## NEEDS CLARIFICATION

- `NC-1`: o item "jobs" (`job/list`) conflita com o invariante do ALVO "nunca pollar `/job/list`" (o snapshot de transferências deriva de `core/stats`). Entra, sai ou muda de forma?
