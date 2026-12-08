# Convergência: Integração desktop multiplataforma para rclone com overlays e painel de status

**Branch**: `001-rclone-desktop-integration` | **Data inicial**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Evidências locais do ciclo (spec/plan/tasks/checklists, resultados de verificação, decisões e pendências)

> **APPEND-ONLY (obrigatório)**: este registro é somente de acréscimo.
> **Nunca renumerar, apagar, reordenar ou reescrever entradas anteriores.**
> Correções históricas devem ser registradas como uma nova entrada que referencie a entrada anterior.

## Estado Atual

- **Status**: em andamento (ciclo de especificação convergido; implementação não iniciada)
- **Resumo**: Cadeia SDD de especificação concluída em 2026-11-28 — intake e assessments com `Veredito: go` (R1), `spec.md` (22 FRs, 8 SCs), `clarify.md` (3 decisões, R3), checklist de requisitos (26 itens `[x]`) e `plan.md`/`tasks.md` (39 tarefas, DAG acíclico). `analyze.md` registra `APROVADO COM RESSALVAS`; R6 e a implementação seguem pendentes.
- **Pendências abertas**: portaria R6 (`tasks-toissues`) não executada; resposta do @ncw na issue #8779 (`[NV]`); validação/release ainda não escritos (`evidence.md`, gates de implementação e README previstos nas tarefas de verificação e em T039).

## Entradas de Convergência

### [2026-11-28] C001 — Fechamento do ciclo de especificação

- **Tipo**: decisão/evidência
- **Contexto**: Sequência completa do ciclo: `intake.md` e assessments `research.md`/`problem.md`/`concept.md` → `decision.md` com `Veredito: go` (gate R1, contrato do endpoint carregado como risco, não como bloqueio) → `spec.md` (4 user stories P1–P4, 22 FRs, 8 SCs, 9 edge cases, 0 marcadores `NEEDS CLARIFICATION`) → `clarify.md` com três clarificações resolvidas em conformidade com R3 (CL001 modelo canônico com dois adaptadores trocáveis por configuração; CL002 preferências locais `0o600` e estado operacional no rclone, Postgres fora do cliente; CL003 Android via provedor de documentos do sistema, sem mount nativo) → `checklists/requirements.md` (26 itens `[x]`, 0 `[ ]`) → `plan.md` (ADAPT de contrato, Aroeira, 5 portas, 5 entidades, segurança RC em loopback, TDD obrigatório) → `tasks.md` (T001–T039 em 7 phases, matriz de cobertura FR/SC e nota R6) → `analyze.md` (12 verificações `[x]`, decisão `APROVADO COM RESSALVAS`).
- **Decisão/Registro**: Registrar o fechamento do ciclo de especificação da feature `001-rclone-desktop-integration` com a cadeia de artefatos completa, rastreável e consistente, e declarar a feature pronta para a portaria R6 (`tasks-toissues`) e, em seguida, para `/speckit.implement`. O contrato do endpoint permanece ADAPT — dois adaptadores selecionáveis por configuração externa à apresentação — como risco carregado, não como contrato final; nenhuma pré-condição de início foi introduzida.
- **Evidência local**:
  - `[EV]` `check_task_id_uniqueness.py --root <alvo> --baseline <baseline vazio>` → `PASS (tasks_files=1 duplicates=0 baselined=0)`, rc=0.
  - `[EV]` `check_work_order_dag.py --root <alvo> <tasks.md abs>` → `PASS (files=1 tasks=39 edges=61 cycles=0)`, rc=0.
  - `[EV]` `spec.md`: 22 FRs (FR-001–FR-022), 8 SCs (SC-001–SC-008), 4 user stories, 9 edge cases, 0 marcadores `NEEDS CLARIFICATION`.
  - `[EV]` `clarify.md`: 3 clarificações resolvidas (CL001–CL003), 0 em aberto (R3).
  - `[EV]` `checklists/requirements.md`: 26 itens `[x]`, 0 itens `[ ]`.
  - `[EV]` `.specify/assessments/rclone-desktop-integration/decision.md`: `Veredito: go` (R1).
  - `[EV]` `analyze.md`: ANL001–ANL012 verificados, 4 achados (3 riscos carregados aceitos e 1 ressalva documental LOW), decisão `APROVADO COM RESSALVAS`.
  - `[NV]` Contrato final de `vfs/file-status` pendente da resposta do @ncw em https://github.com/rclone/rclone/issues/8779; tratado como ADAPT em `plan.md`/`tasks.md`, não como contrato final.
  - `[EV]` Leitura local de todos os artefatos de entrada; nenhum gate, build, lint, teste, formatação ou operação de git executada nesta wave.
- **Impacto**: Feature pronta para R6 (`tasks-toissues`: T001–T039 devem virar issues rastreáveis sem IDs fabricados) e para a implementação subsequente. Nesta wave, apenas `analyze.md` e `converge.md` foram escritos; `spec.md`, `plan.md`, `tasks.md`, `clarify.md`, checklist, assessments e ADRs permanecem inalterados; nenhuma issue foi criada, rotulada, vinculada ou fechada e nenhum código-fonte foi tocado. Os riscos carregados (contrato do endpoint, FUSE/VFS e SAF Android) seguem mitigados por adaptadores, degradação e testes, sem bloquear a prontidão.
- **Pendências**: R6 não executado (T001–T039 ainda sem issues vinculadas); resposta do @ncw sobre `status`/`percentage` e `vfs/dir-status` (`[NV]`); validação/release ainda não escritos — matriz de versões do rclone/distribuições, spikes SAF (T033/T034), gates de implementação, `.specify/validations/rclone-desktop-integration/evidence.md` e README (T039).

### [2026-12-01] C002 — auto-refresh do painel (FR-003/FR-004; ciclo 027)

- **Tipo**: implementação/evidência.
- **Contexto**: o painel Svelte só atualizava por clique, deixando FR-003 (≤ 5 s p95) sem implementação. O ciclo 027 fecha esse gap sem alterar o contrato de status nem o backend: o store inicia polling de 2 s, faz uma consulta imediata, compartilha uma única promise em voo (single-flight) entre poll e refresh manual, mantém os polls silenciosos para não piscar o banner, para no cleanup do componente e preserva o botão manual. A mudança fica em `apps/desktop/src/lib/stores/status.svelte.ts` e `App.svelte`, com testes em `src/lib/stores/tests/status_store.spec.ts` e e2e em `tests/e2e/status_panel.spec.ts`.
- **Correção de C001 (append-only)**: R6 foi executado (`PASS [EV]`, 39 issues `#97`–`#135`) e a implementação está em curso; `converge`/`validate`/`release` devem ser lidos com esta entrada, não apenas com C001.
- **Evidência `[EV]`**: `svelte-check` 0 erros; Vitest 5 arquivos/15 testes; Playwright 6/6 (novo teste atualiza sem clique); componentes do gate local (fmt, clippy, nextest 144/144, deny, audit, 4 gates SDD, secrets 419/0) PASS; **CI `verify.sh` PASS** no head `5a7b084` (run https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46782411194, 4m32s). O wrapper local não concluiu porque outro projeto ocupa a porta 4173. Detalhes em `.specify/validations/panel-auto-refresh/evidence.md`.
- **Impacto**: P1 continua parcial — falta descoberta de entradas visíveis e integração real com `rclone rcd`; T018 não é marcado (política B9). R4/R7/deploy seguem `[NV]`.
- **Pendências**: descoberta de paths visíveis, teste com RC real, overlays, SAF, R4/R7.

