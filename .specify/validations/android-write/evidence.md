# Evidence — android-write: validação instrumentada no device

- **Data**: 2026-12-19
- **Device**: 2201117TY (Android 13, arm64), conectado por depuração sem fio; JDK 21 local; `-PtargetAbi=arm64-v8a`.
- **Comando**: `./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a` em `apps/android`.

## Resultado `[EV]`

`BUILD SUCCESSFUL in 4m41s` · **10 testes na suíte: 1 skipped, 0 failed** no device (Gradle: `Starting 10 tests`, `Tests 10/10 completed. (1 skipped) (0 failed)`; a linha `Finished 11 tests` do Gradle não corresponde a testes distintos e não é usada como contagem).

- Novos: `writeThroughTheProviderLandsOnTheRemote`, `emptyClosePreservesTheExistingContent`, `renameAndDeleteThroughTheProvider` — todos PASS contra o engine Go real e um remote `memory` criado por RC.
- Skipped: `cloudFileThroughTheProviderWhenCloudSectionIsProvided` (sem seção de nuvem configurada no ambiente de teste).
- Existentes: os testes de leitura anteriores seguem verdes (a rodada prévia, sem os novos, também teve 1 skipped e 0 failed).

## O que a validação encontrou (e corrigiu no teste, não no produto)

- Entradas na **raiz** de um remote `memory` são reportadas como bucket (`IsDir: true, IsBucket: true`): os testes usam subdiretório.
- `operations/stat` de path ausente responde **200 com `item: null`** (não 404): as asserções passaram a checar o item, e a espera do upload assíncrono aguarda a existência real antes de ler o conteúdo.

## Limites

- Backend `memory` no device real; backends de nuvem reais seguem `[NV]` para a escrita.
- O `[NV]` de janela Tauri/Dolphin não é afetado por esta rodada.
