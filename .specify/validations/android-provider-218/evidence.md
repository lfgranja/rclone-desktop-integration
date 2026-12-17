# Evidence — DocumentsProvider real (ciclo 218)

**Ambiente**: worktree `.specify/queue/worktrees/android-provider-218`; JDK 21, Android SDK 35, Gradle 8.9.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; XML: DocumentEntriesTest 4/4, DocumentIdsTest 4/4, ProviderAvailabilityPolicyTest 4/4, SafStatusMapperTest 5/5, 0 falhas | PASS |
| S2 | build acima | `RcloneDocumentsProvider` compila; manifest com provider exportado, `MANAGE_DOCUMENTS` e intent `DOCUMENTS_PROVIDER` | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: sem Robolectric/emulador, o provider não é instanciado em teste; `openDocument` falha fechado porque o data plane do rclone não está ligado. Bridge JNI `[NV]`. Nenhuma credencial lida.
