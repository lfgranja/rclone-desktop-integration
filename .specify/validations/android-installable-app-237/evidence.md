# Evidence — app Android instalável (237)

Device: 2201117TY (Android 13, arm64), 2026-12-18. Worktree `android-app-237`, branch
`feat/237-android-installable-app`, base `origin/dev = acf47ae`.

| ID | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `./gradlew :app:assembleDebug -PtargetAbi=arm64-v8a` | `BUILD SUCCESSFUL in 1m 18s`; `app-debug.apk` 102,3 MB (AAR nativo arm64 empacotado) | PASS [EV] |
| S2 | `adb install -r -t app-debug.apk` (após `adb uninstall io.mmdv.rclone.test`, que ocupava a autoridade) | `Success` | PASS [EV] |
| S3 | `adb shell dumpsys package io.mmdv.rclone` | `Provider{4bb652b io.mmdv.rclone/.RcloneDocumentsProvider}` | PASS [EV] |
| S4 | `am start -n io.mmdv.rclone/io.mmdv.rclone.app.MainActivity` + uiautomator dump | textos `rclone` e `Nenhum remote configurado. O provider SAF aparece na DocumentsUI com uma raiz por remote.` (engine carregou e respondeu vazio honestamente) | PASS [EV] |
| S5 | CI Android (`android.yml`): `:provider:testDebugUnitTest :app:assembleDebug` | pendente do run remoto no PR | PENDING |

Captura real da atividade em `docs/media/android-installable-app-237/assets/app-main.png`
(redigida? não há dado pessoal na tela; status bar sem conta).

## Notas

- O APK de teste instrumentado e o app real disputam a autoridade `io.mmdv.rclone.documents`; só um
  pode estar instalado. O teste instrumentado do #695 roda com o APK de teste; este roteiro exige o
  APK de teste desinstalado.
- O app empacota o AAR (o provider o mantém `compileOnly` por contrato), com o mesmo filtro de ABI
  por instalação.
