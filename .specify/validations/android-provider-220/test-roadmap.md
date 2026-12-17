# Test roadmap — follow-ups do provider SAF (ciclo 220)

**Escopo**: `FLAG_PARTIAL` só em arquivo (nunca em diretório) e testes negativos do flag; advisories do ACR do #650.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 22 testes, 0 falhas | sim |
| S2 | Flag em `UPLOADING`, status nulo e diretório `PARTIAL` | falso | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
