# Test roadmap — correções do provider SAF (ciclo 219)

**Escopo**: corrigir os advisories do ACR do #649: remotes fora do charset não derrubam `queryRoots`; `queryDocument` usa `StatusBridge.isDirectory` (fallback root); `FLAG_PARTIAL` no estado `Partial`. Sem bridge JNI/emulador.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 20 testes, 0 falhas | sim |
| S2 | `usableRemotes` com nomes inválidos | filtra, não lança | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
