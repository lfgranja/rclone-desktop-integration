# Evidence — follow-ups do provider SAF (ciclo 220)

**Ambiente**: worktree `.specify/queue/worktrees/android-provider-220`; JDK 21, SDK 35, Gradle 8.9.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; DocumentEntriesTest `tests=8 failures=0`; demais suítes 5/4/5; total 22 | PASS |
| S2 | idem | `nonPartialStatesDoNotCarryTheFlag` e `directoriesNeverCarryThePartialFlag` PASS | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: bridge JNI e emulador seguem `[NV]`. Nenhuma credencial lida.
