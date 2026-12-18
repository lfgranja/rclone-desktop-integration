# Test roadmap — ponte de bytes Go no device (230)

**Escopo**: `GomobileStatusBridge` (StatusBridge sobre `GomobileRpc`: remotes/status/filhos via RcloneStatusBridge; `size` por `operations/list`; `read` por `operations/getfile`) e teste instrumentado criando um remote local temporário e lendo um arquivo real. **Bloqueio**: device desconectou durante a execução.

| ID | Passo | Esperado | Estado |
|---|---|---|---|
| S1 | `connectedDebugAndroidTest -PtargetAbi=arm64-v8a` | teste PASS | BLOCKED (No connected devices) |

Retomar quando `adb devices` mostrar o aparelho.
