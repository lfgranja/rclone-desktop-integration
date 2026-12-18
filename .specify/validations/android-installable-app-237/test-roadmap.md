# Test roadmap — app Android instalável (237)

**Escopo**: fechar o gap nomeado no ROADMAP ("app Android instalável/distribuível — só a library
`:provider` existe"): módulo `:app` (application) empacotando `:provider` + o AAR gomobile, com
atividade mínima que consulta o engine, e cobertura no CI Android.

**Pré-condições**: device 2201117TY (Android 13, arm64) via adb; JDK 21; `provider/libs/gomobile.aar`
baixado/verificado pela task existente.

**Superfícies**: APK `app-debug.apk` instalado no device; DocumentsUI registra o provider do app.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :app:assembleDebug -PtargetAbi=arm64-v8a` | BUILD SUCCESSFUL, `app-debug.apk` gerado | sim |
| S2 | `adb install -r -t app-debug.apk` (sem o APK de teste instalado) | `Success` | sim |
| S3 | `adb shell dumpsys package io.mmdv.rclone` | provider `.RcloneDocumentsProvider` registrado | sim |
| S4 | `am start -n io.mmdv.rclone/io.mmdv.rclone.app.MainActivity` + dump | atividade mostra `rclone` e a mensagem honesta do engine | sim |
| S5 | `./gradlew :provider:testDebugUnitTest :app:assembleDebug` no CI (workflow android.yml) | job verde cobrindo o novo módulo | sim |

**Rollback**: `adb uninstall io.mmdv.rclone`; nada fora do APK é alterado.

**Evidência**: `.specify/validations/android-installable-app-237/evidence.md`.
