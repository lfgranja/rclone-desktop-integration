# Evidence — build/test Android e requisitos de distribuição

- **Data**: 2026-12-23
- **Venue**: host local (Fedora 45); Android SDK em `~/Android/Sdk`; Gradle 8.9
  com **JDK 21** (toolchain do Gradle em `~/.gradle/jdks`; o JDK do sistema é
  25 e o Gradle o recusa). Nenhum device conectado.
- **Objetivo**: medir o que existe de build Android e o que faltaria para
  distribuir o app (`apps/android`).

## Comandos e resultados `[EV]`

```text
$ cd apps/android && ANDROID_HOME=$HOME/Android/Sdk ./gradlew --no-daemon :provider:testDebugUnitTest
BUILD SUCCESSFUL

# contagem lida dos JUnit XML em provider/build/test-results/:
tests=69 failures=0 errors=0 skipped=0 (11 classes)

$ ANDROID_HOME=$HOME/Android/Sdk ./gradlew --no-daemon :app:assembleDebug -PtargetAbi=x86_64
app/build/outputs/apk/debug/app-debug.apk  → 146.2 MiB (x86_64)

$ ANDROID_HOME=$HOME/Android/Sdk ./gradlew --no-daemon :app:assembleRelease
app/build/outputs/apk/release/app-release-unsigned.apk → 146.0 MiB (unsigned)
```

O tamanho vem quase todo de `lib/<abi>/libgojni.so` (engine Go in-process, não
stripada). Testes instrumentados não rodaram (sem device).

## O que falta para distribuir `[EV]` por inspeção do fonte

- **Assinatura**: não há `signingConfigs`, `buildTypes`, keystore,
  `keystore.properties`, proguard/minify em `apps/android/app/build.gradle.kts`
  nem no `provider`; só o keystore de debug assina o APK de debug. A chave de
  release é segredo do SWE (Tier 4).
- **Canal**: nenhuma decisão de distribuição (sideload / F-Droid / Play); o
  `README.md` diz que só há builds Linux publicados e a spec 007 adia `.apk`.
- **`versionCode`**: fixo em 1 e desacoplado da versão do produto
  (`v0.0.17-alpha`), sem política de bump.
- **Artefatos por ABI**: o build atual gera um APK por ABI; device real precisa
  de `arm64-v8a` (o emulator usa `x86_64`).
- **CI**: `.github/workflows/android.yml` só testa e monta debug; não há job de
  assinatura/publicação.
- Polimento restante: ícone, caminho de atualização e a UI de status por
  arquivo (deferida com gatilho).

## Conclusão

O Android está **tecnicamente verde e empacotável**; a distribuição está
bloqueada por decisões de produto (canal, `versionCode`) e pela gestão da chave
de assinatura (Tier 4), não por código pendente. Distribuir exige autorização
humana explícita.
