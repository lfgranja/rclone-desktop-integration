# Evidence — openDocument via proxy FD (ciclo 222)

**Ambiente**: worktree `.specify/queue/worktrees/android-open-222`; JDK 21, SDK 35, Gradle 8.9. AAR do librclone medido no host (63 MB/amd64), ainda não integrado.

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; 27 testes, 0 falhas (entries 8, ids 5, chunks 4, disponibilidade 4, mapper 6) | PASS |
| S2 | idem | `OpenChunksTest` 4/4 (após corrigir a aritmética do caso de 5 MiB) | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: sem Robolectric/emulador, o callback do proxy FD não é exercitado; a fonte de bytes real (librclone) é `[NV]`. Nenhuma credencial lida.
