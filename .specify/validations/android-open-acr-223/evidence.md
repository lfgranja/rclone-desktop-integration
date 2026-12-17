# Evidence — correções do openDocument (ciclo 223)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; 28 testes, 0 falhas (entries 8, ids 5, chunks 5, disponibilidade 4, mapper 6) | PASS |
| S2 | idem | `copyChunkRespectsBufferAndRequest` PASS | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: o callback do proxy FD continua sem teste JVM; AAR/emulador `[NV]`. Nenhuma credencial lida.
