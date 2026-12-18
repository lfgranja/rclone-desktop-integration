# Evidence — ponte de bytes Go + openDocument no device (230)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `cd apps/android && JAVA_HOME=~/.local/opt/jdk21 ./gradlew :provider:testDebugUnitTest --no-daemon` | `BUILD SUCCESSFUL in 1m 13s` (inclui `openFailsClosedWhenSizeUnavailable` e fallback do `onCreate` sem lib nativa sob Robolectric) | PASS [EV] 2026-12-18 |
| S2a | `ANDROID_SERIAL=192.168.100.102:42309 ./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a --no-daemon` (1ª rodada com o teste Go novo) | `openDocumentServesBytesThroughTheGoEngine FAILED` — `IOException: read failed: EIO` no proxy-FD (size OK, read do bridge nulo/vazio naquela rodada) | FAIL [EV] 2026-12-18 |
| S2b | mesma S2a após acrescentar asserções diagnósticas list/getfile crus + size/read do bridge antes do `openDocument` | `BUILD SUCCESSFUL in 1m 44s` | PASS [EV] 2026-12-18 |
| S2c | repetição imediata da S2a | `BUILD SUCCESSFUL in 1m 37s`; XML `tests=5 failures=0`: `librcloneLoadsAndAnswersRpc`, `readsARealFileThroughTheGoEngine`, `proxyFileDescriptorServesLocalBytes`, `openWithoutSizeFailsClosed`, `openDocumentServesBytesThroughTheGoEngine` | PASS [EV] 2026-12-18 |
| S3 | host: `rclone rcd` temporário, `config/create` type=memory + `operations/copyfile` (srcFs=/ → dst bridgeprobe:bucket/bridge-probe.txt) + `operations/list`/`getfile` | list `Size: 19`; getfile offset=3 count=7 → `cmNsb25lIA==` (“rclone ”) | PASS [EV] 2026-12-18 |

## Achados que mudaram o código

- `config/create` com `parameters.root` é ignorado pelo backend `local` (root vem da fs-string; remote nomeado faz root no cwd). Provado no host: dump mostra `root`, mas `operations/list fs=bridgeprobe:` lista o cwd e `getfile` falha; `:local:<path>` funciona. → `fs()` passou a aceitar strings com `:` (inclusive `:local:/path`) nos dois bridges; teste de bridge migrado para `:local:`.
- Decisão `android-open-document-data-path` linha 68: abertura não deve exigir estado VFS. → gate `status.hasLocalBytes` removido do `openDocument`; fail-closed permanece por size/read ausentes ou directory/mode inválido.
- Provider ligado ao engine Go no `onCreate` via `GomobileStatusBridge`, com fallback `UnavailableStatusBridge` em `LinkageError` (JVM/Robolectric sem lib nativa).

## Ressalvas

- S2a falhou uma vez com EIO no proxy-FD; S2b/S2c passaram com as pré-asserções de bridge (que aquecem list/getfile no mesmo processo). Causa-raiz do flake `[INF]`: cache de Fs/memory em aquecimento entre `copyfile` e o primeiro read via proxy-FD. Não houve terceira falha; registrado para não esconder a primeira rodada.
- Status por arquivo segue deferido (gatilho C3); DocumentsUI interativa `[NV]`.
