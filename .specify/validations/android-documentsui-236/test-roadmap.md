# Test roadmap — DocumentsUI interativa e arquivo real pelo provider (236)

**Escopo**: fechar `[NV]` do AGENTS.md para o provider SAF Android: (1) DocumentsUI interativa;
(3) arquivo de nuvem real servido pelo provider. **Fora de escopo**: status por arquivo (deferido
pela decisão C3 enquanto o gatilho não existir; o gatilho foi revalidado em 2026-12-18 e não
existe no fork `fix/vfs-file-status-required`).

**Pré-condições**: APK de teste `provider-debug-androidTest.apk` (arm64-v8a) instalado no device
2201117TY; confirmação de install USB permitida pelo operador; engine com ao menos um remote
para a DocumentsUI listar roots.

**Superfícies**: device físico (arm64). Emulador local descartado em 2026-12-18 (`[EV]` SIGSEGV do
`mdmv35` no boot neste host). Venue de UI: device físico do operador, sem roubar foco no host.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S0 | `adb install -r -t provider-debug-androidTest.apk` | `Success` | sim (com tap do operador se MIUI pedir) |
| S1 | `adb shell run-as io.mmdv.rclone.test sh -c 'echo HOME=$HOME'` | HOME do processo do provider identificado | sim |
| S2 | Semear `[probe] type=local root=<cacheDir>/saf` no config do engine e um arquivo conhecido | `config/listremotes` do provider enxerga `probe` | sim |
| S3 | `adb shell content query --uri content://io.mmdv.rclone.documents/root --projection root_id:title` | 1 linha com `root_id=probe` | sim |
| S4 | `adb shell content query --uri content://io.mmdv.rclone.documents/document/<id do dir>/child` | arquivo conhecido listado com `mdmv_state` | sim |
| S5 | `adb shell am start -a android.intent.action.OPEN_DOCUMENT -c android.intent.category.OPENABLE -t '*/*'` + `uiautomator dump` + navegar por texto | drawer mostra o provider e o root `probe`; arquivo visível | semi (UI real, taps determinísticos por texto) |
| S6 | Abrir o arquivo pela UI e ler via `content read --uri content://io.mmdv.rclone.documents/document/<id>` | bytes idênticos ao arquivo semeado (proxy FD real) | sim |
| S7 | (nuvem) semear remote de nuvem existente no host sem imprimir segredo e repetir S3–S6 num arquivo pequeno | bytes reais do remote servidos pelo provider | sim (token movido por pipe, nunca exibido) |

**Rollback**: `adb uninstall io.mmdv.rclone.test`; nenhum arquivo do operador é alterado fora do
cache do app de teste.

**Evidência**: `.specify/validations/android-documentsui-236/evidence.md`.

## Execução (2026-12-18) — detalhes em `evidence.md`

- S0: PASS (instalado após o SWE ligar "Instalar via USB").
- S1: PASS (`run-as` uid do app; `$HOME`/`$XDG_CONFIG_HOME` ausentes).
- S2: método ajustado — config do engine é em memória (sem path gravável sem root); a semeadura é feita pelo teste instrumentado no processo do provider.
- S3–S6: PASS (`OK (1 test)`; DocumentsUI navegou `uiprobe → bucket → ui-probe.txt`; ContentResolver leu os bytes exatos).
- S7: PASS (`OK (1 test)`, 89 s) com `opt.nonInteractive=true`; a 1ª tentativa falhou no fallback OAuth interativo (webserver 53682), não no token (token válido provado no host, 143 entradas).
- V0: emulador local `mdmv35` crashou (SIGSEGV) neste host → venue device físico.

## Contrato do driver (para reproduzir)

- O teste de resolver aguarda por até 180s o marcador `ui-wait-done` em `files/` do app (criado por quem dirige a DocumentsUI: `adb shell touch /sdcard/Android/data/io.mmdv.rclone.test/files/ui-wait-done`); após o prazo ele prossegue mesmo sem o marcador.
- O teste de nuvem só executa quando `files/cloud-section.ini` existe (seção INI de um remote; empurrada por `adb shell run-as io.mmdv.rclone.test tee files/cloud-section.ini < seção`), usa `opt.nonInteractive=true` (o fallback OAuth interativo falha no device: webserver em 127.0.0.1:53682 sem permissão) e apaga a seção no `finally`.
- Os testes são puláveis por `Assume` (sem seção de nuvem; sem arquivo pequeno na raiz); `OK (1 test)` pode mascarar um skip intencional.
