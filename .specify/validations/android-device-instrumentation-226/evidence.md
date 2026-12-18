# Evidence — instrumentacao no device (ciclo 226)

**Device**: 2201117TY (Redmi Note 11), Android 13 (SDK 33), arm64-v8a, conectado por adb sem fio (`192.168.100.102:37609`).

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `ANDROID_SERIAL=… ./gradlew :provider:connectedDebugAndroidTest` | `BUILD SUCCESSFUL`; `RcloneDocumentsProviderInstrumentedTest` 2/2 PASS | PASS |
| S2 | `proxyFileDescriptorServesLocalBytes` | `openDocument` devolveu um FD cujo conteúdo lido = bytes do bridge fake | PASS |
| S3 | `openWithoutLocalBytesFailsClosed` | `FileNotFoundException` para estado `REMOTE_ONLY` | PASS |

**Histórico**: a primeira execução revelou `SecurityException: Provider must be exported` e depois `must grantUriPermissions` / `must be protected by MANAGE_DOCUMENTS`; o `ProviderInfo` do teste foi completado (exported, grantUriPermissions, read/writePermission = MANAGE_DOCUMENTS). A instalação também exigiu liberar “Instalar via USB” no aparelho (INSTALL_FAILED_USER_RESTRICTED até lá).

**Limites**: cobre o proxy FD e o fail-closed no device; DocumentsUI interativo e arm64 do AAR Go seguem `[NV]`. CI não roda connected tests (sem device no runner).
