# Evidence — scaffold Android provider (ciclo 215)

**Ambiente**: worktree `.specify/queue/worktrees/android-provider-215`; JDK 21.0.13.1, Android SDK 35, Gradle 8.9, AGP 8.7.3, Kotlin 2.0.21.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; XML `tests="5" failures="0" errors="0"` | PASS |
| S2 | idem (casos `invalidPercentageIsDropped`, `unknownKeyIsRejected`) | PASS no relatório | PASS |
| S3 | workflow `android.yml` | verificado no PR | no PR |
| S4 | gate raiz | verificado no PR | no PR |

**Limites**: o provider (T035/T036) e o teste em emulador ainda não existem; `openDocument`/roots não foram implementados. Nenhum device físico. Nenhuma credencial lida.
