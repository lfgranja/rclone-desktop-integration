# Decision: operações de remote como jobs RC

- **Slug**: remote-operations
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `operations/list|stat` para a fatia B e `_async`/`job/status|stop` para C/D (falhou ⇒ manter A e escalar).
  2. Raiz do remote provada (`""` vs `"."`) antes de qualquer mutação.
  3. Mutações só com preview read-only, re-`stat` (TOCTOU), confirmação dupla digitada para destrutivas e `sync/sync` sempre precedido de dry-run; `max_delete` como trava.
  4. `fsinfo` é advisory e o casing `Features` é corrigido antes de gatear UI.
  5. Anti-metas: sempre acionar o rclone via RC; nunca `core/command`/`backend/command`; `_config` em whitelist.
  6. Base do rclone do fork ≥ 1.74.3 (advisories críticas do RC) verificada.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Ausência de navegação/execução no remote é lacuna real e frequente. |
| Evidence strength | strong | Endpoints, código e o app lidos; daemon servido `[NV]`. |
| Value vs. inaction | strong | B já entrega navegação; C/D transformam o app em executor. |
| Feasibility / appetite | adequate | B e C são tratáveis; D exige preview e sonda. |
| Strategic fit | strong | Aciona o rclone via RC e mostra o resultado (modelo do produto). |
| Risk posture | adequate | Destrutividade mitigada por preview/dupla confirmação/dry-run; advisories condicionados à base. |

## Verdict & Rationale

`go` condicional em fases B→C→D. O risco destrutivo é real, mas mitigável pelas condições; a sonda do daemon é o que falta para fechar.

## Handoff to /speckit.specify

- **Concept**: Option B primeiro (navegador read-only), C em seguida, D condicional.
- **Problem**: sem navegação/operação no remote pelo app.
- **In scope / out of scope**: navegar, CRUD de item, copy/sync com preview · fora: `core/command`, lote, paridade completa.
- **Success metrics**: purge nunca sem preview+dupla confirmação; jobs paráveis; zero poll de job/list.
- **Carried-forward open questions**: posição do navegador; raiz; sonda do fork.
