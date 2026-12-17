# Evidence — instrumentacao no device (ciclo 226)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `ANDROID_SERIAL=192.168.100.102:37609 ./gradlew :provider:connectedDebugAndroidTest` | compilou e tentou instalar; `INSTALL_FAILED_USER_RESTRICTED: Install canceled by user` | **BLOCKED** (device) |

`adb devices` mostra o aparelho (`device`, SDK 33, arm64-v8a), mas o aparelho recusa a instalação do APK de teste.
