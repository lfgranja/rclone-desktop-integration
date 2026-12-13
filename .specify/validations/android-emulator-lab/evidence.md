# Evidência — probe do emulador Android (venue R$0)

Executor: `.github/workflows/android-emulator-probe.yml` (opt-in; `reactivecircus/android-emulator-runner@v2`, API 35/google_apis/x86_64/pixel_6, runner standard gratuito em repo público). O host local tem `/dev/kvm` (666) mas disco a 97% (7,7GB livres) e `/tmp` tmpfs de 4GB — SDK+imagem locais (~3GB+) foram preteridos pela venue CI efêmera.

| Corrida | Resultado | Saída observada |
|---|---|---|
| [49120008044](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49120008044) (`5b72f59`) | **FAIL** (~11min) | Runner sem KVM: a action roda com `-accel off` e o emulador recusa — `Software CPU emulation (-accel off) is not supported. A hardware CPU accelerator is required (or set ANDROID_I_WANT_MY_TCG=yes…)`; termina em `Timeout waiting for emulator to boot.` / `adb: device 'emulator-5554' not found` |
| Fix | — | `ANDROID_I_WANT_MY_TCG=yes` no step + `emulator-boot-timeout: 1200` |
| [49121224215](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49121224215) (`e7ecabf`, 14:24:42Z→14:35:42Z) | **PASS** | `boot_completed=1`, `release=15`, `sdk=35`, `abi=x86_64`, `emulator-5554 device` — boot TCG completo em ~10min dentro do timeout |

**Leitura:** a venue Android R$0 existe e boota headless via CI gratuita, com duas ressalvas operacionais registradas: (1) **sem KVM no runner** — TCG por software (~10min de boot; rajadas de CPU dentro do job); (2) o boot completou em ~570s medidos, perto do timeout padrão da action (600s) — margem curta; o probe usa 1200s por folga. Para ciclos futuros de P4/SAF, a mesma action sustenta `adb install`/testes instrumentados; device físico e variantes OEM seguem `[NV]`.

**Resíduos `[NV]` que esta evidência NÃO cobre:** `DocumentsProvider`/SAF (código P4 inexistente — 0%), build Gradle/Kotlin, comportamento em device físico, imagens `aosp`/ATD alternativas.
