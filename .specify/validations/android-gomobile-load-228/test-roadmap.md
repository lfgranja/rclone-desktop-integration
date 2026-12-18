# Test roadmap — carregar librclone no device (228)

**Escopo (C2):** carregar `libgojni.so` (AAR multi-ABI) no processo do provider e executar uma chamada RPC real (`config/listremotes`) via `GomobileRpc`. **C3:** evidência para a posse do engine Go in-process.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:connectedDebugAndroidTest` | `GomobileRpcInstrumentedTest` PASS no device arm64 | sim (instalação do device precisa estar liberada) |
| S2 | Leitura do resultado | `status=200` e `remotes` no JSON | sim |

**Bloqueio:** `INSTALL_FAILED_USER_RESTRICTED` intermitente no aparelho; `preserved-unmerged` até liberação estável.
