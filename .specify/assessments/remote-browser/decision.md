# Decision: remote-browser

- **Slug**: remote-browser
- **Decided**: 2026-12-21
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Toda ação destrutiva (apagar, mover) exige confirmação em dois passos; nunca apaga sem ela.
  2. Ações são gateadas por `operations/fsinfo` (spec 019); descoberta indisponível não esconde (fail-open) mas o daemon decide.
  3. Cópia é um disparo único de `sync/copy` async; o acompanhamento usa o painel de transferências existente, sem motor de sync próprio.
  4. O caminho do remote é validado (mesmo guard de nome do 017) antes de qualquer operação.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | O terminal é necessário para o básico; dor #5/#14. |
| Evidence strength | strong | Todos os endpoints observados ao vivo `[EV]`. |
| Value vs. inaction | strong | Fecha o ciclo observador → executor pela RC. |
| Feasibility / appetite | adequate | UI nova razoável; delete exige confirmação bem desenhada. |
| Strategic fit | strong | rclone executa, o app aciona e mostra (anti-meta respeitada). |
| Risk posture | adequate | Operações destrutivas mitigadas por confirmação + gate de fsinfo. |

## Verdict & Rationale

`go` condicional para A: as operações existem, o mapa de capacidades já gateia, e o painel de transferências acompanha o job. O risco é de UI destrutiva, mitigado pela confirmação obrigatória.

## Handoff to /speckit.specify

- **Concept**: A - navegador por remote com operações confirmadas e cópia como job.
- **Problem**: sem navegação/operações na GUI; terminal necessário.
- **In scope / out of scope**: listar, stat, criar pasta, mover, apagar, copiar async · fora: motor de sync, upload/download, massa.
- **Success metrics**: operações básicas funcionam, destrutivas confirmadas, não suportadas desabilitadas, job no painel.
- **Carried-forward open questions**: nenhuma.
