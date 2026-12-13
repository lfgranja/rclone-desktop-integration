# Roteiro — probe do emulador Android (venue R$0)

**Escopo:** decisão da entrevista SWE de 2026-12-13, Item 3 — venue R$0 já, última perna (Android). O host local não comporta o SDK (disco 97% cheio, 7,7GB livres; `/tmp` tmpfs de 4GB), então a venue é o runner standard gratuito do GitHub Actions (repo público): SDK+emulador efêmeros na CI, custo R$0. Este probe prova **que a venue boota e responde via adb** — nenhum código Android/SAF é entregue (P4 segue 0%, com ciclo próprio futuro).
**Executor:** `.github/workflows/android-emulator-probe.yml` (gatilhos: push na branch do probe + `workflow_dispatch`), via `reactivecircus/android-emulator-runner@v2`, API 35 / google_apis / x86_64 / pixel_6.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Disparar o workflow (push da branch `feature/151-android-probe`) | Job agendado no `ubuntu-latest` | Sim |
| 2 | Action instala SDK+imagem, cria AVD, boota headless e aguarda o device | Emulador respondendo a `adb` | Sim |
| 3 | Script no device: `getprop sys.boot_completed`, `ro.build.version.release/sdk`, `ro.product.cpu.abi`, `adb devices` | Valores impressos no log | Sim |
| 4 | Registrar no evidence com run id e SHAs | Veredito da venue (boota/não boota + causa) | Sim |

**Fora de escopo:** `DocumentsProvider`/SAF, build Gradle/Kotlin, testes instrumentados, device físico (resíduo `[NV]` de OEM mesmo com emulador verde).

**Rollback:** remover o workflow; nada fica instalado em lugar algum (runner efêmero).