### [2026-12-04] C003 — remoção de remote pela GUI (FR-010; ciclo 036)

- **Tipo**: implementação/evidência.
- **Contexto**: `RcClient::remove_remote`, `RemoteService::remove` e `/config/delete` já existiam no adaptador, mas nenhum command/UI os alcançava. O ciclo 036 expôs `remove_remote` no Tauri, `removeRemote()` no frontend, `remove()` no store (guarda de revisão e `removalError`) e um botão confirmado por remote no `RemoteManager`.
- **Decisão/Registro**: registrar a fatia de remoção de FR-010 (T030 parcial) entregue; criar, editar, conectar e desconectar permanecem pendentes.
- **Evidência `[EV]`**: workspace 167/167; Tauri 23/23 (9 suítes); `svelte-check` 246/0/0; Vitest 63/63; Playwright 29/29; sonda real `/config/delete` com `rclone v1.75.2` em config `/tmp`; CI run 47411687521 SUCCESS; ACR em duas rodadas (2 medium + 4 low fechados). PR #215. Detalhe em `.specify/validations/remote-removal/evidence.md`.
- **Impacto**: a mutação de remoção passa a existir no produto; apenas o nome do remote cruza o IPC. `main`/deploy seguem `[NV]`.
- **Pendências**: criar/editar/conectar/desconectar (FR-010), reconexão (FR-018), R4/R7, release e deploy.

### [2026-12-04] C004 — criação de remote pela GUI (FR-010; ciclo 037)

- **Tipo**: implementação/evidência.
- **Contexto**: `RemoteService::add`, `RcClient::add_remote` e `/config/create` já existiam, mas nenhum command/UI os alcançava. O ciclo 037 expôs `create_remote` no Tauri, `createRemote()` no frontend, `create()` no store e um formulário nome/tipo/parâmetros no `RemoteManager`.
- **Decisão/Registro**: registrar a fatia de criação de FR-010 (T030 parcial) entregue; editar, conectar e desconectar permanecem pendentes.
- **Evidência `[EV]`**: workspace 167/167; Tauri 28/28 (10 suítes); `svelte-check` 246/0/0; Vitest 70/70; Playwright 31/31; sonda real `/config/create` com `rclone v1.75.2` em config `/tmp`; CI run 47448788324 SUCCESS; ACR em duas rodadas (ordem de redação e teste de regressão corrigidos). PR #219; reconciliação #220. Detalhe em `.specify/validations/create-remote/evidence.md`.
- **Impacto**: criação de remote passa a existir no produto; parâmetros podem conter credenciais, mas nunca são logados, ecoados nem persistidos. `main`/deploy seguem `[NV]`.
- **Pendências**: editar/conectar/desconectar (FR-010), reconexão (FR-018), R4/R7, release e deploy.

### [2026-12-04] C005 — edição de parâmetros de remote pela GUI (FR-010; ciclo 038)

- **Tipo**: implementação/evidência.
- **Contexto**: `RemoteService::update` exigia um `RemoteConfig` completo (incluindo provider), mas `/config/update` só precisa de nome e parâmetros. O ciclo 038 adicionou `update_remote_parameters` à porta, expôs `update_remote` no Tauri, `updateRemote()` no frontend, `update()` no store e um editor inline por remote no `RemoteManager`.
- **Decisão/Registro**: registrar a fatia de edição de FR-010 (T030 parcial) entregue; conectar e desconectar permanecem pendentes. Parâmetros atuais não são exibidos (podem conter segredos).
- **Evidência `[EV]`**: workspace 167/167; Tauri 33/33 (11 suítes); `svelte-check` 246/0/0; Vitest 74/74; Playwright 33/33; sonda real `/config/update` com `rclone v1.75.2` em config `/tmp`; CI run 47456412261 SUCCESS; ACR `EditReviewer` `correct`. PR #223; reconciliação pós-222. Detalhe em `.specify/validations/edit-remote/evidence.md`.
- **Impacto**: edição de parâmetros passa a existir no produto; valores são opacos e nunca exibidos, logados, ecoados ou persistidos pelo app. `main`/deploy seguem `[NV]`.
- **Pendências**: conectar/desconectar (FR-010), reconexão (FR-018), R4/R7, release e deploy.

### [2026-12-05] C006 — integração permanente com rclone rcd real (P1/FR-011/FR-018; ciclo 043)

