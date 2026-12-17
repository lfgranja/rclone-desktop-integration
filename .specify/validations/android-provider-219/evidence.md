# Evidence — correções do provider SAF (ciclo 219)

**Ambiente**: worktree `.specify/queue/worktrees/android-provider-219`; JDK 21, SDK 35, Gradle 8.9.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; XML: entries 6/6, ids 5/5, availability 4/4, mapper 5/5; 0 falhas | PASS |
| S2 | idem | `usableRemotesSkipsNamesOutsideTheCharset` e `remoteCharsetIsTheConservativeSubset` PASS | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: provider não instanciado em teste (sem Robolectric/emulador); bridge JNI `[NV]`. Nenhuma credencial lida.
