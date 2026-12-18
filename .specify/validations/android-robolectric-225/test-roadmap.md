# Test roadmap — Robolectric do provider (ciclo 225)

**Escopo**: testes JVM-Robolectric de `queryRoots`/`queryDocument`/`queryChildDocuments`/`openDocument` com bridge fake, sem emulador. **Autoridade**: assess SAF (`go`), spec 001 US4.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 44 testes, 0 falhas | sim |
| S2 | roots filtra remote inválido; documento carrega estado/percentual; filhos; open rejeita sem bytes locais e diretório; id desconhecido | casos PASS | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
