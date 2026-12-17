# Test roadmap — openDocument via proxy FD (ciclo 222)

**Escopo**: `openDocument` read-only servindo bytes por `StorageManager.openProxyFileDescriptor` sobre `StatusBridge.read/size`, com plano de chunks de 2 MiB; portas novas na ponte; `hasLocalBytes` no domínio. AAR/librclone e teste no emulador seguem `[NV]`.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 27 testes, 0 falhas | sim |
| S2 | `OpenChunks.readPlan` limites/EOF/teto de 2 MiB | casos corretos | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
