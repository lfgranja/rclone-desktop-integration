# Evidence — ponte de bytes Go + openDocument no device (230)

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `cd apps/android && JAVA_HOME=~/.local/opt/jdk21 ./gradlew :provider:testDebugUnitTest --no-daemon` | `BUILD SUCCESSFUL in 1m 13s` (inclui `openFailsClosedWhenSizeUnavailable` e fallback do `onCreate` sem lib nativa sob Robolectric) | PASS [EV] 2026-12-18 |
| S2a | `ANDROID_SERIAL=192.168.100.102:42309 ./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a --no-daemon` (1ª rodada com o teste Go novo) | `openDocumentServesBytesThroughTheGoEngine FAILED` — `IOException: read failed: EIO` no proxy-FD (size OK, read do bridge nulo/vazio naquela rodada) | FAIL [EV] 2026-12-18 |
| S2b | mesma S2a após acrescentar asserções diagnósticas list/getfile crus + size/read do bridge antes do `openDocument` | `BUILD SUCCESSFUL in 1m 44s` | PASS [EV] 2026-12-18 |
| S2c | repetição imediata da S2a | `BUILD SUCCESSFUL in 1m 37s`; XML `tests=5 failures=0`: `librcloneLoadsAndAnswersRpc`, `readsARealFileThroughTheGoEngine`, `proxyFileDescriptorServesLocalBytes`, `openWithoutSizeFailsClosed`, `openDocumentServesBytesThroughTheGoEngine` | PASS [EV] 2026-12-18 |
| S3 | host: `rclone rcd` temporário, `config/create` type=memory + `operations/copyfile` (srcFs=/ → dst bridgeprobe:bucket/bridge-probe.txt) + `operations/list`/`getfile` | list `Size: 19`; getfile offset=3 count=7 → `cmNsb25lIA==` (“rclone ”) | PASS [EV] 2026-12-18 |
| S4 | ACR rodada 1 (revisor independente, contexto limpo) no PR #688 | `ACR VERDICT: CHANGES` — high: diretório podia ser aberto como arquivo (size ignorava IsDir/Size<0); medium: teste Go mascarava cold-open; lows de cleanup/dedup | CHANGES [EV] 2026-12-18 |
| S5 | correções ACR + unit tests (`GomobileStatusBridgeTest` novo: size rejeita dir, Size<0, sem Size, ausente, erro; isDirectory via listing) | `./gradlew :provider:testDebugUnitTest` BUILD SUCCESSFUL | PASS [EV] 2026-12-18 |
| S6 | diagnóstico temporário no device (2 fixtures: main-first vs proxy-first; outputs crus de getfile) | fixture C (main primeiro): raw 200, proxy OK; fixture D (proxy primeiro): EIO e raw seguintes `status=500 "didn't find section in config file (\"diagD\")"` — cache de config do engine não vê seção recém-criada no caminho com fs-string juntada do getfile (list funcionava via Fs em cache). Job async descartado: fonte `jobs.NewJob` roda inline sem `_async` | diagnóstico [EV] 2026-12-18 |
| S7 | fixture final: settle por polling de list (Size) + polling do próprio getfile até 200/payload (≤10s), depois openDocument via proxy-FD | 2 rodadas seguidas: `BUILD SUCCESSFUL`; XML `tests=5 failures=0` (inclui `openDocumentServesBytesThroughTheGoEngine`) | PASS [EV] 2026-12-18 |

## Achados que mudaram o código

- `config/create` com `parameters.root` é ignorado pelo backend `local` (root vem da fs-string; remote nomeado faz root no cwd). Provado no host: dump mostra `root`, mas `operations/list fs=bridgeprobe:` lista o cwd e `getfile` falha; `:local:<path>` funciona. → `fs()` passou a aceitar strings com `:` (inclusive `:local:/path`) nos dois bridges; teste de bridge migrado para `:local:`.
- Decisão `android-open-document-data-path` linha 68: abertura não deve exigir estado VFS. → gate `status.hasLocalBytes` removido do `openDocument`; fail-closed permanece por size/read ausentes ou directory/mode inválido.
- Provider ligado ao engine Go no `onCreate` via `GomobileStatusBridge`, com fallback `UnavailableStatusBridge` em `LinkageError` (JVM/Robolectric sem lib nativa).

## Ressalvas

- S2a falhou com EIO no proxy-FD. A causa-raiz foi depois isolada no diagnóstico S6 [EV]: `operations/getfile` sobre um remote nomeado criado microssegundos antes pode responder 500 `didn't find section in config file` (cache de config do engine atrás da escrita da seção), enquanto `operations/list` responde via Fs já em cache. O settle final (S7) aguarda o próprio getfile ficar legível antes de abrir — preparação de fixture declarada, não warm-up silencioso; o primeiro getfile executado pela thread do proxy-FD continua sendo o exercitado no `openDocument`. Remotes reais pré-existem no arquivo de config (carregados no initialize; cycle 228 provou `config/listremotes` 200 no device), então o artefato é do fixture que cria o remote no mesmo instante do uso.
- Rodadas S2 com `INSTALL_FAILED_USER_RESTRICTED` (confirmação de install USB no aparelho) não são falhas de teste; foram repetidas após autorização no aparelho.
- Status por arquivo segue deferido (gatilho C3); DocumentsUI interativa `[NV]`.
