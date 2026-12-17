# Evidence — Robolectric do provider (ciclo 225)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; RcloneDocumentsProviderTest `tests=6 failures=0 errors=0`; total 44 testes, 0 falhas | PASS |
| S2 | idem | 6 testes do provider PASS (roots, documento, filhos, id desconhecido, sem bytes locais, diretório) | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: Robolectric roda em JVM (sdk 34); o caminho de sucesso do proxy FD e o DocumentsUI real seguem para instrumentação. Nenhuma credencial lida.
