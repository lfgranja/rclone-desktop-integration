# Evidência — rclone-desktop-integration

**Data:** 2026-11-28 · **Alvo:** `.specify/validations/rclone-desktop-integration/` · **Roteiro:** `./test-roadmap.md`
**Natureza:** projeto de **especificação**. Este arquivo registra apenas o que foi realmente observado; todo resultado de execução futura está **[NV]** com "não executado". Nenhuma captura de tela, log, commits, issue, PR ou check remoto foi inventado.

## Tabela de evidência

| Passo | Comando/ação | Saída observada | PASS/FAIL/NV | Referência |
|---|---|---|---|---|
| 0 — Pré-voo documental (já executado pelo orquestrador) | Leitura integral de spec/plan/tasks/analyze/converge/clarify/checklist/assessment/ADRs + `check_task_id_uniqueness.py` e `check_work_order_dag.py` | `[EV]` `PASS (tasks_files=1 duplicates=0 baselined=0)`, rc=0; `PASS (files=1 tasks=39 edges=61 cycles=0)`, rc=0; `spec.md` com 22 FRs (FR-001–FR-022) e 8 SCs (SC-001–SC-008); `clarify.md` com CL001–CL003 resolvidas, 0 em aberto; checklist com 26 itens `[x]`, 0 `[ ]`; `decision.md` com `Veredito: go`; `analyze.md` = `APROVADO COM RESSALVAS` (ANL001–ANL012, F001–F004) | **PASS `[EV]`** | `specs/001-rclone-desktop-integration/analyze.md` linhas 62–69; `converge.md` C001; `spec.md`, `clarify.md`, `checklists/requirements.md`, `.specify/assessments/.../decision.md` |
| 1 — Conferência documental dos gates (reexecução futura) | Releitura dos artefatos e, se decidido, nova execução dos scripts de gate | **[NV]** — não executado nesta wave; a conferência `[EV]` da linha 0 não é reexecução nem autoriza resultado novo | **[NV]** | Sem captura nova: registrar comando e saída quando houver execução real |
| 2 — EXPECT RED do Foundational | `cargo nextest run` sobre `tests/contract/{cases.json,status_fork.json,status_upstream.json}`, `path_status_proptest.rs`, `status_source_contract.rs`, `batch_coalescer_proptest.rs`, `path_validator_proptest.rs`, `secure_file_permissions.rs` | **[NV]** — não executado; nenhuma saída RED foi capturada (T005, T006, T008, T010) | **[NV]** | Sem captura: preencher somente com a saída exata do RED antes do GREEN |
| 3 — ADAPT: conformidade nos dois contratos | `cargo nextest run ... run_conformance` alternando payload `fork` e `upstream` | **[NV]** — não executado; 20/20 em cada formato não foi observado; resposta do @ncw na issue #8779 permanece `[NV]` (T005, T012, T013) | **[NV]** | Sem captura: nenhum relatório de conformidade registrado |
| 4 — Persistência segura e limites de path | Proptest de preferências + `tempfile`, symlink dentro/fora do mount, path traversal, `stat -c %a` | **[NV]** — não executado; permissão `0o600`, escrita atômica, ausência de estado operacional duplicado e classificação `Unmanaged` não observados (T011, T028) | **[NV]** | Sem captura: nenhuma saída de filesystem registrada |
| 5 — RC loopback/auth e varredura de segredos | `rc_bind_auth_matrix.rs`, `secret_redaction.rs`, `scripts/ci/check_secrets.sh` | **[NV]** — não executado; matriz 100% loopback, recusa de bind inseguro e zero segredos não observados (T012, T013, T027, T037) | **[NV]** | Sem captura: nenhum log de matriz ou varredura registrado |
| 6 — Invariantes de domínio e agrupamento | `proptest` de `PathStatus`, `StatusSource` e `BatchCoalescer` com 10.000 entradas/200 visíveis | **[NV]** — não executado; totalidade dos estados, faixa `0..=100`, monotonicidade de `generation` e limite de consultas não observados (T006, T008, T009, T015) | **[NV]** | Sem captura: nenhuma saída de proptest registrada |
| 7 — US1: painel Svelte 5 Runes e egui | Vitest + Playwright de `status_panel.spec.ts` com `StatusSource` controlado | **[NV]** — não executado; estados 40%/pendente/indisponível, atualização ≤ 5 s e responsividade da UI não observados (T014, T017, T018, T019) | **[NV]** | Sem captura: nenhuma saída de Vitest/Playwright registrada |
| 8 — Degradação, FUSE e mount ausente | `degradation_flow.rs`, `retry_backoff.rs`, mount FUSE por kernel/distribuição, `tempfile`, symlink fora do mount | **[NV]** — não executado; `Unavailable` com timestamp antigo, `CacheRestarting` e backoff limitado não observados; matriz FUSE/rclone indefinida (T016, T019) | **[NV]** | Sem captura: nenhuma saída de mount/degradação registrada |
| 9 — US2: overlays nos cinco gerenciadores | Contratos de Explorer/Finder/Nemo/Nautilus/Dolphin (100 cenários cada), `overlay_decision_proptest.rs`, `overlay_symlink_traversal.rs`, `capability.rs` | **[NV]** — não executado; 95/100 emblemas, p95 ≤ 5 s, zero falso positivo fora do mount e aviso sem gerenciador não observados (T020–T026) | **[NV]** | Sem captura: nenhuma captura de tela ou log de overlay registrado |
| 10 — US3: ciclo de vida de remotes | `remote_management_flow.rs`, Vitest de `RemoteManager.svelte`, Playwright `remote_lifecycle.spec.ts` | **[NV]** — não executado; CRUD pela UI, reflexo em ≤ 5 s, "desconectado" sem estado antigo e erro sem segredo não observados (T027, T029–T032) | **[NV]** | Sem captura: nenhuma saída de integração/E2E registrada |
| 11 — Instalação limpa (SC-005) | `scripts/ci/clean_install_benchmark.sh`, cinco instalações por plataforma | **[NV]** — não executado; mediana ≤ 10 min e ≥ 90% sem intervenção não observados (T037, T039) | **[NV]** | Sem captura: nenhum log de benchmark registrado |
| 12 — US4: Android/SAF | Spikes RED T033/T034, testes Kotlin, `android_status_mapping_proptest.rs`, `android_document_uri_traversal.rs`, instrumentação sem provedor | **[NV]** — não executado; navegação SAF, abertura offline, estado/percentual idênticos ao painel, fallback e ausência de mount/root não observados (T033–T036) | **[NV]** | Sem captura: nenhuma saída de emulador/dispositivo registrada |
| 13 — Desempenho p95 e lote 10.000 | `latency_p95.rs` (100 arquivos, ≥ 3 repetições) e `batch_10k_proptest.rs` | **[NV]** — não executado; p95 ≤ 5 s e no máximo quatro consultas agrupadas por ciclo não observados (T014, T015, T019) | **[NV]** | Sem captura: nenhuma distribuição de latência registrada |
| 14 — Matriz multiplataforma 4/4 e 3/3 | Execução do fluxo de consulta em Linux, macOS, Windows e Android; três gerenciadores Linux por contrato | **[NV]** — não executado; nenhuma combinação de plataforma/gerenciador foi validada por observação (T020, T026, T033, T036) | **[NV]** | Sem captura: nenhuma matriz preenchida |
| 15 — Regressão tripla (SC-008) | `scripts/ci/regression_runs.sh` + `regression_suite.rs`, três execuções consecutivas P1–P4 | **[NV]** — não executado; nenhuma das três execuções registrada (T038, T039) | **[NV]** | Sem captura: nenhum log de regressão registrado |
| 16 — Gates finais, R6 e R4 | `./verify.sh`, supply-chain, `tasks-toissues`, preenchimento final de `validate.md` | **[NV]** — não executado; nenhum gate de implementação, issue, PR, check remoto ou aprovação R4 observado (T001, T013, T037–T039) | **[NV]** | Sem captura: R4 permanece pendente |

