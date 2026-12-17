# Test roadmap — instrumentacao no device (ciclo 226)

**Escopo**: teste instrumentado do `openDocument` (proxy FD servindo bytes locais) e do fail-closed, no aparelho real do SWE (Android 13, arm64).

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:connectedDebugAndroidTest` | 2 testes PASS no device | sim (exige instalação liberada no aparelho) |
| S2 | Ler o FD aberto | bytes = conteúdo do bridge fake | sim |

**Bloqueio observado**: `INSTALL_FAILED_USER_RESTRICTED` (instalação negada pelo aparelho). Ação do SWE: habilitar "Instalar via USB" / aprovar o diálogo. `preserved-unmerged` até lá.
