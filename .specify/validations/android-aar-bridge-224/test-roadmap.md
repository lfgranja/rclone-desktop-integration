# Test roadmap — AAR e ponte gomobile (ciclo 224)

**Escopo**: AAR do librclone baixado com SHA-256 e ligado ao módulo; `RcloneStatusBridge` sobre `RcloneRPC` (remotes, status, filhos, tamanho, leitura base64) testado com RPC fake. Emulador fica para o próximo ciclo.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 36 testes, 0 falhas | sim |
| S2 | AAR ausente → task baixa e confere hash | AAR com `5d4f42b2…` | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge.
