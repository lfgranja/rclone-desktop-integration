# Decision: unmount seguro com fila de uploads

- **Slug**: safe-unmount
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Depende de #3 (mount-options): sem `vfs-cache-mode > off` a fila não existe - implementar depois/em conjunto.
  2. Nunca bloqueio rígido: o fluxo é aviso + dreno com timeout/cancelar + escape para o comportamento nativo.
  3. Sonda do fork confirma `vfs/queue`/`vfs/stats`; falhou ⇒ parar e escalar.
  4. O gate na parada do daemon é incluído ou explicitamente separado em outra fatia.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor #2 de maior impacto (perda de dados), com issues abertas desde 2022. |
| Evidence strength | strong | Semântica de `vfs/queue` e do unmount confirmada em docs + código; fork `[NV]`. |
| Value vs. inaction | strong | Evita perda silenciosa. |
| Feasibility / appetite | adequate | Depende de #3; polling e timeout exigem cuidado. |
| Strategic fit | strong | É o diferencial "estado honesto do mount". |
| Risk posture | adequate | Sem bloqueio rígido; corrida final documentada. |

## Verdict & Rationale

`go` condicional: o desenho honesto é B, amarrado a #3 e sem bloqueio rígido. O que não está provado (fork, timeout ideal) vira condição/questão.

## Handoff to /speckit.specify

- **Concept**: Option B — aviso + dreno com escape, também na parada do daemon.
- **Problem**: unmount/shutdown esconde uploads pendentes.
- **In scope / out of scope**: aviso, dreno acelerado com polling/timeout, escape, gate na parada · fora: dreno atômico, resolução de erros permanentes.
- **Success metrics**: aviso com números reais; nunca deadlock; comportamento nativo no escape.
- **Carried-forward open questions**: timeout; escopo do gate do daemon; sonda do fork.
