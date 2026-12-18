# Evidence — carregar librclone no device (228)

**Device**: 2201117TY, Android 13 (SDK 33), arm64-v8a, adb sem fio (mDNS).

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a` | `BUILD SUCCESSFUL in 4m 46s`, exit 0; `GomobileRpcInstrumentedTest` PASS | PASS |
| S2 | `GomobileRpc().call("config/listremotes", "{}")` | `status == 200` e JSON com `remotes` | PASS |

**Achados**:
- O APK de teste com as duas ABIs tinha 260.607.824 B e não instalava/terminava pela rede sem fio em 180 s; filtrar `arm64-v8a` por `-PtargetAbi` reduziu para ~106 MB e instalou.
- Uma execução anterior no mesmo device já havia provado o proxy FD; a restrição `INSTALL_FAILED_USER_RESTRICTED` era intermitente/configuração do aparelho.
- O adb sem fio mudou de TCP para mDNS durante a sessão.

**C2/C3**: carregamento da lib nativa e RPC in-process provados no device; a decisão de posse do engine (Go in-process × ponte Rust) fica documentada: o engine Go já roda no processo do provider sem daemon.
**Limites**: não cobre DocumentsUI interativo nem escrita; `[NV]` para o restante.
