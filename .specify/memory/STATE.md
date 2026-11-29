## 2026-11-29 — ciclo 004 encerrado e promoção escalada

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Merge em `dev`**: PR #140 mesclado às `2026-11-29T01:37:21Z`, merge commit `cb78b99`, com CI `completed / success` no head `a841ee788edf492f7e59f7cc89ffcd5016e88f4c`: https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46211937293/job/141187370046. URL: https://github.com/lfgranja/rclone-desktop-integration/pull/140.
- **Resultado verificado**: 12 testes de storage aprovados e gate local com 54 testes; T011 (#107) verificado, T010 (#104) e T028 (#124) parciais `[NV]` por exigirem EXPECT RED com `proptest`/`tempfile`. ACR corrigiu F1–F5 antes do merge: https://github.com/lfgranja/rclone-desktop-integration/pull/140#issuecomment-7248885485.
- **Promoção**: novo PR `dev → main` aberto para decisão humana; #139 permanece aberto na fila do SWE. Nenhum agente mesclou `main`, executou deploy ou alterou proteção.
- **Permanece `[NV]`**: EXPECT RED, `proptest`/`tempfile`, T010/T028 completos, Windows ACL, FUSE real, overlays/SAF, p95, instalação limpa, regressão tripla, R4, deploy e ratificação da constituição v1.3.0.

## 2026-11-29 — ciclo 004: persistência segura e limites de path (decisão 80/20)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Âncora**: `dev` @ `e4edb3a`; `main` @ `39a9da0`; PR #139 `dev → main` segue **OPEN** e GREEN no head exato — registrado na fila do SWE, sem mesclagem por agente.
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Passo 4 (persistência segura) = `5×4×4×3×3 = 720/3125 = 0,2304`, o maior ainda `[NV]`; RC/auth = 360/3125; painel = 160/3125; supply-chain = 96/3125.
- **DoD**: arquivo de preferências com permissão `0o600` e diretório `.tokens/` com `0o700`, escrita atômica por temp+rename sem `std::fs::write()` direto, round-trip de `Preference` sem remotes/cache/uploads e sem segredo em claro, e rejeição de `..`/symlink fora da raiz configurada com zero consulta de estado. Consumidores nomeados fora dos artefatos do ciclo: `RemoteService`/`RemoteManager.svelte` via `FileStateStore`, `AuthProvider`/`HttpRcClient` via `.tokens/`, e painel/overlays/SAF via `StatusSource`. Comando de prova: `cargo nextest run` com filtro de testes de storage e `stat -c '%a %n'`. Verificado: testes inline std-only creditados apenas a T011 (#107); T010 (#104) e T028 (#124) permanecem **parciais `[NV]`** — exigem `path_validator_proptest.rs`, `secure_file_permissions.rs`, `remote_preference_proptest.rs` e `remote_secret_permissions.rs` com `proptest`/`tempfile` e saída RED capturada antes do GREEN, não observada; nenhuma saída RED foi fabricada. Passo 4 de `evidence.md` coberto apenas para T011; FUSE real, overlays e Windows ACL `[NV]`.
- **Escopo legacy**: o README descreve a árvore Python/GTK preservada em `legacy/python-2026-11-28`. Ícones de estado são representados por FR-001/002/005; download sob demanda é observado, não executado pelo cliente; "liberar espaço" e sincronização seletiva por pasta estão fora de escopo (`plan.md:267`). Nenhum requisito normativo novo é introduzido pelo README.
- **Limites**: `proptest` e `tempfile` como crates permanecem `[NV]`; os testes são std-only e creditados apenas a T011 (#107), não a T010 (#104)/T028 (#124). `EXPECT RED`, Playwright, supply-chain, RC ao vivo, FUSE real, overlays/SAF, p95, R4 e ratificação da constituição seguem `[NV]`.

## 2026-11-29 — ciclo 003 encerrado e promoção escalada

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Merge em `dev`**: PR #138 mesclado às `2026-11-29T01:15:14Z`, merge commit `96f0ccd`, com CI `completed / success` no head exato `d8925724ac832942a7c96ba2f41f7fcdb0652325`: https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46210214997/job/141182026063. URL do PR: https://github.com/lfgranja/rclone-desktop-integration/pull/138.
- **DoD provada**: quatro chamadas `source.query` em 10.000 entradas, nenhuma consulta por arquivo, symlink fora do mount sem consulta, degradação limitada e reset de retry entre lotes; 40 testes no gate local. Registros em `evidence.md` A15/A16 e comentário https://github.com/lfgranja/rclone-desktop-integration/pull/138#issuecomment-7248649455.
- **Promoção**: PR `dev → main` aberto para decisão humana; nenhum agente mesclou `main`, executou deploy, alterou proteção ou concedeu check. Configuração de deploy não observada — `[NV]`.
- **Permanece `[NV]`**: `EXPECT RED`, `proptest`, Playwright, `cargo deny`, `cargo audit`, RC ao vivo, FUSE real, overlays, SAF, p95, instalação limpa, regressão tripla, R4 e ratificação da constituição v1.3.0.

## 2026-11-29 — ciclo 003: invariantes de domínio e degradação (decisão 80/20)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Âncora**: `dev` @ `56aea22`; `main` @ `39a9da0`, promovida por merge humano de PR #137 às `2026-11-29T00:58:18Z` [EV]. Nenhuma PR aberta; worktree limpa.
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Candidato A (invariantes + degradação) = `5×4×4×3×4 = 960/3125 = 0,3072`; painel US1 = 160/3125; supply-chain = 96/3125. Filtro eliminatório passado: comportamento observável e consumidor externo nomeado.
- **DoD**: passo 6 — 10.000 entradas com 200 visíveis, no máximo quatro consultas agrupadas, nenhuma consulta por arquivo, dez estados canônicos, percentual `0..=100`, `stale` explícito e `Unmanaged` imutável. Passo 8 — degradação para `Unavailable`/`Disconnected` com backoff limitado, nenhuma observação antiga apresentada como atual e nenhuma consulta fora do mount. Consumidores: painel Svelte 5, overlays de Explorer/Finder/Nemo/Nautilus/Dolphin e ponte SAF via `StatusSource`. Comando de prova: `cargo nextest run` com relatório capturado nos passos 6 e 8 de `evidence.md`. Fecha os itens de backlog de invariantes e degradação simulada; a matriz FUSE real permanece `[NV]`.
- **Limites**: `EXPECT RED` continua `[NV]`; Playwright, `cargo deny`, `cargo audit`, RC ao vivo, FUSE real, overlays/SAF, p95 de UI e R4 não são promovidos por inferência.

## 2026-11-29 — escalação `dev → main` (ciclo 002)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **PR**: https://github.com/lfgranja/rclone-desktop-integration/pull/137, base `main`, head `dev`. Aberto para decisão humana; nenhum agente mesclou `main`, configurou deploy ou alterou proteção.
- **Check observado**: `verify.sh (MDMV satellite gate)` `completed / success` no head `1e2c82d6de37adb5c125cb401351622e2ce8efef`: https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46208509083/job/141176628286. Check é fato da plataforma; nenhum status foi alterado por agente.
- **ACR de promoção**: https://github.com/lfgranja/rclone-desktop-integration/pull/137#issuecomment-7248417650 — nenhum blocker crítico; cautelas sobre escopo de serviços de domínio com verificação `[NV]` e gate parcial.
- **Decisões do SWE**: promover ou não em `main`; confirmar deploy automático, proteções e aprovadores; decidir verificação adicional dos serviços de domínio, ratificação da constituição v1.3.0 e os passos `[NV]` restantes até R4. Todos os detalhes estão no corpo do PR #137.

## 2026-11-29 — ciclo 002 encerrado (merge em `dev`)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Merge**: PR #136 (ADAPT) mesclado em `dev` às `2026-11-29T00:49:18Z`, merge commit `de5b18f`, com CI `verify.sh (MDMV satellite gate)` observado `completed / success` no head exato `231263afa7e7bc0b24d8723ffa91d5305008595f`: https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46208143605/job/141175476196.
- **DoD provada**: 20/20 casos nos formatos `fork` e `upstream`, nenhuma diferença observável, escolha por configuração externa; gate local com 29 testes aprovados; ACR independente corrigiu F1–F6 antes do merge. Registros em `evidence.md` A10/A11 e comentário https://github.com/lfgranja/rclone-desktop-integration/pull/136#issuecomment-7248360789.
- **Subproduto**: R6 concluído (`#97`–`#135`), fatos de governança e CI sincronizados sem alterar texto de autoridade da constituição v1.3.0.
- **Permanece `[NV]`**: EXPECT RED, Playwright, `cargo deny`, `cargo audit`, live RC, FUSE, overlays, SAF, p95, instalação limpa, regressão tripla e R4. O merge em `dev` não é aprovação de produto nem autoriza deploy.

## 2026-11-29 — ciclo 002: sincronização pós-R6 (estado verificado)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Âncora observada**: branch `dev` @ `10216a0`; `main` @ `bf0c3f9`, promovida por mesclagem humana em `2026-11-29T00:22:52Z` com gate verde `[EV]`; nenhuma PR aberta.
- **Candidato do ciclo (inalterado)**: ADAPT — T005 + T012 + T013 (conformidade nos contratos `status_fork.json` e `status_upstream.json`); `5×4×4×3×3 = 720/3125 = 0,2304`, após filtro eliminatório de consumidor externo e comportamento observável.
- **DoD**: 20/20 casos aprovados nos dois payloads (`paths`/`statuses`, `local`, `upload`, `bytes` e `status`, `percentage`, `vfs/dir-status`), escolha por configuração externa à apresentação e nenhuma diferença observável; consumidores nomeados: painel Svelte 5, overlays de Explorer/Finder/Nemo/Nautilus/Dolphin e ponte SAF Android via `StatusSource`; comando de prova `cargo nextest run run_conformance` alternando os payloads; fecha B02, B05 (passo 3) e B10, parcialmente B12.
- **R6 (portaria imediatamente anterior ao `implement`)**: **PASS `[EV]`** em 2026-11-29 — 39 issues `#97`–`#135` criadas no remoto GitHub por loop POSIX em shell com `gh issue create --repo lfgranja/rclone-desktop-integration`; mapeamento completo `T001..T039` em `.specify/validations/rclone-desktop-integration/r6-mapping.md`, registrado como A8 em `.specify/validations/rclone-desktop-integration/evidence.md`. Nenhum ID externo foi fabricado.
- **Critérios de produto permanecem `[NV]`**: os 16 passos de `.specify/validations/rclone-desktop-integration/evidence.md`, SC-001–SC-008, EXPECT RED, overlays/SAF/FUSE/p95, instalação limpa, regressão tripla e R4 não foram executados nem observados. R6 não implica verde de produto; nenhum `[NV]` foi promovido por inferência.
- **Subproduto documental permitido**: sincronização de fatos em `AGENTS.md`, `STATE.md`, `evidence.md` e `validate.md`. O texto de autoridade permanece intocável: constituição v1.3.0 é rascunho com ratificação humana via PR pendente; mudança exige PR, SemVer, changelog e ratificação, não é subproduto deste ciclo.

## 2026-11-29 — ciclo 002: conformidade ADAPT (decisão 80/20)

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Âncora**: `dev` @ `10216a0`; `main` @ `bf0c3f9`, promovida por mesclagem humana em `2026-11-29T00:22:52Z` com gate verde `[EV]`. `feature.json` aponta para `specs/001-rclone-desktop-integration`; nenhuma PR aberta; nenhuma issue `T###`.
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, escala 1–5, denominador **3125**. Filtro eliminatório aplicado: consumidor externo e comportamento observável obrigatórios.
- **Candidato escolhido**: T005 + T012 + T013 (conformidade ADAPT) — `5×4×4×3×3 = 720/3125 = 0,2304`. T018 empatou na pontuação, mas ADAPT fecha mais itens do backlog e é pré-condição para painel, overlays e SAF.
- **DoD**: 20/20 casos aprovados nos payloads `status_fork.json` (`paths`/`statuses`, `local`, `upload`, `bytes`) e `status_upstream.json` (`status`, `percentage`, `vfs/dir-status`), com escolha por configuração externa à apresentação e nenhuma diferença observável. Consumidor nomeado fora dos artefatos do ciclo: painel Svelte 5, overlays de Explorer/Finder/Nemo/Nautilus/Dolphin e ponte SAF Android via `StatusSource`. Comando de prova: `cargo nextest run run_conformance` alternando os dois payloads, com saída capturada no passo 3 de `evidence.md`. Fecha B02, B05 (passo 3) e B10; parcialmente B12.
- **Pré-condição**: R6 é a portaria imediatamente anterior ao `implement`. Nenhuma issue `T###` existe; a conversão deve ser feita antes de qualquer código e registrada com o mapping exato.
- **Subproduto documental permitido**: sincronizar fatos de `AGENTS.md`, `STATE.md`, `evidence.md` e `release.md` com a promoção observada. A constituição v1.3.0 permanece minuta: mudança de texto de autoridade exige PR, SemVer, changelog e ratificação, não é subproduto deste ciclo.

## 2026-11-28 — adoção do repositório

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Alvo/worktree**: `/home/luis/development/MDMV/projetos/rclone-desktop-integration`; branch de adoção `feature/001-sdd-adoption`; `origin` = `https://github.com/lfgranja/rclone-desktop-integration.git` (GitHub — provedor mantido, sem migração para Forgejo).
- **Base**: `dev` em `bc9995d54fe34170425974e7c9378219000025f2` (`bc9995d`).
- **FONTE_FACTORY (referência, nunca modificada)**: `/tmp/factory-b1deab1`, HEAD `b1deab1`.
- **Backup do legado**: branch `legacy/python-2026-11-28` (aponta para `bc9995d` nesta data), preservando a árvore Python/GTK (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`) e o CI Python original.
- **Gate autoritativo**: `bash verify.sh` no checkout. No GitHub Actions, `.github/workflows/ci.yml` executa `bash verify.sh` em push e pull_request para `dev`/`main`, com `actions/checkout@v4`, `actions/setup-python@v5` (3.12), toolchain lida de `rust-toolchain.toml`, `cargo-nextest` e `actions/setup-node@v4` (Node 22, cache npm). Resultado local nesta wave: **[NV]** — nenhuma execução observada.
- **Constituição**: `.specify/memory/constitution.md` v1.3.0 — rascunho de 28/11/2026 com ratificação humana via PR pendente; base v1.2.0 ratificada em 23/11/2026.
- **Escopo desta adoção**: governança e CI (gate local, workflow GitHub Actions, ADR 0004, fatos de `AGENTS.md`, roadmap append-only), sem implementação de produto. T001–T039 permanecem pendentes; os 16 passos em `.specify/validations/rclone-desktop-integration/evidence.md` permanecem `[NV]`.
- **Exceção egui**: confinada à tarefa de sistema T018 (painel de diagnóstico em `apps/status-bar/`, ADR 0003); não substitui a GUI principal Tauri v2 + Svelte 5 (ADR 0001).
- **Remote [NV]**: checks do GitHub Actions, ACR, aprovação de revisor distinto, PR, merge em `dev`, proteções de branch e publicação não foram executados nem observados ao vivo; nenhum auto-merge foi configurado. Nenhum desses resultados é inferido de execução local ou de contagens documentais.
