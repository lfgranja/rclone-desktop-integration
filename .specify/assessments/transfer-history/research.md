# Research: transfer-history

**Pergunta decisória**: qual recorte entrega histórico, reset e desmontar tudo sem violar o invariante do `/job/list` e sem duplicar o painel existente?

**Eixo** (`sources/rc-endpoints.md`): os endpoints do daemon e o que cada um devolve.

- `core/transferred` existe no fork e devolve `{"transferred":[...]}` (sonda `[EV]` 2026-12-21; vazio sem tráfego) - histórico de transferências concluídas do processo.
- `core/stats-reset` responde 200 e zera contadores do daemon (`[EV]`).
- `mount/unmountall` responde 200 - desmonta todos os mounts do daemon (`[EV]`).
- `job/list` existe (`jobids`, `runningIds`, `finishedIds`) `[EV]`, mas o invariante do ALVO fixa zero chamadas: o snapshot de transferências deriva de `core/stats` (`transferring[].group == "job/N"`), com teste que pina a contagem.

**Síntese**: as três primeiras capacidades são aditivas e não tocam o invariante; "jobs" exigiria redesenhar o contrato de transferências. Não há evidência nova que justifique reabrir o invariante neste ciclo.
