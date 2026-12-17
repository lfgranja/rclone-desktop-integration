# Evidence — AAR e ponte gomobile (ciclo 224)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; RcloneStatusBridgeTest 8/8 e as suítes anteriores verdes (36 no total, 0 falhas) | PASS |
| S2 | task `downloadGomobileAar` | AAR de 62.968.575 bytes baixado e hash conferido contra `5d4f42b2…` | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Limites**: teste no emulador não executado; `isDirectory` segue `null` (fallback do provider); `vfs/file-status` depende de mount VFS registrado, então no Android pode responder `outside_any_mount` → `Unmanaged` (honesto). Nenhuma credencial lida.
