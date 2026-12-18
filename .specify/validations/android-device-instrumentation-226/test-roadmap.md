# Test roadmap — instrumentacao no device (ciclo 226)

**Escopo**: teste instrumentado do `openDocument` (proxy FD servindo bytes locais) e do fail-closed, no aparelho real do SWE (Android 13, arm64).

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:connectedDebugAndroidTest` | 2 testes PASS no device | sim (exige instalação liberada no aparelho) |
| S2 | Ler o FD aberto | bytes = conteúdo do bridge fake | sim |

**Resultado**: PASS no device real em 2026-12-17 (ver evidence.md).
