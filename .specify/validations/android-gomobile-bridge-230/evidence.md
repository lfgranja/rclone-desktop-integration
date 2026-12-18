# Evidence — ponte de bytes Go no device (230)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a` | compilou; `DeviceException: No connected devices!` | **BLOCKED (device)** |

Reconexão tentada: `adb connect 192.168.100.102:37609` -> Connection refused; `adb mdns services` vazio. Nenhuma credencial lida.
