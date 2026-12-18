# Evidence — DocumentsUI interativa e arquivo real pelo provider (236)

Device: 2201117TY (Android 13, arm64), APK de teste `io.mmdv.rclone.test`, 2026-12-18.
Worktree `android-documentsui-236`, branch `feat/236-android-documentsui`, base `origin/dev = 8b9ccc9`.

| ID | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| V0 | Subir AVD `mdmv35` headless (job do harness) | emulador x86_64 do host crashou no boot: `Exit code: 139 (SIGSEGV)` | FAIL (venue) — emulador descartado; device físico é o venue |
| S0 | `adb install -r -t provider-debug-androidTest.apk` | `Success` (após o SWE ligar "Instalar via USB" nas opções de desenvolvedor) | PASS [EV] |
| S1 | `adb shell run-as io.mmdv.rclone.test id; pwd` | `uid=10358(u0_a358) … context=u:r:runas_app:s0`; `/data/user/0/io.mmdv.rclone.test` | PASS [EV] |
| S2 | Semear remote no engine | `$HOME`/`$XDG_CONFIG_HOME` ausentes no processo → config default não gravável sem root; semeadura feita pelo próprio teste instrumentado (`config/create`) no processo do provider | PASS [EV] (método ajustado) |
| S3+S4 | `am instrument -e class …#providerServesSeededRemoteThroughTheResolver` (root + resolver), reexecutado no código corrigido | `OK (1 test)` em 9,37s — roots contém `uiprobe`; `openInputStream` do documento devolveu os bytes exatos (`assertArrayEquals`); metadados `ui-probe.txt`/`application/octet-stream` | PASS [EV] |
| S5 | DocumentsUI: `am start -a android.intent.action.OPEN_DOCUMENT -c OPENABLE -t '*/*'` → "Mostrar raízes" → tap `uiprobe` → tap `bucket` → dumps uiautomator | drawer (após scroll) mostra `uiprobe` [176,1980][748,2022]; root aberto lista `bucket`; bucket lista `ui-probe.txt` [204,1029][360,1071] | PASS [EV] (capturas redigidas em `docs/media/android-documentsui-236/assets/`) |
| S6 | Mesma sessão S3: leitura pelo ContentResolver do provider | bytes idênticos ao payload semeado (`documentsui probe payload`) | PASS [EV] |
| S7 | Cloud file: seção `[onedrive]` extraída do config do host por pipe (valores nunca impressos), empurrada via `run-as … tee` para `files/cloud-section.ini`, teste cria o remote no engine e compara provider × `operations/getfile` | 1ª tentativa: `create failed: config failed to refresh token: failed to start auth webserver: listen tcp 127.0.0.1:53682: socket: permission denied` (fallback OAuth interativo). Com `opt.nonInteractive=true`: `OK (1 test)` em 89s — provider serviu os mesmos bytes de um arquivo real do OneDrive; seção apagada no `finally`; reexecutado no código corrigido: `OK (1 test)` em 90,2s | PASS [EV] |

## Notas

- O token de nuvem nunca apareceu em saída, log ou contexto: a seção foi movida por pipe e o teste só imprime `error`/status, nunca o `input` do RC.
- O emulador local não é venue neste host (`[EV]` SIGSEGV); a DocumentsUI foi exercitada no device físico.
- Status por arquivo segue **deferido** (decisão C3, gatilho não atingido no fork); a UI mostra `Unmanaged` honestamente.
- Caminho de escrita não é escopo (provider read-only por contrato).

## Correção pós-ACR r1 (2026-12-18)

- O revisor apontou que a troca de autoridade do helper também atingiu o teste de resolver (que consultava `io.mmdv.rclone.cloudtest`, não registrada) e que o avatar não estava coberto pela redação. Corrigido: autoridade do resolver restaurada para `io.mmdv.rclone.documents`; redação do avatar refeita e re-renderizada; `config/create` dentro de `try/finally`; comparação byte-a-byte (`assertArrayEquals`); mensagens de falha sem listagem crua nem output completo do RC.
- S3+S4 e S7 foram reexecutados após a correção, no APK reconstruído: `OK (1 test)` (9,37s) e `OK (1 test)` (90,2s). É esta reexecução que sustenta as linhas acima; a rodada anterior partiu de um build com a autoridade correta, mas não era reproduzível pelo código commitado.
