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