**Contagem:** 1 item `[EV]` (pré-voo documental, já executado pelo orquestrador) e **16 itens `[NV]`** (um por passo do roteiro). Nenhuma linha foi marcada FAIL porque nenhuma execução de teste ocorreu nesta wave; `[NV]` não é aprovação nem reprovação.

## Notas

- Nenhuma captura de tela de overlay/SAF/painel foi produzida: não há execução de UI nesta wave. Os nomes de capturas no roteiro são um **plano**, não artefatos existentes.
- A aprovação R4 depende de execução real e captura observada; nenhuma inferência a partir de contagens documentais, do `Veredito: go` (R1) ou das três clarificações (R3) é usada para aprová-la.
- Nenhuma operação de git (`add`/`commit`/`push`), issue, PR, publicação externa, build, lint, teste ou formatador foi executada para produzir este arquivo.

## 2026-11-28 — ciclo de adoção do repositório (branch `feature/001-sdd-adoption`)

| Passo | Comando/ação | Saída observada | PASS/FAIL/[NV] | Referência |
|---|---|---|---|---|
| A1 — preservação | `tar` + `sha256sum` dos 89 artefatos antes de `git init` | 89 arquivos preservados e checksums conferidos | PASS `[EV]` | manifesto temporário `/tmp/rclone-sdd-hold-20261128T224317Z/MANIFEST.sha256` |
| A2 — backup do legado | `git push -u origin legacy/python-2026-11-28` a partir de `origin/dev` `bc9995d` | `[new branch] legacy/python-2026-11-28 -> legacy/python-2026-11-28` | PASS `[EV]` | https://github.com/lfgranja/rclone-desktop-integration/tree/legacy/python-2026-11-28 |
| A3 — gate local | `bash verify.sh` | fmt, clippy pedantic com `-D warnings`, 7 testes `nextest`, quatro gates documentais, `svelte-check`, `vitest` e varredura de segredos; saída final `verify: PASS` | PASS `[EV]` | saída colada no terminal desta sessão |
| A4 — gate remoto | checks do GitHub Actions no head do PR | não executado até a abertura do PR | `[NV]` | — |
| A5 — revisão agêntica | ACR independente com contexto limpo | não executada | `[NV]` | — |
| A6 — produto SC-001–SC-008 | overlays, SAF, FUSE, p95, instalação limpa e regressão tripla | não executados; a feature permanece em estágio de especificação | `[NV]` | `evidence.md` passos 1–16 acima |

Os passos A4 e A6 não são aprovados por inferência. O gate local A3 cobre apenas o incremento de adoção (workspace, portas de domínio, adaptador determinístico, CI e artefatos SDD), não os critérios de sucesso do produto.
