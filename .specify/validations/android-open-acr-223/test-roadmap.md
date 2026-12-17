# Test roadmap — correções do openDocument (ciclo 223)

**Escopo**: advisories do ACR do #653: thread encerrada no erro, leitura limitada ao buffer, resultado vazio = EIO, clamp de tamanho, diretório rejeitado, KDoc de localidade. Sem AAR/emulador.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 28 testes, 0 falhas | sim |
| S2 | `copyChunk` com buffer cheio/vazio/request maior | nunca estoura o buffer | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
