# Brief: reconciliação do backlog legado #114–#135 (ciclo 198)

**Data**: 2026-12-16 · **Método**: cada issue conferida contra `origin/dev` (`89cb493`) por existência de caminho (`git cat-file`/`ls-tree`) e leitura dos equivalentes; nenhum código alterado. **Motivo**: o ROADMAP (§5, linha do bookkeeping) já manda não tratar a lista da spec 001 como backlog de código — as issues abertas distorciam todo inventário (§3) desde o ciclo 194.

## Fechadas como entregues/superseded (14) — evidência no comentário de cada issue

| Issue | Evidência principal |
|---|---|
| #114 T018 | `StatusBar.svelte`, `StatusTile.svelte`, stores/api shipped (migrados 184/189/191) |
| #115 T019 | `service/degradation.rs` + coalescer no `status_service.rs`; e2e `status_panel.spec.ts` |
| #118 T022 | `service/overlay_decision.rs` existe |
| #121 T025 | Linux shipped como `shell_integration/{nautilus,dolphin}` + `infra/overlays/{capability,setup,broker,projection}.rs` |
| #122 T026 | `capability.rs` + `OverlayNotice.svelte`; e2e renomeado `overlay_notice.spec.ts` |
| #123 T027 | Cobertura equivalente: `remote_manager.spec.ts`, e2e remotes/lifecycle, testes infra HTTP/auth |
| #124 T028 | `libs/infra/tests/preference_proptest.rs` (FR-012/013/015) + `libs/infra/tests/secure_file_permissions.rs` (perna 0600/symlink), sob caminhos diversos |
| #125 T031 | `e2e/remote_lifecycle.spec.ts` existe |
| #126 T029 | `service/remote_service.rs` existe |
| #127 T030 | `commands/remotes.rs` + UI shipped (specs 005/006/010) |
| #128 T032 | Lifecycle em `status_service.rs` + `commands/remotes.rs` (FR-010/018) |
| #133 T037 | Matriz em `libs/infra/tests/rc_bind_auth_matrix.rs` + wrong-password real; `clean_install_probe.sh` no CI heavy (forma-benchmark mediana/90% não criada — supersessão declarada) |
| #134 T038 | `regression_runs.sh` + `tests/regression_suite.rs` + workflow semanal triplo |
| #135 T039 | README de produto (spec 008) + ordem do `verify.sh` shipped |

## Mantidas abertas com escopo estreitado datado (8) — comentário em cada uma

| Issue | O que falta de verdade | Gatilho |
|---|---|---|
| #116 T020 | Testes de contrato Win/Finder por plataforma (Linux coberto pela suíte Python + capability) | Venue Win/mac (SWE) |
| #117 T021 | Formulação proptest dos invariantes de decisão + perna symlink-traversal no nível de decisão (cobertura unitária parcial existe; proteção mora em `PathValidator`) | Ciclo futuro com consumidor nomeado |
| #119 T023 | Adaptador Windows/Explorer | Decisão SWE (plataforma) |
| #120 T024 | Adaptador macOS/Finder Sync | Decisão SWE (plataforma) |
| #129–#132 | Android SAF (testes, mapeamento, provider, aviso) — nenhuma árvore `apps/android` | Decisão SWE (plataforma) |

## Fronteira

Nenhum código muda; `pr181` segue `preserved-unmerged` (decisão do SWE, intocada); untracked do checkout principal (`-.en.vtt`, cópia do assess) preservados. Reabrir qualquer issue fechada é livre se a evidência acima estiver errada — os comentários nomeiam os caminhos para re-verificação em 1 comando.

## Adendo (mesmo ciclo 198): cauda #107–#113

Verificação idêntica (existência de caminho/`gh issue view`) estendida à cauda imediatamente anterior, fora do recorte inicial #114–#135:

