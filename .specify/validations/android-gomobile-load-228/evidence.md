# Evidence — carregar librclone no device (228)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `ANDROID_SERIAL=… ./gradlew :provider:connectedDebugAndroidTest` | código compila (`GomobileRpc` com `status.toInt()`); install recusado: `INSTALL_FAILED_USER_RESTRICTED: Install canceled by user` | **BLOCKED (device)** |

Nota: uma execução anterior no mesmo device instalou e rodou o teste do proxy FD com sucesso; a restrição de instalação reaparece de forma intermitente. O adb sem fio mudou de porta/TCP para mDNS durante a sessão.
