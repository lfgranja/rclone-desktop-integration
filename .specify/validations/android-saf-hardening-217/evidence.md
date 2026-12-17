# Evidence — hardening SAF e disponibilidade (ciclo 217)

**Ambiente**: worktree `.specify/queue/worktrees/android-saf-217`; JDK 21, Android SDK 35, Gradle 8.9.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; XML: DocumentIdsTest `tests=4 failures=0`, ProviderAvailabilityPolicyTest `tests=4 failures=0`, SafStatusMapperTest `tests=5 failures=0` | PASS |
| S2 | idem | `rejectsMalformedAndNonCanonicalIds`, `rejectsUnsafeRemoteNames`, `rejectsAbsoluteAndTraversalPaths` PASS | PASS |
| S3 | idem | `ProviderAvailabilityPolicyTest` 4/4 PASS | PASS |
| S4 | CI do PR | verificado no PR | no PR |

**Limites**: `RcloneDocumentsProvider`, `openDocument`, bridge JNI e e2e em emulador continuam `[NV]`. Nenhuma credencial lida.
