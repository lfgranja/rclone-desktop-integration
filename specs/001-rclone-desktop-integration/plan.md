# Implementation Plan: Integração desktop multiplataforma para rclone com overlays e painel de status

**Branch**: `001-rclone-desktop-integration` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: `specs/001-rclone-desktop-integration/spec.md`, `clarify.md`, `checklists/requirements.md`, assessments `decision.md`/`concept.md`, ADRs `docs/adr/0001..0003`, `.specify/memory/constitution.md` e `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md`.

**Status do artefato**: plano escrito nesta wave; nenhum gate, build, lint, teste, formatação, git add/commit/push ou publicação externa foi executado. Todos os resultados abaixo são **planejados**, não observados.

## Summary

Entregar uma experiência "OneDrive/Google Drive" para rclone em Linux, macOS, Windows e Android sem duplicar o estado operacional do rclone e sem acoplar a apresentação ao contrato ainda pendente do mantenedor (`[NV]` issue #8779). A arquitetura é Aroeira adaptada: domínio Rust puro em `libs/domain/` com cinco portas (`StatusSource`, `OverlayAdapter`, `RcClient`, `StateStore`, `AuthProvider`), adaptadores concretos em `libs/infra/`, GUI principal Tauri v2 + Svelte 5 Runes em `apps/desktop/`, painel de diagnóstico eframe/egui confinado em `apps/status-bar/` (ADR 0003) e provedor de documentos SAF em `apps/android/provider/`. O estado canônico é convertido na camada de acesso a partir de dois formatos de contrato selecionáveis por configuração; painel, overlays, regras de negócio e provedor Android consomem exclusivamente a porta `StatusSource` (FR-001, FR-008, FR-009). A execução detalhada está em `tasks.md` (T001–T039), com TDD red/green por história.

**ADAPT — contrato de status não congelado**: o formato do fork (`paths`/`statuses`, `local`, `upload`, `bytes`) é tratado como **um dos dois adaptadores**, nunca como contrato final. A resposta do mantenedor em https://github.com/rclone/rclone/issues/8779 segue pendente (`[NV]`/risco carregado); a proposta upstream (`status`, `percentage`, `vfs/dir-status`) é o segundo adaptador, selecionável por configuração externa à apresentação. Qualquer desfecho é absorvido na camada de acesso sem alterar domínio, painel, overlays ou SAF. Nenhuma apresentação depende da forma `paths→statuses` como se fosse estável.

## Technical Context

**Language/Version**: Rust (edition 2021, versão fixada em `rust-toolchain.toml`) no domínio, nos adaptadores, nos commands Tauri e no painel egui; TypeScript + Svelte 5 Runes (`$state`, `$derived`, `$effect`, `$props`; nunca `export let` ou stores legados) no front-end; Kotlin apenas onde a API Android `DocumentsProvider` o exige. Python/GTK do legado não entra no produto (ADR 0001).

**Primary Dependencies**: Tauri v2 (desktop e mobile), Svelte 5 + Tailwind CSS v4 + shadcn-svelte + `lucide-svelte`, eframe/egui (somente `apps/status-bar/`), `serde`/`serde_json`, `thiserror` (libs) e `anyhow` (apps), `tokio`, cliente HTTP embutido no adaptador `RcClient`, `tracing`, `subtle`, `proptest`, `tempfile`, Vitest e Playwright. `unsafe_code = "forbid"`, `.unwrap()`/`.expect()` proibidos em produção, `Result<T, E>` + `?`.

**Storage**: nenhum banco local. Remotes, cache VFS e uploads permanecem no rclone (configuração + API RC) como única fonte da verdade operacional (ADR 0002). `StateStore` persiste somente preferências da GUI e a configuração de conexão em arquivo local com escrita atômica e permissão `0o600`, via `SecureFileCreator`; credenciais em `.tokens/` com `0o600`. Postgres com `sqlx` e sem ORM é canônico apenas em eventual componente servidor, fora deste cliente; SQLite e Zitadel não são introduzidos.

**Testing**: `cargo nextest run` + `cargo test`, `proptest` para invariantes, `tempfile` para I/O em testes, suíte de conformidade de 20 casos nos dois formatos de status (ADAPT, nenhum congelado), contratos de overlay por gerenciador, testes de segurança separados (path traversal, symlink, permissões, bind/autenticação RC, varredura de segredos), Vitest para componentes Svelte, Playwright para E2E desktop e instrumentação Android/SAF. Testes são **obrigatórios**: a linha 12 de `.specify/templates/tasks-template.md` que os declara opcionais está revogada aqui pelo princípio II da constituição e pela stack §10 (TDD obrigatório). Cada user story possui tarefas `T###` próprias de teste, com proptest, `tempfile` e casos de symlink/path traversal conforme aplicável; `tasks.md` explicita a cobertura FR/SC por ID. `./verify.sh` é o gate agregado autoritativo, executado pelo orquestrador na fase de implementação.

**Target Platform**: Linux (Nemo, Nautilus, Dolphin), macOS (Finder Sync), Windows (shell overlay/icon handlers), Android (SAF `DocumentsProvider`, sem mount nativo, sem root).

**Project Type**: workspace multiplataforma Aroeira — bibliotecas de domínio/adaptadores, aplicações desktop/mobile e extensões de gerenciador de arquivos; sem backend nesta feature.

**Performance Goals**: p95 ≤ 5 s entre mudança no VFS e visualização no painel e no overlay (SC-001/SC-003); p95 ≤ 5 s em diretório com 10.000 entradas e 200 visíveis com no máximo quatro consultas agrupadas por ciclo (SC-007); no máximo uma consulta por 50 entradas visíveis e nenhuma varredura por arquivo acima de 1.000 entradas (FR-006/FR-022); UI responsiva durante qualquer consulta (FR-004).

**Constraints**: RC restrito a loopback com autenticação; recusa de bind não loopback sem autenticação; nenhum segredo em log, erro, relatório ou arquivo legível por terceiros; `PathValidator`/`SecureFileCreator` antes de I/O; `.unwrap()`/`.expect()` vetados em produção; `cargo fmt` (`max_width 100`), `cargo clippy -D warnings` com pedantic, `./verify.sh` e checagem de supply-chain antes de concluir; egui nunca substitui a GUI principal nem recebe configuração de remotes.

**Scale/Scope**: 4 plataformas, 5 superfícies de overlay, 5 entidades canônicas, 5 portas, 2 formatos de contrato de status (ADAPT), 22 FRs, 8 SCs e 39 tarefas (T001–T039). Nenhuma tarefa nesta wave altera gates, CI, ADRs, issues ou repositório externo.

## Constitution Check / ADR Alignment

| Âncora | Verificação planejada | Resultado |
|---|---|---|
| Constituição I (determinístico primeiro) | Contratos, fixtures e DAG de tarefas definidos antes de código; gate `check_work_order_dag.py` lê `Bloqueado por:` das tarefas | PASS planejado |
| Constituição II (PBT) | Invariantes de `PathStatus`, classificação de path, simetria de contrato e agrupamento em lote cobertos por `proptest` | PASS planejado |
| Constituição III (lint estrito) | `clippy::pedantic = "deny"`, `-D warnings`, `fmt max_width 100`, lint antes de teste em `verify.sh` | PASS planejado |
| Constituição IV/V (roteamento e portarias) | Roteamento de modelo fora do código; ordem SDD respeitada; R6 tratado abaixo, sem issue criada nesta wave | PASS planejado |
| Constituição VI (adaptadores) | Domínio não importa rclone, RC, SO, persistência, log ou auth; cinco portas com adaptadores em `libs/infra/` | PASS planejado |
| R1 / R3 | `decision.md` com `Veredito: go`; três clarificações resolvidas, zero perguntas abertas | PASS |
| ADR 0001 | Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI, governança Rust obrigatória | PASS planejado |
| ADR 0002 | Estado operacional no rclone; `StateStore` só preferências `0o600`; RC loopback/autenticado; sem Postgres/SQLite/IdP no cliente | PASS planejado |
| ADR 0003 | eframe/egui apenas como painel de diagnóstico separado, atrás das mesmas portas; não é GUI principal | PASS planejado |
| Stack §§3, 8, 10 | Aroeira (`apps/`, `libs/`, `tests/`, `e2e/`), Vitest/Playwright, TDD + `nextest` + `verify.sh` | PASS planejado |

Revisão pós-design: nenhuma violação nova de princípio MUST ou ADR. Nenhum gate é relaxado para obter verde.

## Project Structure

### Documentation (this feature)

```text
specs/001-rclone-desktop-integration/
├── spec.md                 # 22 FRs, 8 SCs, 4 stories, edge cases
├── clarify.md              # CL001 contrato, CL002 persistência, CL003 Android
├── plan.md                 # este arquivo
├── tasks.md                # T001–T039, gerado depois deste plano
└── checklists/requirements.md
.specify/assessments/rclone-desktop-integration/
├── intake.md / research.md / problem.md / concept.md / decision.md
.specify/validations/rclone-desktop-integration/
└── evidence.md             # evidência de gates na implementação (não criada aqui)
docs/adr/
├── 0001-stack-tecnologica.md
├── 0002-persistencia-e-identidade.md
└── 0003-status-bar-egui.md
```

### Source Code (repository root — Aroeira adaptada)

```text
Cargo.toml                         # workspace; members libs/* e apps/*-bar
rust-toolchain.toml                # versão fixada
rustfmt.toml                       # max_width = 100
clippy.toml                        # pedantic = deny no workspace
verify.sh                          # fmt → clippy → nextest → Vitest → Playwright → varredura de segredos
scripts/ci/
├── check_secrets.sh               # varredura determinística de segredos
├── clean_install_benchmark.sh     # SC-005: tempo até primeiro estado real
└── regression_runs.sh             # SC-008: três execuções consecutivas
libs/domain/                       # Rust puro, sem IO, sem framework, sem segredo
├── Cargo.toml
├── tests/
│   ├── path_status_proptest.rs
│   ├── status_source_contract.rs
│   └── batch_coalescer_proptest.rs
└── src/
    ├── lib.rs
    ├── error.rs
    ├── model/{mod.rs,path_status.rs,remote_config.rs,overlay_decision.rs,preference.rs,auth_session.rs}
    ├── ports/{mod.rs,status_source.rs,overlay_adapter.rs,rc_client.rs,state_store.rs,auth_provider.rs}
    └── service/{mod.rs,status_service.rs,path_classifier.rs,batch_coalescer.rs,
                 degradation.rs,remote_service.rs,overlay_decision.rs}
libs/infra/                        # adaptadores concretos; depende de libs/domain
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── error.rs
    ├── rc/{mod.rs,client.rs,auth.rs,config.rs,
    │        contract/{mod.rs,fork.rs,upstream.rs}}
    ├── storage/{mod.rs,path_validator.rs,secure_file.rs,file_state_store.rs}
    ├── overlays/{mod.rs,capability.rs,windows_shell.rs,macos_finder.rs,
    │             linux/{mod.rs,nemo.rs,nautilus.rs,dolphin.rs}}
    ├── logging/redaction.rs
    └── android/status_bridge.rs
apps/desktop/                      # GUI principal: Tauri v2 + Svelte 5 Runes
├── package.json
├── vite.config.ts
├── svelte.config.js
├── tsconfig.json
├── vitest.config.ts
├── playwright.config.ts
├── src/
│   ├── App.svelte
│   ├── app.css
│   ├── lib/api/tauri.ts
│   ├── lib/stores/{status.svelte.ts,remotes.svelte.ts}
│   ├── lib/components/{StatusBar.svelte,StatusTile.svelte,RemoteManager.svelte,OverlayNotice.svelte}
│   └── lib/components/tests/{status_panel.spec.ts,remote_manager.spec.ts}
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/{main.rs,commands/{mod.rs,status.rs,remotes.rs},android/status_bridge.rs}
└── tests/e2e/{status_panel.spec.ts,overlay_unavailable.spec.ts,remote_lifecycle.spec.ts}
apps/status-bar/                   # exceção ADR 0003: diagnóstico, não GUI principal
├── Cargo.toml
└── src/{main.rs,ui.rs}
apps/android/provider/             # Android SAF, sem mount nativo/root
├── src/main/AndroidManifest.xml
├── src/main/res/xml/document_provider.xml
├── src/main/res/values/strings.xml
├── src/main/kotlin/io/mmdv/rclone/{RcloneDocumentsProvider.kt,StatusBridge.kt,ProviderAvailability.kt}
├── src/test/kotlin/io/mmdv/rclone/{RcloneDocumentsProviderTest.kt,NoProviderFallbackTest.kt}
└── src/androidTest/kotlin/io/mmdv/rclone/NoProviderFallbackInstrumentedTest.kt
tests/                             # suítes transversais
├── contract/{status_fork.json,status_upstream.json,cases.json,run_conformance.rs,
│             overlay_windows_explorer.rs,overlay_finder.rs,overlay_nemo.rs,
│             overlay_nautilus.rs,overlay_dolphin.rs,android_documents_provider.json}
├── integration/{status_panel_flow.rs,degradation_flow.rs,remote_management_flow.rs,
│                reconnect_flow.rs,regression_suite.rs}
├── security/{path_validator_proptest.rs,secure_file_permissions.rs,secret_redaction.rs,
│             rc_bind_auth_matrix.rs}
└── performance/{latency_p95.rs,batch_10k_proptest.rs,retry_backoff.rs}
```

**Structure Decision**: adotar Aroeira com `libs/domain/` (lógica pura), `libs/infra/` (adaptadores) e múltiplas `apps/` em vez de `crates/` — o workspace não é Rust-only (Tauri/Svelte/Kotlin coexistem). `tests/` mantém contrato, integração, segurança e desempenho; `e2e/` da GUI vive em `apps/desktop/tests/e2e/`. Não há `backend/`, `api/`, tabelas, migrações ou serviço nesta feature, em coerência com a ADR 0002.

## Components (por user story)

| Story | Componentes | Responsabilidade | FR / SC |
|---|---|---|---|
| US1 (P1) — estado por arquivo no painel | `StatusSource` + `StatusService` + `PathClassifier` + `BatchCoalescer` (`libs/domain`), adaptador RC (`libs/infra`), commands `status.rs`, `StatusBar.svelte`/`StatusTile.svelte`/`status.svelte.ts`, `apps/status-bar/` (egui) | Consultar status por lote, classificar paths gerenciados, converter falhas em estados canônicos, atualizar painel/egui em ≤ 5 s sem bloquear a UI; degradar mount ausente, reset de cache, desconexão e erro | FR-001..004, FR-006, FR-014..019, FR-022 / SC-001, SC-007 |
| US2 (P2) — overlays no gerenciador | `OverlayDecision` service + `OverlayAdapter` + adaptadores Windows shell, Finder Sync, Nemo/Nautilus/Dolphin + `capability.rs` + `OverlayNotice.svelte` | Derivar emblema somente de `PathStatus`, atualizar só entradas mudadas, limitar consultas, detectar ausência de mecanismo e avisar o usuário | FR-001, FR-005..007, FR-014, FR-015 / SC-002, SC-003 |
| US3 (P3) — gestão de remotes | `RemoteService`, `RcClient`, `AuthProvider`, commands `remotes.rs`, `RemoteManager.svelte`, `remotes.svelte.ts` | Listar/adicionar/editar/remover/conectar/desconectar remotes via portas, sem segredos em claro e refletindo o resultado no painel em ≤ 5 s | FR-010..012, FR-018 / SC-005, SC-006 |
| US4 (P4) — Android | `RcloneDocumentsProvider.kt`, `StatusBridge.kt`, `apps/desktop/src-tauri/src/android/status_bridge.rs`, `ProviderAvailability.kt` | Navegar e abrir arquivos em cache via SAF, mostrar estado/percentual do mesmo modelo canônico e degradar explicitamente sem provedor compatível, sem mount nativo/root | FR-001, FR-020, FR-021 / SC-002 |

Componente transversal: `libs/infra/src/logging/redaction.rs` e `scripts/ci/check_secrets.sh` aplicam FR-012/SC-006 a todas as stories. Nenhuma apresentação acessa RC, arquivo de configuração do rclone ou arquivo de preferências diretamente.

## Data Model

As cinco entidades abaixo são **planejadas**; seus arquivos e testes surgem em T006/T007, não nesta wave.

### `PathStatus` (`libs/domain/src/model/path_status.rs`)

- Campos: `path: ManagedPath`, `mount_id: MountId`, `state: CanonicalState`, `percentage: Option<u8>`, `observed_at: Timestamp`, `stale: bool`, `generation: u64`.
- `CanonicalState`: `LocalAvailable`, `RemoteOnly`, `Partial`, `PendingUpload`, `Uploading`, `Error`, `Unavailable`, `Disconnected`, `CacheRestarting`, `Unmanaged` (FR-002).
- Invariantes: `percentage` presente somente quando o estado admite progresso e sempre em `0..=100`; `stale = true` bounca `observed_at` antigo sem nunca apresentá-lo como atual; `Unmanaged` não gera consulta nem overlay (FR-014); transições de `CacheRestarting`/`Disconnected` invalidation geram nova `generation`.
- Propriedades (`proptest`): totalidade do enum, faixa do percentual, monotonicidade de `generation`, estabilidade de `Unmanaged` sob qualquer path fora de mount.

### `RemoteConfig` (`libs/domain/src/model/remote_config.rs`)

- Campos: `id: RemoteId`, `name`, `remote_type`, `non_secret_params: BTreeMap<String, String>`, `mount_path: Option<PathBuf>`, `connection: Connected | Disconnected | Invalid`.
- A configuração e o estado operacional pertencem ao rclone; a entidade é uma projeção via `RcClient`, nunca uma cópia persistida pelo `StateStore` (ADR 0002). Nenhum campo aceita valor secreto em claro.

### `OverlayDecision` (`libs/domain/src/model/overlay_decision.rs`)

- Campos: `path`, `mount_id`, `badge: BadgeKind`, `percentage_label: Option<String>`, `source_generation: u64`, `decided_at: Timestamp`.
- Derivada 1:1 de `PathStatus` pelo serviço `overlay_decision`; nunca de consulta independente. `Unmanaged` ⇒ nenhuma decisão de overlay. Igualdade de `source_generation` significa "sem mudança" e não produz atualização no gerenciador (FR-005/FR-006).

### `Preference` (`libs/domain/src/model/preference.rs`)

- Campos: `key`, `value: PreferenceValue`, `updated_at`. Escopo: tema, caminho da config do rclone, preferências de exibição de overlay, último remote selecionado, seleção `RcContractConfig`, referência opaca para `AuthSession`.
- Exclui explicitamente remotes, cache, uploads e segredos em claro (FR-013). Persistência atômica `0o600` via `StateStore`.

### `AuthSession` (`libs/domain/src/model/auth_session.rs`)

- Campos: `endpoint: LoopbackAddr`, `user`, `credential_ref: CredentialRef` (caminho em `.tokens/` com `0o600` ou referência a htpasswd), `established_at`, `expires_at: Option<Timestamp>`, `bind: BindMode`.
- Nunca implementa `Debug`/`Display` com o segredo; comparação via `subtle::ConstantTimeEq`; sessão encerrada em "acesso não autorizado" sem repetição em loop (FR-011/FR-012).

**Relações**: `RemoteConfig` 1—N `PathStatus` (por mount); `PathStatus` 1—1 `OverlayDecision`; `Preference` referencia `RemoteConfig::id` e uma `AuthSession`; `AuthSession` escopa o `RcClient`. Nenhuma relação cruza para banco de dados.

## Contracts (portas e adaptadores)

| Porta (`libs/domain/src/ports/`) | Assinatura/responsabilidade | Adaptador(es) (`libs/infra/src/`) | Regra de isolamento |
|---|---|---|---|
| `StatusSource` | `async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError>`; lote, nunca por arquivo | `rc/contract/fork.rs` (`paths`/`statuses`, `local`, `upload`, `bytes`) e `rc/contract/upstream.rs` (`status`, `percentage`, `vfs/dir-status`), escolhidos por `rc/config.rs` | Única entrada de estado para painel, overlays, egui e Android (FR-001/FR-008/FR-009) |
| `OverlayAdapter` | `fn capabilities(&self) -> OverlayCapabilities`; `async fn apply(&self, decisions: &[OverlayDecision]) -> Result<(), OverlayError>` | `overlays/windows_shell.rs`, `macos_finder.rs`, `linux/{nemo,nautilus,dolphin}.rs` | Incremento por `generation`; sem nova consulta de estado; ausência de capacidade vira aviso, não erro fatal (FR-005..007) |
| `RcClient` | listar/adicionar/editar/remover/conectar/desconectar remotes; consultar status; configurar bind/auth | `rc/client.rs` (`HttpRcClient`), `rc/auth.rs`, `rc/config.rs` | Loopback obrigatório; bind não loopback sem autenticação recusado; nenhum segredo em erro (FR-010..012) |
| `StateStore` | `load_preferences() -> Result<Preference, StoreError>`; `save_preferences(...) -> Result<(), StoreError>` atômico | `storage/file_state_store.rs` via `storage/secure_file.rs` e `storage/path_validator.rs` | `0o600`, escrita atômica, sem estado operacional; nenhum `std::fs::write()` direto (FR-013) |
| `AuthProvider` | resolver `CredentialRef`, verificar credencial em tempo constante, encerrar sessão | `rc/auth.rs` (provider local htpasswd/`.tokens/`) | Domínio nunca lê arquivo de segredo; falha não vira log nem retry em loop (FR-011/FR-012) |

Contrato de erro comum: `StatusError::{Unauthorized, Unavailable, Timeout, InvalidConfig}` mapeado para `Unavailable`/`Disconnected` com ação de nova tentativa; backoff exponencial limitado em `libs/domain/src/service/degradation.rs`. A suíte `tests/contract/run_conformance.rs` executa os mesmos 20 casos (`tests/contract/cases.json`) contra os dois adaptadores e exige 20/20 sem diferença observável (SC-004). A seleção de contrato fica em configuração externa à apresentação e nunca em componente de UI.

## Test Strategy

1. **TDD obrigatório (revoga o template)**: diferente de `tasks-template.md:12`, testes não são opcionais neste projeto — princípio II da constituição (PBT) e stack §10 (TDD) os tornam requisito. Cada story começa com tarefas `EXPECT RED` com ID próprio; cada uma inclui proptest para invariantes, `tempfile` para I/O e casos de segurança symlink/path traversal quando há fronteira de mount, URI ou arquivo. O teste falha antes da implementação; o green só é reivindicado na tarefa seguinte, com execução real na fase de implementação. Nenhuma tarefa deste artefato afirma que teste passou. A matriz no fim de `tasks.md` lista explicitamente quais `T###` cobrem cada um dos 22 FRs e 8 SCs.
2. **Domínio (Rust)**: `proptest` para totalidade de estados, faixa de percentual, classificação de path/symlink, imutabilidade de `Unmanaged`, coalescência de lotes e convergência dos dois contratos; `cargo nextest run` como runner.
3. **Contrato**: 20 casos × 2 formatos de status; um arquivo de contrato por gerenciador de arquivos (Windows Explorer, Finder, Nemo, Nautilus, Dolphin) e um para `DocumentsProvider` Android. Contrato de overlay verifica 95/100 emblemas corretos e zero falso positivo fora do mount (SC-003).
4. **Integração**: fluxos isolados por story com `StatusSource` controlado e relógio falso — painel, degradação, ciclo de vida de remotes; nenhum teste de story depende de overlay/Android alheios.
5. **Front-end**: Vitest para componentes Svelte 5 Runes (`status_panel.spec.ts`, `remote_manager.spec.ts`); Playwright para E2E de atualização, ausência de overlay e ciclo de vida de remote; nenhuma chamada síncrona à origem de estado no caminho de interação.
6. **Segurança**: testes separados de path traversal, symlink para fora do mount, permissões `0o600`, bind RC, autenticação/bloqueio e varredura automatizada com zero segredos em log/erro/repositório (SC-006).
7. **Desempenho**: bancada com 100 arquivos e três repetições mede p95 até painel e overlay (SC-001); cenário com 10.000 entradas/200 visíveis conta no máximo quatro consultas agrupadas e p95 ≤ 5 s (SC-007); nenhuma consulta por arquivo acima de 1.000 entradas (FR-006).
8. **Matriz E2E por SO**: Windows Explorer, Finder, Nemo, Nautilus, Dolphin, Android com provedor SAF e Android sem provedor; cobertura alvo 4/4 plataformas e 3/3 gerenciadores Linux (SC-002).
9. **Gates**: `./verify.sh` (fmt → clippy pedantic → `nextest` → Vitest → Playwright → varredura de segredos), supply-chain (`cargo deny`/`cargo audit`) e `check_work_order_dag.py` sobre `tasks.md`; executados na implementação pelo orquestrador, não nesta wave.

### Propriedade explícita dos testes por user story

| Story | Tarefas de teste (ID próprio) | Técnicas exigidas |
|---|---|---|
| US1 (P1) | T014, T015, T016 | `proptest` de coalescência (T015); `tempfile` para mounts/config simulados e symlink/path traversal (T016); Vitest/integração/p95 (T014) |
| US2 (P2) | T020, T021 | contrato por gerenciador (T020); `proptest` de geração de `OverlayDecision` e segurança symlink/path traversal com `tempfile` (T021) |
| US3 (P3) | T027, T028, T031 | CRUD/credenciais (T027); `proptest` de preferências e I/O com `tempfile`, permissões `0o600` e ausência de estado operacional duplicado (T028); reconexão (T031) |
| US4 (P4) | T033, T034 | spike SAF e fallback (T033); `proptest` de mapeamento de estado/percentual e segurança de URI/symlink com `tempfile` (T034) |

Foundational complementa com T005 (20 casos nos dois contratos, ADAPT), T006/T008 (proptest), T010 (symlink/traversal/permissões com `tempfile`) e T013 (redação de segredos).

## Security

- **RC**: bind em loopback por padrão; autenticação com `--rc-user`/`--rc-pass` ou `--rc-htpasswd`; TLS quando a porta for alcançável por terceiros; `--rc-no-auth` nunca fora de loopback; configuração não loopback sem autenticação é recusada antes de qualquer conexão (FR-011, SC-006).
- **Segredos**: `AuthProvider` resolve referências em `.tokens/` (`0o600`); `logging/redaction.rs` sanitiza payloads de erro e `tracing`; `check_secrets.sh` varre logs, mensagens, relatórios e repositório; nenhuma credencial em `PathStatus`, `OverlayDecision`, `Preference` ou `Debug` de `AuthSession` (FR-012).
- **Filesystem**: `PathValidator` resolve symlinks e exige destino dentro de mount configurado antes de classificar ou ler; paths fora de mount são `Unmanaged`, sem consulta e sem emblema; `SecureFileCreator` cria/escreve com `0o600` (`0o700` para diretórios), escrita atômica e sem `std::fs::write()` direto (FR-013..FR-015).
- **Autenticação**: comparação em tempo constante (`subtle::ConstantTimeEq`), backoff exponencial limitado e sem loop de repetição em caso de "acesso não autorizado" (edge case RC não autorizado).
- **Android**: sem mount nativo, sem root e sem elevação de privilégio; ausência de `DocumentsProvider` compatível é degradação explícita (FR-021).

## Performance

- Medição canônica: instante da mudança no VFS → renderização observável no painel e no overlay; limite p95 ≤ 5 s com 100 arquivos e ≥ 3 repetições (SC-001).
- Consultas em lote: no máximo uma requisição por 50 entradas visíveis; nenhuma varredura por arquivo em diretórios > 1.000 entradas; em 10.000 entradas/200 visíveis, no máximo quatro consultas agrupadas por ciclo (FR-006/FR-022, SC-007).
- `StatusService` e commands Tauri são assíncronos; nenhuma chamada bloqueante à origem de estado na thread de interação ou no loop egui (FR-004).
- Overlays aplicam somente entradas cuja `generation` mudou; `CacheRestarting`/`Disconnected` invalidam dados antigos antes da nova exibição (FR-017/FR-018).
- Instalação limpa: mediana ≤ 10 min até primeiro estado real e ≥ 90% sem intervenção externa (SC-005), aferida por `scripts/ci/clean_install_benchmark.sh`.

## Risks

| Risco | Impacto | Mitigação / monitoramento |
|---|---|---|
| Contrato do mantenedor pendente — **ADAPT**, não congelado (`[NV]` https://github.com/rclone/rclone/issues/8779, resposta do @ncw não recebida) | Mudança de vocabulário quebraria apresentações acopladas a `paths`/`statuses` | Dois adaptadores trocáveis por configuração + modelo canônico estável + 20/20 casos nos dois formatos (SC-004); risco carregado, não pré-condição nem contrato final; reavaliar `research` apenas se a mudança romper a porta |
| FUSE/mount e confiabilidade de eventos do VFS por kernel/SO | Estados ausentes ou stale em mount indisponível | `PathClassifier` + `degradation.rs` com `Unavailable` e backoff limitado; matriz de versões do rclone e distribuições Linux definida na implementação e validada pela suíte de contrato |
| Android SAF não consegue representar estado VFS sem mount visível (`[NV]`) | Story P4 sem estado confiável | Spike RED em T033/T034 antes de T035; ponte `StatusBridge` sobre `StatusSource`; degradação explícita sem provedor; instrumentação em emulador/dispositivo |
| APIs de overlay fragmentadas (Finder Sync/notarização, shell do Windows, Nemo/Nautilus/Dolphin) | Atraso ou falha de emblema em uma plataforma | Adaptador por SO atrás de `OverlayAdapter`, `capability.rs` com aviso ao usuário, contratos por gerenciador; sem notarização necessária para validação de desenvolvimento |
| Licenças/supply-chain e breaking changes de egui/Tauri/Svelte | Incompatibilidade ou dependência fora da norma FOSS | Versões fixadas, `cargo deny check && cargo audit`, auditoria de licenças no gate, egui confinado a `apps/status-bar/` (ADR 0003) |
| Amplificação de consultas/DoS em diretório grande (issue #9036, `[NV]`) | p95 acima de 5 s | Coalescência e limites em `BatchCoalescer`; migração futura para event streaming fora desta entrega |
| Duplicação acidental de estado operacional no `StateStore` | Divergência entre cliente e rclone | `Preference` exclui remotes/cache/uploads; revisão de modelo e teste de persistência em T011/T028 |

## R6 — tasks-toissues (portaria da constituição)

A conversão de cada `T###` em issue rastreável acontece **após** `11 analyze` (read-only) e **antes** de `12 implement`, conforme a constituição v1.2.0. Este artefato apenas escreve `plan.md` e `tasks.md`: nenhuma issue é criada, rotulada, vinculada ou fechada aqui, e nenhum ID externo é fabricado. A nota correspondente está em `tasks.md`.

## Complexity Tracking

Nenhuma violação de constituição ou ADR exige justificativa adicional. Tabela vazia por design: as duas fontes de contrato são adaptadores da mesma porta, o painel egui é exceção documentada e não há persistência operacional no cliente.

**Outside scope (confirmado)**: egui como GUI principal; reimplementar rclone/cache/upload/API RC; RC público ou sem autenticação; credenciais em claro; merge do PR #26; event streaming #9036; Postgres/SQLite/Zitadel neste cliente; mount nativo/root no Android; aparência nativa do painel de diagnóstico.
