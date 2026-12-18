# Evidence — AAR multi-ABI (ciclo 227)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | `BUILD SUCCESSFUL`; task baixou o AAR novo e conferiu o SHA-256 `062f981a…`; 44 testes | PASS |
| S2 | `unzip -l gomobile-multi.aar` | `arm64-v8a/libgojni.so` 106.457.536 B + `x86_64/libgojni.so` 152.414.352 B; AAR 111.321.910 B | PASS |
| S3 | CI do PR | verificado no PR | no PR |

**Asset**: https://github.com/lfgranja/rclone/releases/download/v1.76.0-beta.10544.45a804510.001-vfs-file-status/gomobile-multi.aar (o `gomobile.aar` antigo permanece, não sobrescrito). **Limites**: arm64 empacotado, mas o carregamento real no aparelho depende da ponte JNI (ainda `[NV]`).
