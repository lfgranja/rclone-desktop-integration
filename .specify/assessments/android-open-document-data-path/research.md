# Research — data path e ponte de status no Android

**Evidence confidence (overall): medium.** Fatos locais são `[EV]`; o comportamento de runtime
Android e o custo do AAR são `[NV]` (fontes oficiais lidas, não exercitadas neste host).

## Camada por eixo

| Eixo | Pergunta decisória | Responsável | Selos | NCs |
|---|---|---|---|---|
| `byte-path` | que mecanismo entrega bytes ao `openDocument`? | subagente `ses_d7abc051effeDs40z6dHMvEYAP` | `[EV]` local + `[NV · doc]` | NC-1 → respondida: librclone + proxy FD |
| `bridge-lifecycle` | como inicializar sem Activity? | subagente `ses_d7abc051bffe8LEsC0QwlPwcpJ` | `[EV]` local + `[NV · doc]` | NC-2 → respondida: JNI lazy in-process |
| `engine-ownership` | quem roda o rclone no Android quando o app está fechado? | síntese minha | `[NV]` nomeado | NC-3 → segue `[NV]` com gatilho |
| `fit-local-restricoes` | cabe no provider/gates sem mount/root? | eu | `[EV]` | NC-3 parcial |

## Users & Demand

`[EV]` FR-020 exige navegar, abrir arquivos em cache e consultar estado no Android; US4 cenário 2
exige coerência com o painel em ≤5 s. A demanda é a abertura real de arquivo pelo seletor, não um
desejo declarado.

## Prior Art

`[EV]` O próprio fork traz `librclone/gomobile` (binding in-process para Android). `[EV]` O
namespace RC do fork não tem leitura de bytes: 8 métodos VFS (refresh, forget, poll-interval,
list, stats, queue, queue-set-expiry, file-status) e `operations/getfile` (2 MiB por chamada,
com offset/count), sem `operations/cat`. `[NV · doc]` O Android permite `openDocument` retornar
pipe/socket pair e `StorageManager.openProxyFileDescriptor` (API 26) para leitura seekable.

## Market & Context

`[NV · doc]` SAF é o mecanismo padrão de documentos no Android; não há mount nativo para apps
comuns. `[NV · doc]` No Android 10+ o app não pode executar (`execve`) um binário embutido de
forma trivial (W^X) — empurra para biblioteca in-process (`librclone`) ou daemon externo.
`[NV · doc]` Loopback no Android é compartilhado entre apps, diferente do desktop single-user;
um RC local sem autenticação não é privado.

## Data & Constraints

`[EV]` `minSdk 26` casa com a API do proxy FD. `[EV]` O provider é read-only e protegido por
`MANAGE_DOCUMENTS`. `[NV]` Tamanho/RAM do AAR, suporte de Range por backend, timeouts do
DocumentsUI, empacotamento do `.so` Rust no APK do provider.

## Evidence Against the Idea

- `[NV]` O AAR do gomobile pode ser grande e o Go runtime pesa no APK/RAM; o número não foi medido.
- `[NV]` `librclone.Initialize` não inicia servidor RC (o brief 2 confirmou): se o Rust bridge
  precisa de RC, o engine Go não o oferece hoje.
- `[NV]` Sem instância VFS in-process, `getfile` abre o objeto direto e não exercita o cache do
  VFS; o comportamento de arquivo parcial/remoto difere do daemon.
- `[NV]` JNI exige `.so` no APK do provider e inicialização headless; se o provider e a Activity
  ficarem em processos distintos, há dois núcleos.
- `[INF]` Se o engine for Go, manter a ponte Rust pode duplicar o mapeamento canônico que já
  espelhamos em Kotlin.

## Gaps & Open Questions

1. Medir o AAR/APK e o startup no emulador x86_64.
2. Provar `openProxyFileDescriptor` servindo um arquivo via `librclone` sem listener.
3. Provar a inicialização idempotente do core no processo do provider sem Activity.
4. Decidir a posse do engine: librclone in-process, daemon externo, ou transporte Go↔Rust.
5. Confirmar Range por backend e o comportamento de clientes de mídia.
6. Licença do Go runtime/AAR e superfície de credencial no processo do provider (não analisadas).

## Sources

- rclone RC docs — https://rclone.org/rc/ (acesso 2026-12-17)
- rclone serve http — https://rclone.org/commands/rclone_serve_http/ (acesso 2026-12-17)
- librclone README local — `/home/luis/development/rclone/librclone/README.md` (v1.76.0)
- gomobile — https://pkg.go.dev/golang.org/x/mobile/cmd/gomobile (2026-12-10)
- DocumentsProvider — https://developer.android.com/reference/android/provider/DocumentsProvider (2026-12-04)
- StorageManager (proxy FD) — https://developer.android.com/reference/android/os/storage/StorageManager (acesso 2026-12-17)
- ContentProvider lifecycle — https://developer.android.com/reference/android/content/ContentProvider (2026-12-04)
- Foreground service restrictions/timeouts — https://developer.android.com/develop/background-work/services/fgs/restrictions-bg-start · https://developer.android.com/develop/background-work/services/fgs/timeout (2026-12-16)
- JNI tips (NDK) — https://developer.android.com/ndk/guides/jni-tips (2026-12-17)
- Tauri mobile development/plugins — https://v2.tauri.app/develop/ · https://v2.tauri.app/develop/plugins/develop-mobile/ (acesso 2026-12-17)
- Android 10 W^X behavior — https://developer.android.com/about/versions/10/behavior-changes-10 (acesso 2026-12-17)
- Local: `libs/domain/src/android.rs`, `apps/android/provider/**`, `apps/desktop/src-tauri/src/state.rs` (HEAD `32e8be5`)