- **Tipo**: implementação/evidência.
- **Contexto**: o adaptador `HttpRcClient` era provado só contra servidores falsos em loopback e fixtures; as sondas contra o binário real eram scripts manuais não versionados como teste. Faltava o teste de integração permanente com `rclone rcd` real (gap P1 do ROADMAP).
- **Decisão/Registro**: novo `libs/infra/tests/real_rcd_integration.rs` com 3 testes `#[ignore]` (fora do gate rápido) que sobem o `rclone rcd` real autenticado em config temporária e exercitam o cliente de produto: CRUD de remote (`create/list/update/list_mounts/remove`), senha errada → `Unauthorized` sem segredo no erro, e disconnect → erro sem segredo → restart → remote persiste (fatia FR-018 no transporte). CI ganha step limitado que instala `rclone` e roda os ignorados.
- **Evidência `[EV]`**: `cargo test --test real_rcd_integration -- --ignored` 3/3 com `rclone v1.75.2`; binário ausente falha explicitamente; suíte padrão inalterada (workspace 167/167, 3 skipped); clippy `-D warnings` limpo. RED/GREEN e CI no head do PR em `.specify/validations/real-rcd-integration/evidence.md`.
- **Impacto**: regressão de protocolo contra o daemon real passa a ser detectável no CI; pós-ciclo-038, conecta/desconecta já estavam entregues (PR #232) — este registro apenas sincroniza o converge com o `STATE.md`. `main`/deploy seguem decisão humana.
- **Pendências**: consulta real ponta a ponta no app Tauri, mount FUSE real, p95 com RC real, R4/R7, release e deploy.

### [2026-12-05] C007 — descoberta automática de entradas visíveis (FR-001/FR-003; ciclo 044)

- **Tipo**: implementação/evidência.
- **Contexto**: sem `?paths=`, o painel abria vazio e o usuário precisava digitar cada path no `PathManager` antes de ver qualquer estado (gap "descoberta automática das entradas visíveis", ROADMAP M1/P1).
- **Decisão/Registro**: novo comando Tauri `discover_paths` (triplo registro: handler, `build.rs`, capabilities) que lista nomes top-level do mount root configurado (ordenado, cap 200, root ausente → vazio, nunca erro); cliente TS `discoverPaths` valida o payload; `App.svelte` chama uma única vez na montagem somente fora do mock e sem `initialPaths`, populando store+URL pelo contrato existente. Explícito sempre vence; mock nunca chama IPC; falha de descoberta mantém o editor manual como fallback.
- **Evidência `[EV]`**: testes unitários Rust de ordenação/cap/root-ausente; crate Tauri 51/51 com clippy limpo; Vitest 82/82 (2 novos); `svelte-check` 0/0; Playwright 37/37 (mock inalterado); workspace 167/167. Detalhe em `.specify/validations/discover-visible-paths/evidence.md`.
- **Impacto**: primeira abertura do app já monitora o conteúdo do mount; paths fora do mount continuam `Unmanaged` pelo classificador (descoberta lê só nomes, nunca estado).
- **Pendências**: consulta real ponta a ponta no app Tauri (janela real), p95 com RC real, mount FUSE real, R4/R7, release e deploy.

### [2026-12-05] C008 — smoke permanente da janela Tauri real com rcd real (P1; ciclo 045)

- **Tipo**: implementação/evidência (infra de verificação; zero código de produto).
- **Contexto**: a janela Tauri/WebKitGTK real nunca havia sido executada — todo o painel era provado em navegador mock/Vite e o transporte contra servidores falsos ou sondas manuais não versionadas. Faltavam os itens "janela Tauri real verificada" e "consulta real ponta a ponta no app" do P1.
- **Decisão/Registro**: `scripts/ci/tauri_real_smoke.sh` versionado sobe `rclone rcd` real autenticado (credencial efêmera gerada em processo, arquivo `0600`), Vite dev na porta do `devUrl`, e o binário debug Tauri sob Xvfb com flags de software rendering do WebKitGTK; prova app vivo + screenshot 1280×800 com tamanho/estatística de brilho dentro da faixa, salva o PNG para artefato. CI ganha steps limitados (apt rclone/xvfb/imagemagick, script, upload-artifact do screenshot). Binário ausente falha explicitamente — nunca skip silencioso.
- **Evidência `[EV]`**: corrida completa local PASS (`screenshot rendered (1280x800, 108994B, mean=4869)`); inspeção visual do screenshot confirma o painel com as 3 entradas descobertas via IPC e degradação `Unavailable` honesta contra o daemon upstream real (shape fork → 404). CI no head do PR em `.specify/validations/tauri-real-smoke/evidence.md`.
- **Impacto**: regressão de janela/IPC/transporte real passa a ser detectável no CI; continua `[NV]` estado fork contra daemon real, mount FUSE e p95.
- **Pendências**: p95 com RC real, mount FUSE real, overlays (P2), Android (P4), R4/R7, release e deploy.

### [2026-12-06] C010 — instalação limpa cronometrada + correção do embedding release (SC-005; ciclo 047)

- **Tipo**: correção/evidência — bug real encontrado por sonda: binário release e `.deb` exibiam `asset not found: index.html` porque o `adapter-auto` não emite o shell SPA em `frontendDist` (o debug mascarava via `devUrl`).
- **Decisão/Registro**: `@sveltejs/adapter-static@^3` com `fallback: 'index.html'` emitindo direto em `dist/`; removido o truque de copiar `.svelte-kit/output/client` (que produzia `dist` sem `index.html`) do smoke e do step de bundle; bundle da CI vira **release**; novo `scripts/ci/clean_install_probe.sh` instala o `.deb` em container Ubuntu 24.04 descartável, cronometra instalação→primeiro render contra o orçamento SC-005 de 600s e captura o screenshot do binário instalado.
- **Evidência `[EV]`**: primeira corrida local `INSTALL_SECONDS=271`, `TOTAL_SECONDS=277`, screenshot inspecionado visualmente (painel completo do binário instalado, sem Vite). Mediana SC-005 segue `[NV]` até repetições. Detalhe em `.specify/validations/clean-install/evidence.md`.
- **Pendências**: mediana SC-005, p95 com RC real, mount FUSE real, overlays (P2), Android (P4), R4/R7, anexar bundle à release publicada, deploy.

### [2026-12-06] C014 — prova de lote/latência no fio HTTP (SC-001/SC-007; ciclo 051)

- **Tipo**: implementação/evidência (teste hermético novo; zero código de produto).
- **Contexto**: a regra ≤50/lote e ≤4/ciclo era provada só no domínio contra fonte fake em memória; nada contava as requisições HTTP reais que o `HttpRcClient` emite.
- **Decisão/Registro**: `libs/infra/tests/wire_batching_probe.rs` com servidor TCP fake contador que ecoa statuses fork apenas para os paths pedidos: 10.000 paths ⇒ exatamente 4 requisições e 200 apresentados; 100 paths × 3 repetições ⇒ 2 requisições/ciclo, ~11ms/ciclo. Testes comuns (não ignorados) — entram no gate padrão.
- **Evidência `[EV]`**: saídas impressas das durações/contagens em `.specify/validations/wire-batching/evidence.md`; latência é piso de loopback fake — p95 com VFS real segue `[NV]`.
- **Pendências**: p95 real (SC-001/SC-007), daemon fork real, mount FUSE, overlays (P2), Android (P4), decisão R4 do SWE, R7/deploy.

### [2026-12-06] C015 — prova formal de latência mudança→painel (SC-001; ciclo 052)

- **Tipo**: implementação/evidência (infra de verificação; zero código de produto).
- **Contexto**: o SC-001 formal (≤5s p95) só tinha evidência indireta (polling de 2s + testes de store); nada cronometrava uma mudança de estado de ponta a ponta até a tela.
- **Decisão/Registro**: `scripts/ci/latency_probe.sh` — fake fork flipável por arquivo de controle, app real sob Xvfb/Vite, polling por screenshot+OCR do crop do painel; 3 flips local→remoto cronometradas contra o orçamento de 5s, com screenshot final como artefato na CI.
- **Evidência `[EV]`**: corrida local completa PASS — transições refletidas em 2,76s/3,17s/3,19s (execução anterior com OCR full-frame mediu 5,40s e falhou honestamente; a correção foi na medição — crop nativo + cadência 0,25s — não no orçamento). Detalhe em `.specify/validations/latency-probe/evidence.md`.
- **Pendências**: p95 com VFS/daemon reais e distribuição maior (SC-001 formal), parte overlay (P2), fork real/FUSE, Android (P4), decisão R4 do SWE, R7/deploy.

### [2026-12-06] C013 — descoberta um nível dentro dos subdiretórios (FR-001; ciclo 050)

- **Tipo**: implementação/evidência.
- **Contexto**: a descoberta do ciclo 044 era só top-level — arquivos dentro dos subdiretórios do mount não eram monitorados por padrão.
- **Decisão/Registro**: `discover_entries` inclui as entradas de profundidade 1 dos diretórios top-level (sem seguir symlinks de diretório), com os mesmos filtros de nome do ciclo 044, ordenação global por path e o mesmo cap total (200). Profundidade 2+ continua exigindo path manual.
- **Evidência `[EV]`**: testes unitários (inclui/exclui profundidade, cap, inválidos); crate Tauri 51/51 com clippy limpo; smoke da janela real PASS com screenshot mostrando `subdir/gamma.txt` descoberto via IPC (4 monitorados). Detalhe em `.specify/validations/discover-depth/evidence.md`.
- **Pendências**: decisão R4 do SWE; mediana SC-005 multi-plataforma; p95/fork/FUSE reais; overlays (P2), Android (P4); R7/deploy.

### [2026-12-06] C011 — matriz SC-001–SC-008 consolidada para decisão R4 (validação; ciclo 048)

- **Tipo**: evidência/consolidação (zero código de produto, zero auto-aprovação).
- **Contexto**: o `validate.md` da feature 001 era um retrato da wave de especificação (2026-11-28) com a tabela de verificações planejadas; seis ciclos de evidência real depois (integração `rcd` real, descoberta, janela real, bundle, instalação limpa), o artefato não refletia o estado observado.
- **Decisão/Registro**: seção append-only no `validate.md` com a matriz por SC (melhor evidência, status honesto, comando que converteria `[NV]` em `[EV]`), mantendo no cabeçalho o status *R4 pendente* — a aprovação continua ato do SWE sobre a matriz apresentada.
- **Evidência `[EV]`**: suítes frescas no head (workspace 167/167+3 skipped; Tauri 51/51); cada linha da matriz aponta para validação/run existente dos ciclos 023–047. Detalhe em `.specify/validations/r4-matrix/evidence.md`.
- **Pendências**: decisão R4 do SWE; mediana SC-005; P2/P4; p95/fork/FUSE reais; R7/deploy.

### [2026-12-05] C009 — bundle instalável deb (M6; ciclo 046)

- **Tipo**: implementação/evidência (config de bundle + CI; zero código de produto).
- **Contexto**: `bundle.active = false` — o produto não tinha artefato instalável algum; o gap "bundle/instalador" constava em ROADMAP M6 e `OBJETIVO.md` §9.
- **Decisão/Registro**: `bundle.active=true` no `tauri.conf.json`; CI constrói o `.deb` (debug, limitado a 20 min) materializando `frontendDist` do output do adapter-auto (mesma técnica do smoke do ciclo 045) e sobe o `.deb` como artefato do run. `release.yml` fica intocado: anexar o bundle à GitHub Release publicada segue decisão humana.
- **Evidência `[EV]`**: build local produziu `rclone-desktop-integration_0.0.1-alpha_amd64.deb` (5.70 MiB); `dpkg-deb -I/-c` confirma pacote/binário/ícone/depends. CI no head do PR em `.specify/validations/deb-bundle/evidence.md`.
- **Impacto**: instalador Debian existe e é provado a cada PR; instalação limpa medida (SC-005) e bundle release assinado seguem pendentes.
- **Pendências**: SC-005 (instalação limpa ≤10 min), R4/R7, p95, FUSE, overlays, Android, deploy.

### [2026-12-06] C012 — mediana SC-005 (perna Ubuntu) a partir das amostras da CI (ciclo 049)

- **Tipo**: evidência/consolidação (zero código; o probe permanente do ciclo 047 já produz a série a cada `verify.sh`).
- **Contexto**: a matriz do ciclo 048 deixou o SC-005 como `PARCIAL` com mediana `[NV]` por falta de repetições contadas; bastava colher os logs dos runs já executados.
- **Decisão/Registro**: 8 amostras Ubuntu 24.04 extraídas dos logs dos runs 47590670867…47600955095 (totais 47–136s) → mediana **56,5s**, máximo 136s, 8/8 sem intervenção. Perna Ubuntu do SC-005 registrada como atendida no `validate.md`; demais plataformas seguem `[NV]`. R4 continua pendente do SWE.
- **Evidência `[EV]`**: tabela run-a-run e cálculo em `.specify/validations/sc005-median/evidence.md`; cada `verify.sh` futuro adiciona uma amostra.
- **Pendências**: mediana nas demais plataformas, decisão R4 do SWE, p95/fork/FUSE reais, overlays (P2), Android (P4), R7/deploy.

### [2026-12-06] C016 — metadados e ícone reais do pacote deb (M6; ciclo 053)

- **Tipo**: implementação/evidência (config de bundle + assets; zero código).
- **Contexto**: `icons/icon.png` era um placeholder 1×1 de 70B do scaffold — o `.deb` instalava ícone invisível e `Description: (none)` (apontado pela ACR do ciclo 046, confirmado por `dpkg-deb`).
- **Decisão/Registro**: fonte 1024×1024 desenhada programaticamente (anel ciano sobre fundo escuro + "VFS") rodada por `tauri icon` para o conjunto padrão em `src-tauri/icons` (sem `android/`/`ios/`, target é só deb); conf ganha lista de ícones padrão, `category: Utility`, `shortDescription` e `longDescription`.
- **Evidência `[EV]`**: `.deb` reconstruído exibe Description preenchida e ícones hicolor 32/128/256@2 via `dpkg-deb -I/-c`; inspeção visual do `icon.png` (512×512) confirma desenho limpo. Detalhe em `.specify/validations/bundle-metadata/evidence.md`.
- **Pendências**: bundle release anexado à release publicada (decisão humana), instalação limpa na máquina do usuário final, decisão R4 do SWE, mediana SC-005 nas demais plataformas, p95/fork/FUSE reais, overlays (P2), Android (P4), R7/deploy.

### [2026-12-06] C017 — projeção efêmera de overlay + ADR 0005 (substrato do spike; ciclo 054)

- **Tipo**: implementação (infra/Tauri) + governança (ADR); zero mudança de domínio/contrato.
- **Contexto**: o assess herdado (PR #274) aprovou apenas o spike Dolphin condicionado, cujo substrato é uma projeção derivada publicada pelo app; sem ADR, o arquivo derivado colidiria com a leitura literal da constituição VII/ADR 0002.
- **Decisão/Registro**: ADR 0005 aceita a projeção efêmera (memória + arquivo runtime `0600` atômico, TTL 5 s renovado por snapshot completo, evicção de ausentes, sem segredo, fora do `Preference`/mount). `OverlayProjectionPublisher` em `libs/infra/src/overlays/projection.rs` mapeia os 9 `BadgeKind` para 6 famílias visuais, agrega pastas por precedência e publica do mesmo ciclo de status; o `AppState` publica best-effort após cada query quando há `XDG_RUNTIME_DIR` (sem caminho de erro novo no IPC). Probe versionado `scripts/ci/dolphin_overlay_probe.sh` classifica o packaging nesta máquina.
- **Evidência `[EV]`**: `cargo nextest run -p rclone-infra` 80 passed (incl. mapeamento total, proptest de agregação, evicção/TTL, `0600`/segredo/oráculo); clippy pedantic limpo em infra; probe local: Dolphin 26.08.3, baseline `mountedisooverlay.so`, headers dev **ausentes** ⇒ packaging `[NV]` (sem sudo sem senha; pacotes `dnf` existem). CI no head do PR em `.specify/validations/overlay-projection/evidence.md`.
- **Impacto**: FR-005 ganha o substrato de projeção (metade “publisher”); nenhum shell exibe emblema ainda — `COMPILED_OVERLAY_ADAPTERS` segue vazio e o FR-007 honesto. T026 não é marcado.
- **Pendências**: plugin Dolphin compilado/carregado (headers `[NV]`), shims GNOME, decisão R4 do SWE, p95/fork/FUSE reais, Android (P4), R7/deploy.

### [2026-12-06] C018 — spike Dolphin: plugin KOverlayIconPlugin sobre a projeção (P2; ciclo 055)

- **Tipo**: implementação/experimento (shell Linux; zero mudança em domínio/contrato Rust).
- **Contexto**: o assess (C-prev) aprovou apenas o spike Dolphin, cujo substrato (projeção efêmera) foi entregue no ciclo 054. Faltava provar o mecanismo real no shell: instalação por usuário, coexistência e custo O(1) por pintura.
- **Decisão/Registro**: plugin Qt6/C++ `KOverlayIconPlugin` (namespace `kf6/overlayicon`) que lê a projeção do ADR 0005 com `QFileSystemWatcher` + cache em memória; `getOverlays` só faz lookup de hash + checagem de TTL; ícones hicolor próprios; oráculo `probe/plugin_probe.cpp` (mapeamento por path, TTL, bench). Headers dev obtidos **sem root** por `dnf download --resolve` + extração em prefixo local.
- **Evidência `[EV]`**: oráculo 6/6 PASS (5 paths do cenário + fora do mount); projeção vencida ⇒ todos NOP, restaurada ⇒ PASS; `--bench` 100k chamadas = 0,24 µs (5 entradas) e 0,26 µs (10.004 entradas); capturas com/sem plugin: cores dos badges 0 → 164/134/144 (somente com plugin); coexistência com `mountedisooverlay.so`; Fedora 44 exige `QT_PLUGIN_PATH` para o diretório de usuário. Detalhe em `.specify/validations/dolphin-overlay-spike/evidence.md`.
- **Impacto**: metade shell do FR-005 ganha um mecanismo funcional com custo constante; `COMPILED_OVERLAY_ADAPTERS` segue vazio (o plugin não é instalado/empacotado pelo app) e o FR-007 continua honesto.
- **Pendências**: instalação per-user sem env em outra(s) distro(s) `[NV]`; latência p95 ≤5 s `[NV]`; coexistência com `dolphin-plugins` reais; T026 não marcado; R4/deploy seguem com o SWE.

### [2026-12-07] C019 — invalidação na desconexão e refresh na reconexão (FR-018; ciclo 056)

- **Tipo**: implementação/evidência (Tauri + Svelte; sem novo estado persistido).
- **Contexto**: desconectar um remote atualizava apenas a lista de remotes; os estados do painel sob o mount point podiam permanecer na tela como se fossem vigentes (violação do FR-018: “MUST NOT apresentar estados anteriores como vigentes”), e a reconexão dependia do próximo poll.
- **Decisão/Registro**: `unmount_remote` passa a retornar o mount point desmontado; o remotes store ganha hooks injetados (`onDisconnected`/`onConnected`) para não acoplar ao status store; o status store ganha `invalidateUnder(prefix)` (marca `Disconnected` só sob o prefixo, remove percentual, incrementa revisão e descarta consulta em voo anterior). `App.svelte` liga os hooks: invalidação na desconexão e refresh imediato na reconexão.
- **Evidência `[EV]`**: Vitest focado 47/47 (invalidação por prefixo exato `demo`×`demo2`, drop de consulta em voo, hooks notify/no-notify); Playwright `remote_lifecycle.spec.ts` 1/1 (desconectar → `Disconnected`, reconectar → novo estado sem esperar poll); `svelte-check` 0/0; crate Tauri coberto pelo CI do ALVO no head do PR (o `verify` da raiz não o inclui). Detalhe em `.specify/validations/reconnect-flow/evidence.md`.
- **Impacto**: FR-018 ganha comportamento observável no painel; T031/T032 parcialmente cobertos (não marcados, política B9). Nenhuma preferência nova é persistida.
- **Pendências**: prova contra daemon fork/VFS reais (`[NV]`); R4/deploy com o SWE.

### [2026-12-07] C020 — detecção real de capacidade de overlay (FR-007/T026; ciclo 057)

- **Tipo**: implementação/evidência (infra + Tauri; sem novo estado persistido).
- **Contexto**: com o plugin Dolphin instalado, o painel continuava anunciando “overlay indisponível” porque `COMPILED_OVERLAY_ADAPTERS` era o único insumo — o aviso do FR-007 podia ser falso em instalações com integração presente. Faltava a “detecção real de capacidade” do T026.
- **Decisão/Registro**: `libs/infra/src/overlays/capability.rs` detecta somente o que existe no disco (plugin `<qt dir>/kf6/overlayicon/rcloneoverlay.so`), agrega dirs de `QT_PLUGIN_PATH`, `~/.local/share/qt6/plugins` e caminhos usuais de sistema; `overlay_support` combina adaptadores compilados + detectados. `percentage` permanece falso (ícone não carrega número). Sem mecanismo instalado, o aviso FR-007 continua.
- **Evidência `[EV]`**: testes unitários do detector (presente/ausente/nome estranho/diretório em vez de arquivo/lista vazia) e da agregação no comando; root workspace verde; clippy pedantic limpo na infra; suíte do crate Tauri pelo CI do ALVO, com `overlay_support_command` hermético reexecutado neste host (plugin instalado): 5/5. Detalhe em `.specify/validations/overlay-capability/evidence.md`.
- **Impacto**: T026 tem detecção real; o painel passa a refletir a instalação em vez do registro vazio. T026 não marcado (política B9); a extensão em si segue não empacotada pelo app.
- **Pendências**: pacote/instalação do plugin pelo app; shims GNOME; R4/deploy.

### [2026-12-07] C021 — instalação/remoção per-user da integração Dolphin (T026; ciclo 058)

- **Tipo**: implementação/evidência (infra + Tauri; sem novo estado persistido).
- **Contexto**: o assess `overlay-setup-ux` decidiu a lista de integrações opt-in com payload embarcado e instalação por usuário; faltava o núcleo executável que efetivamente copia/remove os arquivos e expõe isso por IPC.
- **Decisão/Registro**: `libs/infra/src/overlays/setup.rs` instala atomicamente (tmp+rename) só os nossos arquivos em `~/.local/share/qt6/plugins/kf6/overlayicon` (plugin `0755`) e `~/.local/share/icons/hicolor/scalable/apps` (ícones `0644`), rejeita payload incompleto ou ícone de nome desconhecido, e remove exatamente os nomes conhecidos preservando arquivos estranhos. Comandos Tauri `install_dolphin_overlay`/`remove_dolphin_overlay` (payload por `RCLONE_OVERLAY_PAYLOAD_DIR`, home por `HOME`; erros fixos sem path/segredo), registrados nos três pontos. UI da tela fica para o próximo ciclo.
- **Evidência `[EV]`**: `rclone-infra` 90 passed/3 skipped + clippy limpo; `overlay_setup_command` 2/2 (round-trip e fail-closed). Detalhe em `.specify/validations/overlay-setup-core/evidence.md`.
- **Impacto**: o app passa a poder instalar/remover a extensão por usuário sem root (primeira fatia do assess); nenhuma preferência nova; sem elevação.
- **Pendências**: tela de integrações no frontend; payload embarcado no bundle; advertência de `QT_PLUGIN_PATH`; R4/deploy.

### [2026-12-07] C022 — tela de integrações no painel (T026; ciclo 059)

- **Tipo**: implementação/evidência (frontend Svelte 5; sem novo estado persistido).
- **Contexto**: o assess `overlay-setup-ux` decidiu lista inline opt-in e o ciclo 058 expôs `install_dolphin_overlay`/`remove_dolphin_overlay`; faltava a superfície onde a pessoa vê e escolhe.
- **Decisão/Registro**: `OverlaySetup.svelte` mostra a linha Dolphin com estado (“Ativa”/“Não ativada”) e ação Ativar/Desativar; `overlay_setup.svelte.ts` mantém `busy`/`error`/`message` e um hook `onChanged` que re-lê o suporte (aviso FR-007 acompanha); `api/overlay_setup.ts` valida os payloads da ponte; o e2e mocka a ponte e captura a tela. A seção vive no aside do painel.
- **Evidência `[EV]`**: `svelte-check` 0/0; Vitest 8/8 (store + API); Playwright `overlay_setup.spec.ts` 2/2 com screenshot; CI `verify.sh` SUCCESS no head do PR. Detalhe em `.specify/validations/overlay-setup-ui/evidence.md`.
- **Impacto**: primeira fatia do assess no frontend (ativação/desativação visível), mantendo o estado por item no disco e nenhuma chave nova em `Preference`.
- **Pendências**: embarcar o payload no bundle (sem ele o botão Ativar falha em produção com erro fixo); “Pular”/seção em Settings, aviso de `QT_PLUGIN_PATH` e estado “nenhum detectado” do assess; mock acoplado ao suporte; demais gerenciadores (GNOME family/gvfs); 2ª distro; R4/deploy.

### [2026-12-07] C023 — harness de regressão tripla (SC-008; ciclo 060)

- **Tipo**: implementação/evidência (validação; sem mudança de comportamento de produto).
- **Contexto**: SC-008 exige três execuções consecutivas da regressão sem regressão funcional; não havia harness versionado nem teste que provasse determinismo entre execuções.
- **Decisão/Registro**: `tests/regression_suite.rs` (alvo `[[test]] regression_suite` em `libs/infra`) roda o pipeline canônico e a projeção de overlay 3× com entradas determinísticas e exige saídas idênticas; `scripts/ci/regression_runs.sh` executa um comando 3× e exige sumário nextest idêntico e sem falhas, rejeitando `RUNS<2`, comando vermelho e divergência. Opt-in (ligá-lo ao `verify.sh` triplicaria a CI).
- **Evidência `[EV]`: `rclone-infra` 92 passed/3 skipped; harness PASS em 3 runs idênticos, e FAIL nos modos divergência/comando vermelho/`RUNS=1`; clippy pedantic limpo. Detalhe em `.specify/validations/regression-harness/evidence.md`.
- **Impacto**: T038 tem harness e prova de determinismo; SC-008 passa a ter comando reproduzível (a execução tripla do gate completo segue no CI/venue).
- **Pendências**: rodar o harness sobre o gate completo (3× `verify.sh`) em venue com capacidade; R4/deploy.

### [2026-12-07] C024 — critérios restantes da tela de integrações (T026; ciclo 061)

- **Tipo**: implementação/evidência (frontend Svelte 5; sem novo estado persistido).
- **Contexto**: o assess `overlay-setup-ux` pede “Pular”, estado “nenhum detectado” e que o mock acompanhe o suporte; a tela do ciclo 059 não os tinha e o e2e invertia o suporte à mão.
- **Decisão/Registro**: `OverlaySetup.svelte` ganha “Pular” (recolhe a lista na sessão) com “Mostrar integrações” para reabrir e o texto de estado vazio quando não há integração ativa; `MockOverlaySetupClient` recebe hooks que atualizam o mock de suporte, então o e2e não manipula a capacidade diretamente. Sem memória persistida de “dispensado” (exigiria ADR); a lista é inline e reabrível.
- **Evidência `[EV]`: `svelte-check` 0/0; Vitest do store ok; Playwright `overlay_setup.spec.ts` 3/3 (instalar/remover, Pular/reabrir + estado vazio, falha como alerta). Detalhe em `.specify/validations/overlay-setup-polish/evidence.md`.
- **Impacto**: fecha os critérios de UX restantes do assess no frontend; T026 continua não marcado (política B9).
- **Pendências**: payload embarcado no bundle; aviso visual de `QT_PLUGIN_PATH`; demais gerenciadores; R4/deploy.

### [2026-12-07] C025 — workflow dedicado de regressão tripla (SC-008; ciclo 062)

- **Tipo**: CI/governança (workflow opt-in; sem mudança de produto).
- **Contexto**: o harness do ciclo 060 (`scripts/ci/regression_runs.sh`) é opt-in e não tinha venue versionada para rodar o gate completo 3× sem triplicar o tempo do `ci.yml` em todo PR.
- **Decisão/Registro**: `.github/workflows/regression.yml` com `workflow_dispatch` + agenda semanal, mesmos pins de actions do `ci.yml`, `REGRESSION_COMMAND='bash verify.sh'` via harness e logs como artefato sempre. Autorização expressa do SWE para a mudança de CI registrada nesta sessão.
- **Evidência `[EV]`**: YAML parseia; pins idênticos ao `ci.yml`; gates SDD PASS. O efeito do workflow é `[NV]` até um dispatch real.
- **Impacto**: B6 do INBOX ganha caminho executável; SC-008 pode ser provado por dispatch + artefato.
- **Pendências**: primeiro dispatch real (efeito `[NV]`); R4/deploy.

### [2026-12-07] C026 — parsing ANSI do harness de regressão (SC-008; ciclo 063)

- **Tipo**: correção (CI/validação; sem mudança de produto).
- **Contexto**: o primeiro dispatch real do workflow de regressão (run 47959128002) falhou com “run 1 produced no nextest Summary line” apesar de o `verify.sh` do run 1 ter terminado `verify: PASS`: a CI define `CARGO_TERM_COLOR=always`, e o nextest emite escapes ANSI entre `Summary` e `[`.
- **Decisão/Registro**: o harness grava uma cópia normalizada (ANSI removido) por run e faz o parsing (sumário e linhas por teste) sobre ela; log bruto preservado.
- **Evidência `[EV]`: log ANSI sintético → `PASS (3 identical runs: …)`; log sem ANSI → PASS; comando vermelho → exit 1; artefato do run com `verify: PASS` no run 1. Detalhe em `.specify/validations/regression-ansi/evidence.md`.
- **Impacto**: o dispatch do workflow passa a refletir o gate real em vez de falhar por formatação.
- **Pendências**: re-dispatch do workflow para provar o efeito fim-a-fim; R4/deploy.

### [2026-12-07] C027 — primeiro dispatch real do workflow de regressão tripla (SC-008; ciclo 064)

- **Tipo**: evidência (CI; sem mudança de produto).
- **Contexto**: C025 criou o workflow e C026 corrigiu o parsing ANSI revelado pelo primeiro dispatch; faltava provar o efeito fim-a-fim.
- **Decisão/Registro**: dispatch manual em `dev` (run [47962721076](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/47962721076)) executou `bash verify.sh` 3× com sucesso; artefato `regression-logs` inspecionado: três runs com `188 tests run: 188 passed, 3 skipped` idênticos e `verify: PASS` em cada.
- **Evidência `[EV]`: run SUCCESS (job 2m48s `[EV]`; a explicação de que os runs seguintes reutilizam o build do primeiro é `[INF]`), sumários idênticos no artefato. Detalhe em `.specify/validations/regression-dispatch/evidence.md`.
- **Impacto**: B6 do INBOX fechado no eixo “prova tripla do gate completo”; SC-008 tem execução real registrada.
- **Pendências**: sem verificação automática contínua (workflow é opt-in/semanal); R4/deploy.

### [2026-12-08] C028 — disponibilidade de overlay por gerenciador com motivo (T026/G1; ciclo 065)

- **Tipo**: implementação/evidência (infra + Tauri; sem novo estado persistido).
- **Contexto**: a detecção existente respondia só “há algum mecanismo” (booleano agregado); o assess `overlay-setup-ux` (G1) exige, por gerenciador, instalado/extensível e um motivo acionável quando não é utilizável.
- **Decisão/Registro**: `libs/infra/src/overlays/availability.rs` define `OverlayHost` (Dolphin, Nautilus, Nemo, Caja, Thunar, PCManFM-Qt), `OverlayAvailability` (available, needs-host-package, needs-configuration, sandboxed, no-mechanism, not-installed) e `probe_overlay_hosts(&HostProbe)` puro; `HostProbe::from_env` é heurística best-effort (PATH, dirs de loader, dirs Qt, `QT_PLUGIN_PATH`, Flatpak). Comando Tauri `overlay_availability` registrado nos três pontos com DTO fixo, sem path/segredo.
- **Evidência `[EV]`: `rclone-infra` 98 passed/3 skipped; clippy pedantic e fmt limpos; crate Tauri lib 9/9. Detalhe em `.specify/validations/overlay-availability/evidence.md`.
- **Impacto**: a UI pode listar cada gerenciador com estado e motivo (próximo ciclo), fechando G1 no backend; T026 não marcado (política B9).
- **Pendências**: tela consumindo o comando; verificação em hosts GNOME/Flatpak reais; R4/deploy.

### [2026-12-08] C029 — otimização segura do CI/CD e instrução obrigatória da repaginada (ciclo 066)

- **Tipo**: CI/governança (sem mudança de produto).
- **Contexto**: o assess `ci-cd-repaginacao-zero-path-aware` (HQ) decidiu `go` faseado: nunca filtrar trigger de workflow requerido; otimizar com `changes` + agregador único, caches e sharding medidos.
- **Decisão/Registro**: `.github/workflows/ci.yml` ganha `concurrency` (cancela runs superados de PR; pushes preservados) e caches persistentes do registro/git cargo (chave por lockfile) e dos browsers Playwright (versão fixa), com `actions/cache` pinado por SHA. A instrução obrigatória da repaginada completa (fases A–C com canários) foi materializada em `.specify/instructions/ci-cd-repaving-80-20.md` para o próximo ciclo.
- **Evidência `[EV]`: YAML válido e pins por SHA. Ganho de tempo: `[NV]` até o run do PR. Detalhe em `.specify/validations/ci-optimization/evidence.md`.
- **Impacto**: menos tempo de CI por PR sem reduzir confiabilidade (mesmo gate, mesmo contexto required, nenhum check relaxado).
- **Pendências**: fases A–C do assess (job `changes`, agregador único, canários) no próximo ciclo; efeito de cache `[NV]` até observar runs.

### [2026-12-08] C030 — job `changes` determinístico sem alterar o gate (Fase A1; ciclo 067)

- **Tipo**: CI/governança (sem mudança de produto).
- **Contexto**: a Fase A da repaginada exige um job `changes` determinístico antes de condicionar jobs; nunca filtrar o trigger do workflow requerido.
- **Decisão/Registro**: `scripts/ci/classify_changes.sh` classifica uma lista de paths em `docs-only`/`full` (shared ⇒ full: lockfiles, `verify.sh`, workflows, `scripts/ci`, toolchain/policy, config do Tauri; allowlist de docs pequena) e tem `--self-test`. O `ci.yml` ganha o job `changes` (diff do PR via `git diff origin/base...HEAD`; push ⇒ full) e o `verify` passa a depender dele e **apenas ecoar** o escopo: nenhum job é pulado, nenhum check muda de nome ou deixa de rodar.
- **Evidência `[EV]`: self-test 12/12; YAML com 2 jobs e `verify.needs=changes`. O escopo observado no run do PR é registrado no próprio PR (`[NV]` até lá). Detalhe em `.specify/validations/changes-classifier/evidence.md`.
- **Impacto**: primeira peça da Fase A entregue sem reduzir confiabilidade; o próximo passo (aggregator + jobs condicionais) exige os canários docs-only/shared/vermelho/contexto-ausente.
- **Pendências**: condicionar jobs + agregador único preservando o nome do contexto; canários; R4/deploy.

### [2026-12-08] C031 — painel exibe a disponibilidade por gerenciador (T026/G1; ciclo 069)

- **Tipo**: implementação/evidência (frontend Svelte 5; sem novo estado persistido).
- **Contexto**: o comando `overlay_availability` (C028) existia sem consumidor; o assess exige que a pessoa veja por gerenciador o estado e o motivo.
- **Decisão/Registro**: `api/overlay_availability.ts` valida o payload (hosts, estados conhecidos, motivo opcional); `stores/overlay_availability.svelte.ts` mantém última lista boa, erro explícito e single-flight; `components/OverlayHosts.svelte` lista só gerenciadores presentes com rótulo e motivo, estado vazio e retry; `App.svelte` injeta real/mock, expõe `__overlayAvailabilityPanel` só em mock e atualiza após install/remove.
- **Evidência `[EV]`: `svelte-check` 0/0; Vitest 3/3; Playwright `overlay_availability.spec.ts` 2/2 com screenshot. Detalhe em `.specify/validations/availability-ui/evidence.md`.
- **Impacto**: G1 fechado no frontend; T026 não marcado (política B9).
- **Pendências**: demais critérios do assess (Settings, payload); hosts GNOME/Flatpak reais; R4/deploy.

### [2026-12-08] C032 — memória de dispensa da lista de integrações (T026; ciclo 070)

- **Tipo**: implementação/evidência (frontend Svelte 5 + ADR).
- **Contexto**: “Pular” valia só a sessão; o assess condicionou a memória entre launches a uma ADR (o `Preference` Rust tem 6 chaves fixas).
- **Decisão/Registro**: ADR 0006 decide guardar a dispensa como preferência de apresentação em `localStorage` (`vfs-observatory-overlay-setup-dismissed`), com precedente do tema, sem mudar `Preference` nem cruzar IPC; “Mostrar integrações” apaga a chave; leitura tolera storage indisponível. `OverlaySetup.svelte` passa a inicializar/salvar essa memória.
- **Evidência `[EV]`: `svelte-check` 0/0; Playwright `overlay_setup.spec.ts` 3/3 incluindo Pular → reload → continua dispensada → Mostrar reabre. Detalhe em `.specify/validations/dismiss-memory/evidence.md`.
- **Impacto**: fecha o critério de memória do assess (por ADR), sem novo estado operacional; T026 não marcado.
- **Pendências**: payload do plugin; aviso de `QT_PLUGIN_PATH`; demais gerenciadores; R4/deploy.
### [2026-12-08] C033 — orçamento e retries do apt nos pré-requisitos da CI (ciclo 071)

- **Tipo**: CI (robustez de infraestrutura; sem mudança de gate).
- **Contexto**: o passo “Install Tauri Linux prerequisites” estourou o timeout de 10 min duas vezes (runs 48085447532 e 48104398610), deixando PRs com check vermelho por falha do mirror do apt, não do código.
- **Decisão/Registro**: `timeout-minutes: 20` justificado (orçamento de instalação de pré-requisitos, não relaxamento de check) e `apt-get -o Acquire::Retries=5` em `update`/`install` dos três passos apt do workflow (pré-requisitos do Tauri, rclone e xvfb/imagemagick/tesseract). Nada mais no gate mudou: `verify.sh`, contexto required e ordem dos checks intactos.
- **Evidência `[EV]`: YAML válido; retries presentes; o efeito no tempo do run é `[NV]` até este PR rodar. Detalhe em `.specify/validations/ci-apt-retries/evidence.md`.
- **Impacto**: reduz a taxa de PRs vermelhos por flake de infraestrutura; a Fase A2 do assess segue como próximo passo.
- **Pendências**: observar runs futuros (se o mirror voltar a estourar 20 min, partir para cache de pacotes apt/venue alternativa); Fase A2; R4/deploy.

### [2026-12-08] C034 — resolução do payload de overlay sem variável de ambiente obrigatória (B1; ciclo 073)

- **Tipo**: implementação/evidência (Tauri; sem novo estado persistido).
- **Contexto**: o comando de instalação só aceitava o payload por `RCLONE_OVERLAY_PAYLOAD_DIR`, impossibilitando um subpacote da distro entregar o plugin sem env.
- **Decisão/Registro**: `resolve_payload_dir(env_override, data_home)` em `overlay.rs`: override explícito vence (verbatim, validado pelo instalador), senão o primeiro `<data dir>/rclone-desktop-integration/overlay-payload` existente na ordem `XDG_DATA_HOME` (ou `~/.local/share`) e `XDG_DATA_DIRS` (ou `/usr/local/share:/usr/share`) — cobrindo instalação local e subpacote da distro; ausente ⇒ erro fixo inalterado. O `.so` continua fornecido por dev/subpacote (build na pipeline é decisão de release).
- **Evidência `[EV]`: crate Tauri lib 10/10 (5 casos de resolução), fmt limpo; clippy e suíte completa pelo CI do ALVO. Detalhe em `.specify/validations/payload-resolution/evidence.md`.
- **Impacto**: B1 deixa de exigir variável de ambiente para o payload estar presente; a UI “Ativar” passa a funcionar quando o payload existir em local padrão.
- **Pendências**: build/assinatura do `.so` na pipeline; aviso visual de `QT_PLUGIN_PATH`; R4/deploy.
