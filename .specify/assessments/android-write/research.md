# Idea Research: Android write path no provider SAF

- **Slug**: android-write
- **Created**: 2026-12-19
- **Eixo**: 1 (contrato SAF de escrita × superfície de escrita do engine)
- **Evidence confidence (overall)**: medium
- **Pergunta decisória**: que evidência separa `go` de `kill/defer` para uma escrita SAF sobre o engine Go in-process?

## Users & Demand

- Consumidor nomeado: usuário Android com remotes rclone, via DocumentsUI ou apps que usam SAF (`ACTION_CREATE_DOCUMENT`, `ACTION_OPEN_DOCUMENT`, `ACTION_EDIT`).
- Demanda ancorada em `OBJETIVO.md` §3 P4 ("arquivos via `DocumentsProvider` (SAF), cache abrível, **estado de upload**") e no `README.md` ("Linux only, for now. macOS, Windows, and Android support are goals in the project specs but are not shipped builds"). Nenhuma métrica de uso real de usuários Android existe `[NV]`.

## Prior Art

- Desktop (este repo): CRUD de remotes pela GUI e ações de cópia/refresh pelo broker via RC autenticado (`[EV]`, código em `libs/infra/src/rc/`).
- Providers SAF de terceiros (Nextcloud, Seafile) implementam escrita SAF; não verificado neste host `[NV]` (referência de mercado, sem número citado).
- Superfície do engine: o provider conversa por `GomobileRpc.call(method, params)` genérico (`apps/android/provider/src/main/kotlin/io/mmdv/rclone/GomobileRpc.kt` `[EV]`), e a leitura usa `operations/getfile` (`RcloneStatusBridge.kt:79`; `GomobileStatusBridge.kt:43` usa `operations/list`) `[EV]`. Quais métodos de escrita o AAR pinado registra é `[NV]` (o AAR é baixado no build; não inspecionado nesta sessão).

## Market & Context

- Produto interno/satélite: sem mercado externo. Comparável de UX: gerenciadores de arquivos Android que tratam remotes de nuvem como documentos graváveis.

## Data & Constraints

- Document ids já endurecidos: confinamento à raiz, rejeição de alias/UTF-8 inválido (`DocumentIds.kt`, contrato em `libs/domain/src/android.rs`). Toda escrita deve reusar a mesma validação `[EV]`.
- Fail-closed é regra da casa: `openDocument` já falha fechado por modo, diretório, size ausente/negativo e leitura nula/vazia (`[EV]`, README/AGENTS).
- Sem credencial no provider: o engine Go em processo guarda a auth (`[EV]`).
- O AAR é pinado por SHA-256 (`062f981a…`, `provider/build.gradle.kts`): a superfície de escrita é fixa até novo release do fork.
- Venue de teste: JVM/Robolectric no CI `[EV]`; device 2201117TY: `adb devices` não lista device na leitura de 2026-12-19 `[NV]`, e esteve conectado e foi usado em 2026-12-18 `[EV]`.

## Evidence Against the Idea

- Se o AAR pinado não registrar operações de escrita, o escopo vira "novo pin do fork" (maior, externo) `[NV]`.
- Escrita SAF tem semântica difícil (atomicidade, escrita parcial, rename, overwrite) e risco de perda de dados.
- O provider é read-only por desenho em documentação e testes: a mudança toca o design declarado (MANAGE_DOCUMENTS, read-only SAF).

## Gaps & Open Questions

- Superfície real de escrita do AAR pinado `[NV]`.
- Estratégia de conteúdo (staging × streaming) e semântica de falha.
- Política de overwrite/rename/delete.
- O que as colunas de status mostram durante o upload.

## Sources

- Repo: `apps/android/provider/src/main/kotlin/io/mmdv/rclone/{RcloneDocumentsProvider,StatusBridge,GomobileStatusBridge,DocumentIds}.kt`; `apps/android/app/build.gradle.kts`; `OBJETIVO.md` §3; `README.md`.
- Android SAF DocumentsProvider (autoridade externa): https://developer.android.com/guide/topics/providers/document-provider
- rclone RC methods (autoridade externa): https://rclone.org/rc/
- Decisão C3 do engine: `.specify/assessments/android-open-document-data-path/decision.md`
