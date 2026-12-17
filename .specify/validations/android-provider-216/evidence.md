# Evidence — contratos de documento e ponte SAF (ciclo 216)

**Ambiente**: worktree `.specify/queue/worktrees/android-provider-216`; JDK 21, Android SDK 35, Gradle 8.9, AGP 8.7.3, Kotlin 2.0.21.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; XML: DocumentIdsTest `tests=4 failures=0 errors=0`, SafStatusMapperTest `tests=5 failures=0 errors=0` | PASS |
| S2 | idem | `rejectsAbsoluteAndTraversalPaths`, `rejectsUnsafeRemoteNames`, `rejectsMalformedIds`, `roundTripsNamesWithSpacesAndUnicode` PASS | PASS |
| S3 | workflow `android.yml` | verificado no PR | no PR |
| S4 | gate raiz | verificado no PR | no PR |

**Limites**: o `DocumentsProvider` (roots/query/openDocument) e o bridge JNI ainda não existem; sem emulador/device. Nenhuma credencial lida.
