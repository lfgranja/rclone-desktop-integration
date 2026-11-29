# Roteiro de testes — rclone-desktop-integration

**Slug**: `rclone-desktop-integration` · **Data**: 2026-11-28
**Superfícies**: CLI/Rust, HTTP/RC em loopback, UI (Tauri v2 + Svelte 5 Runes e painel egui), SO (Windows shell, Finder Sync, Nemo/Nautilus/Dolphin e Android SAF).
**Escopo**: FR-001..FR-022 e SC-001..SC-008 de `specs/001-rclone-desktop-integration/spec.md`; T001..T039 de `tasks.md`.

**Executor**: orquestrador, na fase de implementação/validação. Este arquivo é um **plano**: nenhum passo abaixo foi executado para produzi-lo. Este é um projeto de **especificação** — não há código de produto, build, teste, lint, formatação, gate de implementação nem publicação executados nesta wave. Todo resultado de execução futura permanece **[NV]** até captura real em `evidence.md` e `validate.md`. Nenhuma captura é preenchida por inferência.

## Pré-condições

1. Artefatos do ciclo presentes e não vazios: `spec.md`, `plan.md`, `tasks.md`, `analyze.md`, `converge.md`, `clarify.md`, `checklists/requirements.md`, assessment `decision.md` e ADRs `0001`–`0003`. Gate R1 com `Veredito: go` e R3 com três clarificações resolvidas (CL001–CL003), zero perguntas abertas.
2. Resultados documentais já obtidos pelo orquestrador são **distintos** de execução de teste: `[EV]` 22 FRs, 8 SCs, 39 tarefas, DAG PASS (`files=1 tasks=39 edges=61 cycles=0`), unicidade PASS, checklist 26 `[x]`, `analyze.md` = `APROVADO COM RESSALVAS`. Qualquer reexecução futura precisa de nova captura.
3. Implementação entregue nos paths ratificados (`libs/domain/`, `libs/infra/`, `apps/desktop/`, `apps/status-bar/`, `apps/android/provider/`, `tests/`, `scripts/ci/`). Nenhum gate, CI, ADR, política, segredo ou repositório externo é alterado por este roteiro.
4. Ambiente de execução disponível: toolchain fixada em `rust-toolchain.toml`, Node/Vitest/Playwright, rclone com API RC em loopback, mounts FUSE simulados e reais, sessão gráfica por gerenciador de arquivos e emulador/dispositivo Android. Não disponível ⇒ registrar `[NV]`, nunca simular aprovação.
5. Testes `EXPECT RED` são escritos e executados **antes** da implementação correspondente; o `green` só é reivindicado com saída observada na tarefa seguinte. `proptest` cobre invariantes e `tempfile` isola todo I/O; symlink e path traversal são casos obrigatórios sempre que há fronteira de mount, URI ou arquivo de preferências.
6. ADAPT (issue #8779 / @ncw): o formato do fork (`paths`/`statuses`, `local`, `upload`, `bytes`) não é contrato final; a proposta upstream (`status`, `percentage`, `vfs/dir-status`) é o segundo adaptador. A resposta do mantenedor está `[NV]` e não é pré-condição. Nenhuma tarefa depende do desfecho.
7. R6 (`tasks-toissues`) e R4 (aprovação) permanecem pendentes; nenhum ID externo é fabricado e nenhuma aprovação é inferida deste documento.

## Passos

1. **Ação**: conferir o estado documental do ciclo e os gates já executados pelo orquestrador (`decision.md`, contagens de spec, checklist e tasks, resultados de `check_task_id_uniqueness.py` e `check_work_order_dag.py`, `analyze.md`/`converge.md`).
   **Esperado**: coerência entre artefatos; `Veredito: go`, 22 FRs, 8 SCs, 3 clarificações, 26 itens `[x]`, 39 tarefas sem duplicata/ciclo; nenhum path fora do escopo da wave alterado. Reexecuções não realizadas ficam `[NV]`.
   **Superfície**: CLI/leitura · **automatizável?**: sim · **ID**: T001, T002, T003, T004, FR-012, SC-005, SC-006.

2. **Ação (EXPECT RED — Foundational)**: escrever e executar antes da implementação os testes `tests/contract/{cases.json,status_fork.json,status_upstream.json}`, `libs/domain/tests/path_status_proptest.rs`, `status_source_contract.rs`, `batch_coalescer_proptest.rs` e `tests/security/{path_validator_proptest.rs,secure_file_permissions.rs}`; usar `tempfile` para mounts simulados e incluir symlink/path traversal.
   **Esperado**: falha esperada por API/adaptador ausente, com saída RED capturada antes de qualquer GREEN. Sem captura do RED, registrar `[NV]`; não reconstruir a saída depois.
   **Superfície**: CLI/`cargo nextest` · **automatizável?**: sim · **ID**: T005, T006, T007, T008, T010; FR-001, FR-002, FR-006, FR-008, FR-012–FR-015; SC-004, SC-007.

3. **Ação (ADAPT — contrato ncw #8779)**: executar `tests/contract/run_conformance.rs` com os dois formatos selecionados por configuração externa (`fork` e `upstream`), alternando os payloads sem tocar em apresentação; acompanhar a resposta pendente da issue #8779 (`[NV]`).
   **Esperado**: 20/20 casos aprovados em **cada** formato, nenhuma diferença observável para usuário/painel/overlays/SAF e nenhum formato congelado como final. Se a resposta upstream chegar, absorvê-la apenas na camada de acesso; até lá, `[NV]`.
   **Superfície**: CLI/HTTP (fixture) · **automatizável?**: sim · **ID**: T005, T012, T013; FR-008, FR-009; SC-004.

4. **Ação (persistência segura e limites de path)**: executar proptests de preferências e de `PathValidator` com `tempfile`; criar symlinks dentro e fora de mount, paths com `..`, e inspecionar permissões com `stat -c %a` no arquivo de preferências e no diretório `.tokens/`.
   **Esperado**: somente `Preference` persistida, escrita atômica com `0o600` (`0o700` em diretórios), nenhum remote/cache/upload duplicado, nenhum segredo em erro; symlink para fora do mount e traversal classificados como `Unmanaged`, sem consulta e sem overlay.
   **Superfície**: CLI/SO/filesystem · **automatizável?**: sim · **ID**: T011 (testes inline std-only verificados em A19); T010 (#104) e T028 (#124) **parciais `[NV]`** — exigem `path_validator_proptest.rs`, `secure_file_permissions.rs`, `remote_preference_proptest.rs` e `remote_secret_permissions.rs` com `proptest`/`tempfile` e saída RED capturada antes do GREEN, não observada; FR-012, FR-013, FR-014, FR-015.

5. **Ação (RC loopback/auth e segredos)**: executar `tests/security/rc_bind_auth_matrix.rs`, `tests/security/secret_redaction.rs` e `scripts/ci/check_secrets.sh`, incluindo credencial inválida, bind não loopback sem autenticação e tentativa de acesso não autorizado.
   **Esperado**: 100% das conexões em loopback, autenticação quando exigida, recusa de bind inseguro **antes** de conectar, sessão encerrada sem loop de repetição, zero segredos em log/erro/relatório/repositório.
   **Superfície**: HTTP/CLI · **automatizável?**: sim · **ID**: T012, T013, T027, T037; FR-011, FR-012; SC-006. A matriz RC/auth permanece `[NV]`; a varredura de higiene do repositório por `verify.sh` foi executada e creditada em A19 (`secrets-hygiene: PASS (scanned 340, 0 findings)`) — não é a matriz.

6. **Ação (invariantes de domínio e agrupamento)**: executar `path_status_proptest.rs`, `status_source_contract.rs` e `batch_coalescer_proptest.rs` com geradores de 10.000 entradas/200 visíveis; instrumentar contagem de requisições por ciclo.
   **Esperado**: totalidade dos dez estados canônicos, percentual em `0..=100`, `stale` explícito, `generation` monotônica, imutabilidade de `Unmanaged`; no máximo uma consulta por 50 entradas visíveis, nenhuma por arquivo em diretórios > 1.000 entradas.
   **Superfície**: CLI/Rust (`proptest`) · **automatizável?**: sim · **ID**: T006, T008, T009, T015; FR-001, FR-002, FR-006, FR-022; SC-007.

7. **Ação (US1 — painel e diagnóstico)**: executar Vitest/Playwright do painel com `StatusSource` controlado — arquivo em upload a 40%, pendente sem percentual, erro com ação de nova tentativa — e verificar o painel egui confinado a `apps/status-bar/`.
   **Esperado**: estado e percentual corretos, atualização em até 5 s (p95), UI responsiva sem chamada síncrona à origem no caminho de interação; em falha, "indisponível" sem reaproveitar valor antigo; egui não substitui a GUI principal nem configura remotes.
   **Superfície**: UI/HTTP · **automatizável?**: sim · **ID**: T014, T017, T018, T019; FR-001, FR-003, FR-004, FR-019; SC-001.

8. **Ação (degradação, FUSE e mount)**: executar `degradation_flow.rs` e `retry_backoff.rs` com mounts simulados por `tempfile` e, quando disponível, mount FUSE real por kernel/distribuição; desligar mount, iniciar reset de cache, simular falha/time-out do RC e testar symlink para fora do mount.
   **Esperado**: `Unavailable` com última observação marcada como antiga e backoff exponencial limitado sem encerrar a aplicação; `CacheRestarting` invalida dados pré-reset e mostra o estado real em até 5 s; nenhuma consulta/emblema para path não gerenciado. A matriz exata de versões do rclone/distribuições FUSE fica `[NV]` até execução.
   **Superfície**: SO/FUSE/CLI · **automatizável?**: parcial (depende de kernel, FUSE e privilégios) · **ID**: T016, T019; FR-014, FR-015, FR-016, FR-017, FR-019.

9. **Ação (US2 — overlays por gerenciador)**: executar os cinco contratos de overlay (100 cenários por plataforma) em Windows Explorer, Finder, Nemo, Nautilus e Dolphin, mais o proptest de `OverlayDecision` e o teste de symlink/path traversal; desinstalar o gerenciador para testar `capability.rs`.
   **Esperado**: ≥ 95/100 emblemas corretos por plataforma, convergência p95 ≤ 5 s, decisões idempotentes por `generation`, zero emblema fora do mount e nenhuma consulta por arquivo; sem mecanismo disponível, aviso ao usuário com painel e gestão de remotes operacionais.
   **Superfície**: SO/UI · **automatizável?**: parcial (instaladores e sessão gráfica por SO) · **ID**: T020, T021, T022, T023, T024, T025, T026; FR-001, FR-005, FR-006, FR-007, FR-014, FR-015; SC-002, SC-003.

10. **Ação (US3 — ciclo de vida de remotes)**: em instalação limpa, executar `remote_management_flow.rs`, Vitest de `RemoteManager.svelte` e Playwright `remote_lifecycle.spec.ts`: listar/adicionar/editar/remover/conectar/desconectar, credencial inválida e reconexão.
    **Esperado**: reflexo no painel em até 5 s; desconexão mostra "desconectado" sem reaproveitar estados antigos; erro explicado sem exibir segredo e sem conexão não autorizada.
    **Superfície**: UI/HTTP/CLI · **automatizável?**: sim · **ID**: T027, T029, T030, T031, T032; FR-010, FR-011, FR-012, FR-018; SC-005, SC-006.

11. **Ação (instalação limpa — SC-005)**: executar `scripts/ci/clean_install_benchmark.sh` em cinco instalações limpas por plataforma, do início da instalação até o primeiro estado real de arquivo.
    **Esperado**: mediana ≤ 10 min e ≥ 90% das instalações sem intervenção externa; cada execução com log capturado. Sem execução, `[NV]`.
    **Superfície**: CLI/SO · **automatizável?**: parcial (depende de máquina limpa por plataforma) · **ID**: T037, T039; SC-005.

12. **Ação (US4 — Android/SAF)**: executar os spikes RED T033/T034 **antes** de T035, depois `RcloneDocumentsProviderTest.kt`, `NoProviderFallbackTest.kt`, o proptest de mapeamento SAF, o teste de URI/symlink traversal com `tempfile` e a instrumentação `NoProviderFallbackInstrumentedTest.kt` em emulador/dispositivo.
    **Esperado**: navegação e abertura de arquivo em cache sem rede via `DocumentsProvider`, estado/percentual idênticos ao painel em até 5 s, nenhum mount nativo/root/elevação; URI e documentId fora da raiz não acessam arquivos; sem provedor compatível, aviso específico com remotes e preferências funcionais. A capacidade real do SAF de representar estado VFS é `[NV]` até o spike.
    **Superfície**: SO/Android/UI · **automatizável?**: parcial (emulador/dispositivo) · **ID**: T033, T034, T035, T036; FR-001, FR-002, FR-014, FR-015, FR-020, FR-021; SC-002.

13. **Ação (desempenho p95 e lote de 10.000)**: executar `tests/performance/latency_p95.rs` (100 arquivos, ≥ 3 repetições, mudança no VFS → painel e overlay) e `batch_10k_proptest.rs` (10.000 entradas/200 visíveis), registrando latências e contagem de consultas.
    **Esperado**: p95 ≤ 5 s no painel e no overlay e no máximo quatro consultas agrupadas por ciclo; nenhuma consulta por arquivo acima de 1.000 entradas.
    **Superfície**: CLI/UI · **automatizável?**: sim · **ID**: T014, T015, T019; FR-006, FR-022; SC-001, SC-007.

14. **Ação (matriz multiplataforma)**: consolidar a execução do fluxo "consultar estado de um arquivo" nas quatro plataformas-alvo, com os três gerenciadores Linux cobertos por contrato e Android com e sem provedor SAF.
    **Esperado**: cobertura 4/4 plataformas e 3/3 gerenciadores Linux, cada combinação com saída observada; nenhuma plataforma marcada como aprovada por inferência a partir de outra.
    **Superfície**: SO/UI · **automatizável?**: parcial · **ID**: T020, T026, T033, T036; FR-005, FR-007, FR-020, FR-021; SC-002, SC-003.

15. **Ação (regressão tripla — SC-008)**: executar `scripts/ci/regression_runs.sh` e `tests/integration/regression_suite.rs` com as stories P1–P4 em três execuções consecutivas após cada entrega.
    **Esperado**: três execuções sem regressão funcional; saídas das três registradas em `evidence.md`. Qualquer divergência bloqueia R4.
    **Superfície**: CLI/UI/SO · **automatizável?**: sim · **ID**: T038, T039; FR-001–FR-022; SC-008.

16. **Ação (gates finais, R6 e R4)**: executar `./verify.sh` (fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos), gates de supply-chain, converter T001–T039 em issues rastreáveis **após** `analyze.md` (R6) e preencher `evidence.md`/`validate.md` somente com capturas observadas; conferir diff restrito aos paths da feature.
    **Esperado**: cada gate com saída e código de retorno capturados, nenhum ID externo fabricado, nenhuma issue/PR/publicação assumida. Sem captura, o item permanece `[NV]` e R4 continua pendente.
    **Superfície**: CLI/CI/Forgejo · **automatizável?**: parcial (revisão/autoridade externa) · **ID**: T001, T013, T037, T038, T039; FR-012; SC-005, SC-006, SC-008.
17. **Ação (ciclo 008 / B9 — `OverlayDecision` e porta `OverlayAdapter`; planejado)**: na worktree `feature/008-overlay-decision`, executar em ordem: (1) escrever os testes de asserção e rodar `cargo nextest run -E 'test(overlay_decision)' --nocapture` ainda com a primeira landing deliberadamente incompleta (`OverlayDecision::new` → `None`, `OverlayDecisionService::plan` → vetor vazio), capturando o RED **antes** de qualquer implementação; **Esperado**: falha de asserção em runtime (não de compilação), com saída exata e data, sem reconstruir a saída depois; (2) implementar o mapeamento 1:1 de `PathStatus` em `OverlayDecision` (`BadgeKind`, `percentage_label`, `source_generation`, `decided_at`), sem decisão para `Unmanaged`/obsolescência/observação futura, sem atualização quando `source_generation` é igual e com `plan` deduplicando por path, mantendo a maior geração e emitindo somente decisões alteradas, além da porta `OverlayAdapter` (`capabilities()`/`apply()`) e de `OverlayError` no domínio, IO-free; repetir o mesmo comando; **Esperado**: GREEN com todos os testes aprovados, saída e data capturadas; (3) executar `bash verify.sh`; **Esperado**: gate completo (fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos) sem relaxamento, `rc=0` e log integral capturado.
    **Pré-condições**: crate Rust de domínio `libs/domain/` puro, toolchain fixada em `rust-toolchain.toml` e worktree `feature/008-overlay-decision` criada a partir de `dev`; nenhum gate, baseline, ADR, policy, segredo ou `converge.md` é alterado.
    **Captura**: RED em `evidence.md` passo 17, com comando, saída exata e data anteriores ao GREEN; GREEN e `bash verify.sh` registrados no mesmo passo, com saída, código de retorno e data posteriores; sem captura observada, manter `[NV]`.
    **Superfície**: CLI/Rust · **automatizável?**: sim · **ID**: T020, T021, T022, T023; FR-005, FR-006 · **Estado**: **[NV]** — planejado, nenhum comando foi executado para produzir este passo · **Rollback**: reverter o commit do ciclo 008 em `dev`, sem tocar em gates, baselines, ADRs, proteções ou `converge.md` (append-only).
18. **Ação (ciclo 011 / B4 — painel de estado E2E; planejado)**: na worktree `feature/011-status-panel-e2e`, executar em ordem: (1) **RED antes da UI** — escrever o spec Playwright e executar `npm --prefix apps/desktop run test:e2e` com `?mock=1` e o cliente controlado `window.__statusPanel` (`setStatuses`/`setDelay`/`refresh`), ainda sem a implementação do painel (a primeira landing entrega somente testes/config/dependência), capturando a saída RED exata e datada **antes** de qualquer implementação; **Esperado**: falha de asserção por ausência de hooks/seletores (`[data-testid="status-panel"]`, `status-tile`, `status-state`, `status-percentage`, `status-retry`, `ping`, `ping-count`, `status-busy` com texto `Atualizando…`), sem reconstruir a saída depois; (2) **GREEN após a implementação do painel** — implementar o cliente mock controlado e os componentes Svelte 5 Runes do painel (40% com texto `40%`, pendente sem percentual, indisponível com botão "Atualizar", `ping` clicável durante refresh com atraso) e repetir o mesmo comando; **Esperado**: GREEN com todos os testes aprovados, saída e data capturadas; (3) executar `npm --prefix apps/desktop run check`, `npm --prefix apps/desktop run test:unit` e `npm --prefix apps/desktop run test:e2e`; **Esperado**: checagem estática, testes unitários e E2E aprovados sem relaxamento, com saída, código de retorno e data capturados.
    **Escopo**: FR-003, FR-004; T014, T018.
    **Pré-condições**: scaffold Svelte 5 em `apps/desktop/` com Vitest e Playwright `1.65.1` pinado com **Chromium bundled** (sem `channel`; o canal Chrome foi removido após `browserType.launch` falhar em `/opt/google/chrome/chrome`; a CI precisará de `npx playwright install chromium` quando o Playwright for ligado ao gate), `baseURL` `http://127.0.0.1:4173`, webServer `npm run dev -- --port 4173 --host 127.0.0.1` com `reuseExistingServer: true`, `testDir` `tests/e2e` e worktree `feature/011-status-panel-e2e` criada a partir de `dev`; nenhum gate, baseline, ADR, policy, segredo ou `converge.md` é alterado.
    **Captura**: RED em `evidence.md` passo A36, com comando, saída exata e data anteriores ao GREEN — capturado às `2026-11-29T13:31:13Z` (`5 failed`, `rc=1`) com o arquivo de teste final (teste 5 reforçado); a execução anterior às `2026-11-29T13:29:33Z` usou arquivo de teste pré-final e está superada, não um RED competidor; GREEN e os três comandos `npm --prefix apps/desktop run check/test:unit/test:e2e` registrados no mesmo passo, com saída, código de retorno e data posteriores; sem captura observada, manter `[NV]`.
    **Superfície**: CLI/browser (Playwright/Chromium bundled) · **automatizável?**: sim · **ID**: T014, T018; FR-003, FR-004 · **Estado**: **RED em A36; GREEN em A37; gate verificado** · **Rollback**: reverter o commit do ciclo 011 em `dev`, sem tocar em gates, baselines, ADRs, proteções ou `converge.md` (append-only).

## Plano de capturas

| Captura | Onde registrar | Conteúdo exigido | Estado |
|---|---|---|---|
| Documental/gates já executados (1) | `evidence.md` linha 0; `validate.md` Contexto R1/R3 | `Veredito: go`, contagens 22/8/39/26/3, saída `PASS` dos dois gate scripts e rc=0, com referência a `analyze.md` | `[EV]` (orquestrador) |
| RED do Foundational (2) | `evidence.md` passo 2 | Comando `cargo nextest run ...`, saída exata de falha **antes** da implementação; ausência = `[NV]` | `[NV]` |
| Proptest/`tempfile`/symlink/traversal (2, 4, 6, 8, 12) | `evidence.md` passos 2, 4, 6, 8, 12 | Nomes dos testes, número de casos executados, sementes quando aplicável, paths temporários **não** absolutos na saída publicada | `[NV]` para as crates `proptest`/`tempfile` e o RED; testes inline std-only do passo 4 são `[EV]` em A19, creditados apenas a T011 (#107) |
| ADAPT nos dois contratos (3) | `evidence.md` passo 3; `validate.md` cobertura SC-004 | 20/20 por formato, `--contract fork` e `--contract upstream`, ausência de diff observável; issue #8779 segue `[NV]` | `[NV]` |
| RC loopback/auth e varredura de segredos (5) | `evidence.md` passo 5 | Matriz de bind/auth com 100% loopback, recusa observada, saída do `check_secrets.sh` com zero segredos | `[NV]` para a matriz; varredura de higiene do repositório `[EV]` em A19 (`secrets-hygiene: PASS (scanned 340, 0 findings)`) |
| Painel Svelte/egui e E2E (7) | `evidence.md` passo 7 | Saída Vitest/Playwright, estados 40%/pendente/indisponível, medição de ≤ 5 s e checagem de não bloqueio | `[NV]` |
| Overlays por SO (9, 14) | `evidence.md` passos 9, 14 | 100 cenários por gerenciador, 95/100 emblemas corretos, latência p95, aviso de capacidade; capturas de tela **nomeadas, nunca inventadas** | `[NV]` |
| FUSE/mount e degradação (8) | `evidence.md` passo 8 | Kernel/distribuição/versão do rclone, saída do backoff e dos estados `Unavailable`/`CacheRestarting` | `[NV]` |
| Android SAF (12, 14) | `evidence.md` passos 12, 14 | Resultado do spike RED, instrumentação em emulador/dispositivo, estado SAF × painel, fallback sem provedor | `[NV]` |
| Desempenho e lote 10.000 (13) | `evidence.md` passo 13 | Distribuição de latências, p95, contagem de consultas por ciclo, 3 repetições | `[NV]` |
| Instalação limpa (11) | `evidence.md` passo 11 | Cinco instalações por plataforma, mediana e percentual sem intervenção | `[NV]` |
| Regressão tripla e gates/R4 (15, 16) | `evidence.md` passos 15, 16; `validate.md` Regressão e Bloqueios | Três saídas consecutivas, log integral do `verify.sh`, supply-chain, mapeamento R6 observado; R4 **pendente** até captura | `[NV]` |

## Rollback

1. Se qualquer passo 2–15 falhar, não promover R4, não publicar release, não abrir PR e não marcar tarefa `[x]` com base em inferência; corrigir apenas os paths da feature e repetir o passo com captura real.
2. Se uma captura estiver ausente ou duvidosa, mantê-la `[NV]` e refazer o passo — nunca preencher `evidence.md` com saída presumida, screenshot inventado ou status de gate remoto não observado.
3. Reverter artefatos de teste e configuração local criados para a execução (mounts FUSE, diretórios `tempfile`, endpoint RC, integrações de gerenciador instaladas, emulador/SAF) sem apagar trabalho alheio; nenhuma alteração em gates, CI, CODEOWNERS, proteções, baselines, ADRs, segredos ou `converge.md` (append-only).
4. Este roteiro e `evidence.md`/`validate.md` são os únicos paths escritos nesta wave: se a escrita precisar ser desfeita, remover **somente** esses três arquivos enquanto não mesclados. Depois de mesclado, rollback é novo commit de revert decidido pelo orquestrador — nunca reescrita de histórico alheio `[NV]`.
5. Operações remotas (issues, PR, checks, merge, publicação) dependem de autorização e observação ao vivo; nenhuma é executada por este roteiro e nenhuma é dada como concluída.

## 2026-11-28 — ciclo de adoção MDMV (gate local e CI GitHub Actions)

Escopo desta seção: adoção da governança MDMV neste repositório (gate `verify.sh`, CI GitHub Actions, ADR 0004, `AGENTS.md` e `STATE.md`). Esta seção é **append-only** e não substitui os passos 1–16 acima. Nenhum comando abaixo foi executado para produzi-la; todo resultado permanece **[NV]** até captura real em `evidence.md`.

1. **Gate local — `bash verify.sh`**: executar o gate na raiz do checkout e capturar saída integral, código de retorno e data em `evidence.md`. **Esperado**: todas as etapas do script concluídas sem relaxamento nem fallback silencioso; nenhum gate desabilitado para obter verde. **Estado**: **[NV]** — não executado nesta wave de edição; nenhuma saída foi observada. **Superfície**: CLI/gate local · **automatizável?**: sim · **ID**: T001, T004, T037–T039.
2. **CI remoto — check verde no head do PR**: conferir no GitHub o job `verify` de `.github/workflows/ci.yml` no SHA exato do head do PR com alvo `dev`/`main`, incluindo Python 3.12, toolchain lida de `rust-toolchain.toml`, cargo-nextest, Node 22 com cache npm e `bash verify.sh`. **Esperado**: check verde no head publicado, com log observado; nenhum resultado inferido do gate local. **Estado**: **[NV]** — nenhum check remoto foi observado nesta wave. **Superfície**: GitHub Actions · **automatizável?**: sim (requer observação ao vivo) · **ID**: gate de CI (fora de T001–T039).
3. **ACR (revisão automática de código do MDMV)**: executar/observar a revisão automática sobre o diff da adoção antes de qualquer aprovação de merge. **Esperado**: achados triados e corrigidos em código/artefatos, sem suprimir gate determinístico. **Estado**: **[NV]** — nenhuma ferramenta de ACR está configurada neste satélite até esta data e nenhuma execução foi observada; não presumir aprovação. **Superfície**: revisão automatizada · **automatizável?**: parcial · **ID**: fora de T001–T039.
4. **Merge do PR em `dev`**: somente após os passos 1–3 com captura observada e revisão autorizada; registrar SHA do merge e o check final no head de `dev`. **Esperado**: merge sem auto-merge, sem force-push e sem aprovação simulada; nenhuma proteção de branch alterada. **Estado**: **[NV]** — nenhum PR, aprovação ou merge foi executado ou observado nesta wave. **Superfície**: GitHub/PR · **automatizável?**: parcial (autorização externa) · **ID**: R4/R7 (fora de T001–T039).
5. **Passos de produto (1–16 acima, FR-001–FR-022 e SC-001–SC-008)**: permanecem **[NV]** neste ciclo. **Razão**: a wave é de adoção documental e de CI; não há código de produto implementado, suítes executadas, manifests/lockfiles de produto, mounts FUSE, sessão gráfica de gerenciador de arquivos, emulador/dispositivo Android ou endpoint RC ao vivo observado; o scaffold de `apps/desktop/` não foi validado e nenhuma captura de UI, contrato, segurança ou desempenho foi produzida. Nenhum limiar SC é reivindicado por inferência a partir de contagens documentais, do `Veredito: go` (R1) ou da existência do CI.

## 2026-11-29 — ciclo 002: conformidade ADAPT (append-only)

Escopo: T005, T012 e T013; FR-008, FR-009 e SC-004. Esta seção não substitui os passos 1–16.

1. **Pré-condição R6**: converter `T001`–`T039` em issues antes de `implement`. Observado PASS `[EV]` em `evidence.md` A8 e `r6-mapping.md`. Superfície: GitHub · automatizável: sim · ID: R6.
2. **Conformidade nos dois contratos**: `cargo nextest run -E 'test(both_contracts_converge)' --nocapture`, com `status_fork.json` e `status_upstream.json` embutidos. Esperado: `20/20` em cada formato e nenhuma diferença observável. Observado: `CONFORMANCE fork: 20/20 PASS`, `CONFORMANCE upstream: 20/20 PASS`, `CONFORMANCE fork == upstream: 20/20 PASS`. Superfície: CLI/Rust · automatizável: sim · ID: T005, T012, T013 · Estado: PASS `[EV]` em `evidence.md` A10.
3. **Gate local completo**: `bash verify.sh`. Esperado: fmt, clippy pedantic, `cargo nextest`, quatro gates documentais, `svelte-check`, Vitest e varredura de segredos sem relaxamento. Estado: PASS `[EV]` parcial (29 testes após a revisão independente; Playwright/`deny`/`audit` pendentes) em `evidence.md` A3/A11. Superfície: CLI · automatizável: sim · ID: T001, T004, T037–T039.
4. **CI remoto no head do PR**: observar `verify.sh (MDMV satellite gate)` no SHA exato publicado. Estado: `[NV]` até o push. Superfície: GitHub Actions · automatizável: sim · ID: gate de CI.
5. **ACR e merge em `dev`**: revisão independente com achados advisory; mesclar somente com CI verde, roteiro executado e achados críticos resolvidos. Estado: `[NV]` até a execução. Superfície: GitHub/PR · automatizável: parcial · ID: R4/R7 (fora de T001–T039).

Rollback: reverter o merge do ciclo 002 em `dev` ou recriar a branch a partir de `10216a0`; nenhum gate, baseline, ADR ou `converge.md` é alterado para obter verde.

## 2026-11-29 — ciclo 003: invariantes de domínio e degradação (append-only)

Escopo: T006, T008, T009, T015 e T016; passos 6 e 8; FR-001/002/006/014/015/016/019/022 e SC-007 (parcial). Esta seção não substitui os passos 1–16.

1. **Pré-condição de decisão**: candidato A ranqueado em `STATE.md` com `960/3125`, DoD escrita antes da implementação. Superfície: artefato de governança · automatizável: não · ID: fora de T001–T039.
2. **Lote 10.000/200 visíveis**: `cargo nextest run -E 'test(/ten_thousand|two_hundred|repeated_paths/)' --nocapture`. Esperado: 4 consultas de 50, nenhuma por arquivo. Observado: 3 testes aprovados, incluindo deduplicação em 20.000 entradas. Superfície: CLI/Rust · automatizável: sim · ID: T008, T015 · Estado: PASS `[EV]` em `evidence.md` A15.
3. **Degradação e retry via `StatusService::query`**: `cargo nextest run -E 'test(/query_emits|query_maps|query_resets/)' --nocapture`. Esperado: `Unavailable`/`Disconnected`, backoff limitado, reset após sucesso. Observado: 3 testes aprovados. Superfície: CLI/Rust · automatizável: sim · ID: T016, T019 · Estado: PASS `[EV]` simulado em `evidence.md` A15; FUSE real `[NV]`.
4. **Symlink fora do mount e stale/future**: `cargo nextest run -E 'test(/symlink_escaping|absolute_symlink|query_suppresses/)' --nocapture`. Observado: 3 testes aprovados; nenhuma consulta agendada para paths fora do mount; apenas observação atual chega ao `QueryReport`. Superfície: CLI/Rust · automatizável: sim · ID: T009, T015, T016 · Estado: PASS `[EV]` em `evidence.md` A15.
5. **Gate local e CI remoto**: `bash verify.sh` e check do GitHub Actions no head exato do PR. Gate local PASS `[EV]` parcial com 38 testes; CI remoto `[NV]` até o push. Superfície: CLI/GitHub Actions · automatizável: sim · ID: T001/T004.
6. **ACR e merge em `dev`**: revisão independente com achados advisory e mesclagem após verde. Estado: `[NV]` até a execução. Superfície: GitHub/PR · automatizável: parcial · ID: R4/R7 (fora de T001–T039).

Rollback: reverter o merge do ciclo 003 em `dev` ou recriar a branch a partir de `56aea22`; nenhum gate, baseline, ADR ou `converge.md` é alterado para obter verde.

## 2026-11-29 — ciclo 004: persistência segura e limites de path (append-only)

Escopo planejado: T010 (#104), T011 (#107), T028 (#124); passo 4; FR-012/013/014/015. Executado e verificado: testes inline std-only creditados apenas a T011 (#107) (A19); T010 (#104) e T028 (#124) permanecem **parciais `[NV]`** — exigem `path_validator_proptest.rs`, `secure_file_permissions.rs`, `remote_preference_proptest.rs` e `remote_secret_permissions.rs` com `proptest`/`tempfile` e saída RED capturada, não observada. Esta seção não substitui os passos 1–16.

1. **Decisão e DoD**: candidato de persistência ranqueado em `STATE.md` com `720/3125`, DoD escrita antes da implementação. Superfície: artefato de governança · automatizável: não · ID: fora de T001–T039.
2. **Preference-only store**: `cargo nextest run -E 'test(/storage::file_state_store/)' --nocapture`. Esperado: round-trip sem remotes/cache/uploads/credenciais e API pública sem estado operacional. Observado: 3 testes aprovados. Superfície: CLI/Rust · automatizável: sim · ID: T011 (verificado); T028 parcial `[NV]` (faltam `remote_preference_proptest.rs` com `proptest`/`tempfile` e RED capturado) · Estado: PASS `[EV]` em `evidence.md` A19 para T011.
3. **Gravação atômica e permissões**: `cargo nextest run -E 'test(/storage::secure_file/)' --nocapture`. Esperado: `0o600`, diretório `0o700`, rename atômico, sem temporário residual. Observado: 4 testes aprovados com assertivas via `PermissionsExt`. Superfície: CLI/Rust · automatizável: sim · ID: T011 (verificado); T010 parcial `[NV]` (faltam `secure_file_permissions.rs` com `tempfile` e RED capturado) · Estado: PASS `[EV]` em A19 para T011; `stat -c` não executado por limpeza RAII.
4. **Fronteira de path**: `cargo nextest run -E 'test(/storage::path_validator/)' --nocapture`. Esperado: rejeição de `..`, absoluto fora da raiz e symlinks relativos/absolutos escapando. Observado: 5 testes aprovados. Superfície: CLI/Rust · automatizável: sim · ID: T011 (verificado); T010 e T028 parciais `[NV]` (faltam `path_validator_proptest.rs` e `remote_preference_proptest.rs` com `proptest`/`tempfile` e RED capturado) · Estado: PASS `[EV]` em A19 para T011; mount FUSE real `[NV]`.
5. **Gate local e CI remoto**: `bash verify.sh` com 54 testes aprovados; CI `[NV]` até o push. Superfície: CLI/GitHub Actions · automatizável: sim · ID: T001/T004.

Rollback: reverter o merge do ciclo 004 em `dev` ou recriar a branch a partir de `e4edb3a`; nenhum gate, baseline, ADR ou `converge.md` é alterado para obter verde.
