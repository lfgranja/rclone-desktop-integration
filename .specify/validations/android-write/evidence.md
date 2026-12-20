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

## 2026-12-20 — backend de nuvem real, caminho de leitura `[EV]`

- O operador forneceu `cloud-section.ini` (credenciais de um remote real) no diretório privado do app de teste no 2201117TY; o arquivo **não** é versionado nem lido pelo agente.
- Comando: `adb shell am instrument -w -e class 'io.mmdv.rclone.DocumentsUiBridgeInstrumentedTest#cloudFileThroughTheProviderWhenCloudSectionIsProvided' io.mmdv.rclone.test/androidx.test.runner.AndroidJUnitRunner`.
- Saída: `OK (1 test)` em 89,6 s, no device 2201117TY (Android 13, arm64).
- **Escopo do que foi provado**: o teste lista o remote real, chama `operations/getfile` e abre o documento pelo provider com `openDocument(..., "r", ...)`, comparando os bytes (leitura). **A escrita em nuvem continua `[NV]`**: a escrita SAF foi validada no backend `memory` (seção anterior), não num backend de nuvem.
- Nota de método: executado via `am instrument` direto porque o `connectedDebugAndroidTest` do Gradle desinstala o APK de teste ao final (levando o `files/cloud-section.ini`); o APK de teste foi instalado com `adb install -r -t` e a seção copiada com `run-as` antes da execução. A suíte Gradle completa segue verde (10 de 10 executados, 1 skipped, 0 failed) na leitura de 2026-12-20.
- Limpeza pendente do operador: `adb shell rm /data/local/tmp/cloud-section.ini` (o teste apaga a cópia em `files/` no `finally`).

## 2026-12-20 (2) — escrita em nuvem real `[EV]` e correção da leitura

- Causa da falha anterior: o APK de teste **não declarava `INTERNET`** (`run-as … ping` → "socket: Operation not permitted"); o `OK` anterior da leitura pode ter sido um skip por `assumeTrue`. Corrigido com `apps/android/provider/src/androidTest/AndroidManifest.xml` (só o teste pede rede).
- Escrita em nuvem real, `[EV]`: `CloudWriteInstrumentedTest` escreve pelo provider (`openDocument "w"`), confere o conteúdo por `operations/getfile` e apaga o probe → `OK (1 test)`, 38,4 s, no 2201117TY (OneDrive do operador).
- Leitura reexecutada com rede, `[EV]`: `cloudFileThroughTheProviderWhenCloudSectionIsProvided` → `OK (1 test)`, 42,4 s.
- A escrita SAF em backend local segue como na seção anterior; o `[NV]` de escrita em nuvem deixa de existir com estas execuções.
- Limpeza: o teste de escrita apaga o probe e o arquivo da sonda direta e varre sobras pelos prefixos próprios (`sweepProbes`, cobre runs que morreram antes do `finally`); o teste de leitura apaga `files/cloud-section.ini` no `finally`, então a seção precisa ser recolocada para cada run (a cópia em `/data/local/tmp/cloud-section.ini` é do operador).
