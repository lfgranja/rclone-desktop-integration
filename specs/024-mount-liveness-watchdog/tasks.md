# Tasks: 024 mount liveness watchdog

**Spec**: `specs/024-mount-liveness-watchdog/spec.md` · **Plan**: `specs/024-mount-liveness-watchdog/plan.md`
**Formato**: `[ID] [P?] [Story] Descrição` · **[P]** = paths independentes · **[USn]** = user story.
Marcação só com `[EV]` por tarefa (disciplina de evidência do repo); nada abaixo está marcado.

## Phase 1: Setup

- [ ] T001 Criar branch/worktree própria sobre `origin/dev` e registrar a unidade no ledger
- [ ] T002 Reconfirmar o teto do probe (SC-001, 15 s) e o orçamento de consultas por ciclo

## Phase 2: Foundational (Blocking Prerequisites)

- [ ] T003 EXPECT RED: unitários + `proptest` do classificador de liveness (estados, zero falso positivo para observação saudável, monotonicidade)
- [ ] T004 Implementar o classificador puro em `libs/domain` (observação → `MountLiveness`)
- [ ] T005 EXPECT RED: contrato do probe com servidor fake (timeout, erro do daemon, resposta ok, cancelamento)
- [ ] T006 Implementar o probe cancelável com teto próprio na infra (reusar `HttpRcClient`, `mount/listmounts`, `core/pid`)
- [ ] T007 EXPECT RED: DTO + validação do payload no frontend
- [ ] T008 Implementar o comando `query_mount_liveness` com os três registros (handler, `AppManifest`, capability)

## Phase 3: User Story 1 - Detectar (P1)

- [ ] T009 [US1] Store de liveness com single-flight e limpeza de estado em falha
- [ ] T010 [US1] Seção/badge de liveness no painel de saúde do VFS (timestamp + motivo, nunca estado antigo como atual)
- [ ] T011 [US1] e2e mock: mount saudável não alarma; mount sem resposta aparece distinto
- [ ] T012 [US1] Lab ao vivo: mount FUSE real paralisado por `SIGSTOP`, classificação ≤ 15 s, evidência versionada

## Phase 4: User Story 2 - Agir (P2)

- [ ] T013 [US2] Diálogo de triagem (última resposta, latência, motivo; sem segredo)
- [ ] T014 [US2] Ações: desmontar respeitando a fila (spec 015) e tentar de novo com opções persistidas (014/017)
- [ ] T015 [US2] Testes: confirmação obrigatória, fila não descartada, opções preservadas no remount

## Phase 5: User Story 3 - Avisar (P3)

- [ ] T016 [US3] Aviso in-app acionável, uma vez por transição, sem tray
- [ ] T017 [US3] Teste do aviso e da ausência de processo quando o app fecha

## Phase 6: Polish e entrega

- [ ] T018 [P] Atualizar `AGENTS.md`/docs só se o comportamento estrutural mudar
- [ ] T019 Roteiro executado no head exato + `validate.md`
- [ ] T020 ACR, PR com mídia MDMV, CI verde e merge em `dev`
