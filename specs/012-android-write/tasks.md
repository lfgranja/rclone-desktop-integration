# Tasks: Android write path no provider SAF

**Spec**: `specs/012-android-write/spec.md` · **Plan**: `specs/012-android-write/plan.md`
**Formato**: `[ID] [P?] [Story] Descrição` · **[P]** = paths independentes · **[USn]** = user story.

## Phase 1: Setup

- [ ] T001 Criar worktree própria da branch `feature/012-android-write` sobre `origin/dev` e registrar a unidade no ledger
- [ ] T002 Ler `spec.md`, `plan.md` e o assess `.specify/assessments/android-write/decision.md`; confirmar as 3 condições do `go`

## Phase 2: Foundational (Blocking Prerequisites)

- [ ] T003 Probe da superfície de escrita do AAR pinado (`operations/mkdir`, `deletefile`, `movefile`, `uploadfile` ou equivalente) com teste instrumentado mínimo; falhou ⇒ parar e escalar para novo pin do fork (condição 1)
- [ ] T004 EXPECT RED: `WriteBridgeTest.kt` para a porta de escrita (contrato: create/delete/rename/upload, fail-closed, sem credencial)
- [ ] T005 Implementar a porta `WriteBridge` e a implementação `GomobileWriteBridge` sobre `GomobileRpc`
- [ ] T006 EXPECT RED + implementação do `StagedWrite` (staging privado, destino, cleanup em falha)

## Phase 3: User Story 1 - Criar e editar arquivos (P1) 🎯 MVP

- [ ] T007 [US1] EXPECT RED: `RcloneDocumentsProviderTest.kt` para `createDocument` (arquivo e diretório) e `openDocument "w"`
- [ ] T008 [US1] Implementar `createDocument` e `openDocument "w"` no provider usando `WriteBridge`/`StagedWrite`
- [ ] T009 [US1] Fail-closed: teste determinístico de falha no upload deixando o destino byte-idêntico
- [ ] T010 [US1] Serialização por documento (sem duas escritas no mesmo path)
- [ ] T011 [US1] Instrumentado no device: criar/editar pela DocumentsUI num remote real (condição 3)

## Phase 4: User Story 2 - Renomear e apagar (P2)

- [ ] T012 [US2] EXPECT RED: rename/delete (arquivo, diretório vazio, diretório não vazio recusado) + `isChildDocument`
- [ ] T013 [US2] Implementar `renameDocument`, `deleteDocument` e `isChildDocument`
- [ ] T014 [US2] Instrumentado no device: renomear/apagar pela DocumentsUI

## Phase 5: User Story 3 - Estado de upload honesto (P3)

- [ ] T015 [US3] EXPECT RED: teste de propriedade das colunas (percentual só em upload, `0..=100`; nenhum estado inventado)
- [ ] T016 [US3] Alimentar `mdmv_state`/`mdmv_percentage` a partir da escrita em voo (sem tocar o defer C3)
- [ ] T017 [US3] Instrumentado: consulta durante e após o upload

## Phase N: Polish & Cross-Cutting

- [ ] T018 [P] Rodar `-PtargetAbi=arm64-v8a ./gradlew :provider:connectedDebugAndroidTest` e registrar evidência em `.specify/validations/android-write/evidence.md`
- [ ] T019 [P] Atualizar `README.md`/`AGENTS.md` com o novo contrato (read-write SAF) e limites
- [ ] T020 Converge append-only e correção dos achados de ACR

## Dependencies & Execution Order

- T003 bloqueia tudo (condição 1).
- US1 (P1) é o MVP; US2 e US3 dependem de T005/T006.
- T018–T020 dependem das três histórias.
- Paralelo possível: T012 e T015 (arquivos de teste distintos) após T006.