- **Fechadas (6)**: #107 (`storage/{path_validator,secure_file,file_state_store}.rs`), #108 (`http_client.rs` + `contract/` fork/upstream), #109 (`tests/contract/run_conformance.rs`+`cases.json`), #110 (`status_panel.spec.ts` existe; % não re-medida), #111 (`wire_batching_probe.rs` (probe **determinístico** de wire — sem `proptest!` e sem p95 contra VFS real, como o próprio header declara)), #113 (`commands/status.rs` async).
- **Mantida estreitada (1)**: #112 — arquivos dedicados de integração/performance não existem; cobertura vive em unitários de degradation/status_service + e2e. Mesmo espírito do #117 mantido.
- Saldo final **na faixa reconciliada #107–#135** (29 issues): 20 fechadas, 9 abertas (#112, #116, #117, #119, #120, #129–#132) — todas deferidas/plataforma ou reforço de teste nomeado. Fora da faixa, o repo ainda tem issues anteriores (#1–#106) não verificadas nesta reconciliação.

## Ciclo 200 (2026-12-16) — conclusão do inventário: faixa #1–#106

Mesma verificação do ciclo 198 (existência de caminho + leitura de corpo) estendida às 74 issues restantes do legado. A release `v0.0.11-alpha` foi verificada antes deste ciclo (tag em `26a99f1`, assets `.deb` 4.579.158 B + `.rpm` 4.584.404 B publicados, run 49778926686 success).

### Fechadas (61) — evidência no comentário de cada issue

- **Série T001–T009 da spec 001 (#97–#103, #105, #106)**: workspace/gates, crates domain/infra, configs da GUI, 20 casos de contrato, proptests e portas/serviços — todos shipped sob layouts por vezes diversos dos previstos em um-módulo-por-arquivo (registrado por issue).
- **Entregues sob equivalência shipped**: empacotamento Linux (#92/#82/#12, specs 007+release), frameworks de teste GUI/integração (#91/#58/#81/#22/#65), sistema de status em tempo real e extensões Nautilus/Nemo/Dolphin com menus (#84/#88/#87/#86/#85/#78/#77/#76/#75/#11/#6), download sob demanda (#89: núcleo shipped — VFS lazy do rclone + download-copy single-file por desenho na spec 006; residual de batch/resume **sem rastreio** após este fechamento, registrado aqui), auditoria de segredos (#54: stage secrets-hygiene), endpoints/config RC (#21/#23), benchmarks (#24: latency/wire probes), gestão avançada de remotes (#59), erro na UI (#31), decisão de framework (#63: Tauri — disposição *decidida/superseded*, sem artefato de pesquisa entregue), containerização (#64: build Dolphin em container), docs (#62), `CONTRIBUTING.md` (#83), pre-commit (#50) e práticas de CI (#53).
- **Superseded (árvore Python legada Tier D, ADR 0004)**: PyPI (#26), exemplos (#20), MVP (#30), lintings do PR #41 (#57), compat Python/pycairo (#52/#49) e o bloco uv/Poetry (#43–#47, #70–#74), mais operações VFS da lib legada (#60: só `vfs_refresh`+mounts shipped em `http_client.rs`; `purge/clear-cache/scan/cleanup` abandonados com a árvore legada).
- **Duplicatas encerradas com ponteiro**: #69/#80 → #90 mantida; #79 → #67 mantida.

### Mantidas estreitadas (13) — comentário datado em cada uma

Plataformas deferidas (#93 distribuição Win/mac, #67 suporte Win/mac); sistema de plugins genérico (#90 — plugins fixos shipped ≠ extensibilidade de terceiros, sem consumidor); monitoria de CI (#51), sandbox de CI incremental (#55) e ferramentas de conflito de CI (#56) sem dor concreta registrada; analytics (#66 — sem telemetria por postura do produto); guarda-chuvas sem escopo falsificável (#61 UX, #32 cobertura contínua) ou sem gargalo medido (#68/#33 performance — probes formais existem); docs de API a contribuidores (#25); selective-sync na GUI (#5 — metade systemd entregue na spec 010, metade sync não adotada).

### Saldo final do tracker

Abertas: **22** — as 13 acima + as 9 do ciclo 198 (#112, #116, #117, #119, #120, #129–#132), todas deferidas por plataforma, decisão do SWE ou reforço nomeado. Nenhuma issue legada aberta alega mais entrega já shipped.
- Precisão pós-ACR (2026-12-16): #5 mantida — a 'metade systemd' entregue é a supervisão do `rcd` (spec 010), não o `rclone-mount@.service` + SQLite do corpo original; o restante do escopo dela segue aberto no texto da issue.
