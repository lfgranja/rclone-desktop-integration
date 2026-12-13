# ROADMAP — rclone-desktop-integration

**Atualizado em:** 2026-12-12.
**Autoridade:** `.specify/memory/constitution.md` → `../../STACK_TECNOLOGICA_MDMV.md` → `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` → ADRs 0001–0007 → `AGENTS.md`. `OBJETIVO.md` é documento derivado de produto, não autoridade acima da constituição.
**Escopo:** este repositório (satélite). Não é o roadmap consolidado do HQ.

## 1. Estado verificado (2026-12-12T22:56Z)

| Item | Estado | Evidência |
|---|---|---|
| Checkout | principal limpo em `dev` (`817879b` = `origin/dev`); worktrees: principal + `agents-update-131` (ciclo 131, PR #494) + `parity-shells` (ciclo 128) + `roadmap-refresh-132` (este ciclo); sem stash | `git status --short`, `git worktree list`, `git stash list` |
| `dev` | `817879b` = `origin/dev` (merge do PR #492; inclui #490/#491) | `git rev-parse --short origin/dev` |
| `main` | `618130e` = `origin/main` (merge do PR #488 pelo SWE) | `gh pr view 488` |
| Topologia | `origin/main` **é** ancestral de `origin/dev` (exit 0); `main...dev = 0 9` | `git merge-base --is-ancestor origin/main origin/dev`, `git rev-list --left-right --count` |
| PRs abertos | **#493** `dev → main` (promoção do ciclo 128, fila do SWE) e **#494** (docs do AGENTS.md, ciclo 131, CI em andamento); este refresh em PR próprio para `dev` | `gh pr list --state open` |
| CI/CD | **nenhuma falha** nas últimas 12 execuções amostradas (success/in_progress/pending; `cancelled` apenas em runs substituídos por push novo) | `gh run list` |
| Gate autoritativo | `verify.sh` local (fmt → clippy pedantic → nextest → deny → audit → suíte Python do Nautilus pinada em 32 → `docs_gates.sh` → npm ci → svelte-check → vitest → playwright → secrets) **mais** job CI-heavy (crate Tauri, testes reais vs `rclone rcd` `--ignored`, smoke de janela Tauri real, build/staging dos plugins Dolphin, probe de instalação limpa, probe de latência) — verde local não substitui check remoto | `verify.sh`, `.github/workflows/ci.yml` |
| Release/deploy | tags `v0.0.1-alpha`, `v0.0.2-alpha`, `v0.0.3-alpha` existem; bump para `0.0.4-alpha` **pendente** (decisão SWE); deploy é consequência do merge em `main` pelo SWE, nunca do agente | `git tag --list`, `release.yml` (asset-gated no-op sem bump) |
| Tag `v0.1.0` | pertence ao legado Python (`bc9995d`, 2025-09-15), **não** a este produto | `git show -s v0.1.0` |
| T001–T040 (spec 001) | **0 marcados `[x]`** no arquivo (idem spec 002: 0/20) — divergência de bookkeeping: o código existe e está mergeado, mas marcar exige `[EV]` por tarefa ou autorização do operador, nunca inferência | `specs/001-…/tasks.md`, `specs/002-…/tasks.md` |
| Specs 003/004/005 | tasks todas marcadas e implementadas: 003 = 7/7, 004 = 8/8, 005 = 12/12 | `specs/003-…/tasks.md` etc. |
| Spec 006 (paridade, em curso) | 9/12 marcadas (T001–T009, incluindo spike e itens de shell do ciclo 128); T010–T012 pendentes (frontend, testes, labs) | `specs/006-max-parity-experience-rclone/tasks.md` |

O progresso abaixo deriva de `spec.md`/`tasks.md`, do código mergeado e dos runs de CI citados. Percentuais por trilha/superfície são estimativas de leitura (metodologia na §3), não gates.

## 2. Progresso por trilha

| Trilha | % | O que está pronto | Gap principal |
|---|---:|---|---|
| Fundação, workspace e gates | 100% | crates, toolchain pinado, CI path-aware (light/heavy), 4 gates SDD, secrets, supply chain (`deny`/`audit`) | — |
| Domínio canônico e portas | ~95% | 10 estados, `PathStatus`, portas RPITIT, classificação, staleness, geração, lifecycle, `StatusService` em lotes | contrato de status upstream real (`/vfs/file-status`, issue #8779 do rclone) segue `[NV]` — os dois parsers existem e passam 20/20 em fixtures |
| Adaptadores RC | ~95% | HTTP loopback/Basic auth/5 s, fork+upstream 20/20, chunked, CRUD + mount/unmount de remotes, `/mount/listmounts`; testes reais vs `rclone rcd` rodam no CI-heavy (`--ignored`) e a janela Tauri real é exercitada pelo smoke na CI | comportamento contra daemon upstream real em produção segue `[NV]` |
| Persistência de preferências | infra 100%; fiação no app 0% | `FileStateStore` (atômico, `0o600`, rejeita chaves estranhas), `PathValidator` (40 saltos de symlink), `SecureFileCreator`, proptest — tudo em `libs/infra`, **sem uso pelo app Tauri** | a GUI persiste só o tema (e a dispensa do setup, ADR 0006) em `localStorage` — store não fiado por decisão registrada na ADR 0008 (`vfs-observatory-theme`); fiação só com consumidor novo (ADR 0008) |
| P1 — Painel | ~95% (Linux) | pipeline de status ponta a ponta (RC → `HttpRcClient` → `parse_contract` → `StatusService` → `StatusDto` → store → UI), shell VFS Observatory, espectro/filtros, auto-refresh 2 s single-flight, `?paths=`, descoberta automática (`discover_paths`), timestamp por arquivo, foco acessível no erro, aviso FR-007, tema claro/escuro, guia `/design-system`; R4-1 (P1+P3 desktop Linux) **aprovado pelo SWE em 2026-12-09 com ressalva** | R4 completo formal; auditoria axe/leitor de tela |
| Design system | implementado; R4/a11y pendente | tokens MDMV, temas, 10 estados com texto+ícone+tom, componentes, guia vivo, `PRODUCT.md`/`DESIGN.md`, capturas | `validate.md` da spec 002 com **R4 não emitido** (assinatura SWE); axe ausente; Tailwind v4/shadcn/lucide prescritos e não ligados (dívida 4 da ADR 0007) |
| P2 — Overlays | Linux ~100%; multipataforma ~40% | projeção efêmera TTL (ADR 0005) + payload Python embutido (script + 6 SVGs + 24 PNGs sized) para Nautilus/Nemo/Caja, plugins C++ do Dolphin (overlay + ações) construídos em container na CI e embarcados no `.deb` com hash conferido, broker Unix de ações lite (spec 005: refresh + link público gated, sem credencial no plugin), detecção de capacidade e instalação per-user | Explorer (Windows) e Finder Sync (macOS): 0%; compatibilidade Qt/KF do `.so` embarcado em máquinas variadas `[NV]` |
| P3 — Remotes | ~95% | CRUD, lifecycle via `/mount/listmounts`, conectar/desconectar (`mount_remote`/`unmount_remote`), reconexão FR-018 (invalida status sob o mount ao desconectar; refresh imediato ao conectar), validação de nome, erros fixos sem segredo | R4-1 já aprovado com ressalva; cenários reais de FUSE neste host `[NV]` (sem permissão `fusermount3`) |
| Paridade máxima (spec 006) | 9/12 tarefas | broker download-copy (ciclo 126), comandos Tauri + picker no app (ciclo 127) e itens de menu nos shells (ciclo 128, PR #490) mergeados | T010 (painel de transferências/cota), T011 (testes), T012 (labs + gate completo) |
| P4 — Android | 0% | — | `DocumentsProvider`/SAF, projeto Kotlin, ponte de status, testes de dispositivo; sem device/emulador nem toolchain (`gradle`/`kotlinc`) confirmados neste host |
| Validação e release | ~60% | gates locais + CI-heavy com probes (smoke de janela real, instalação limpa em container, latência formal), workflow de regressão tripla (SC-008, semanal/dispatch), `.deb` instalável com payload completo, `validate.md` das 5 specs e `release.md` das 5 (spec 003 com R4+R7 emitidos) | R4 formal pendente nas specs 002/004/005; R7 só na 003; bump `0.0.4-alpha` e publicação são decisão SWE |

## 3. Progresso por tarefa

Tabela de leitura em 2026-12-05 (preservada como baseline histórico):

| Fase | Tarefas | Completas | Parciais | Intocadas |
|---|---|---:|---:|---:|
| 1 — Setup | T001–T004 | 4 | 0 | 0 |
| 2 — Foundational | T005–T013 | 5 | 4 | 0 |
| 3 — US1 Painel | T014–T019 | 2 | 4 | 0 |
| 4 — US2 Overlays | T020–T026 | 0 | 2 | 5 |
| 5 — US3 Remotes | T027–T032 | 1 | 4 | 1 |
| 6 — US4 Android | T033–T036 | 0 | 0 | 4 |
| 7 — Polish | T037–T040 | 1 | 2 | 1 |
| **Total** | **40** | **13** | **16** | **11** |

**Atualização 2026-12-12 (leitura, não marcação):** desde a baseline, entraram por specs próprias e ciclos mergeados — overlays Linux completos + projeção/broker (specs 003–005; substitui a arquitetura prevista em T020–T025, cujos arquivos como escritos — ex.: `tests/contract/overlay_windows_explorer.rs`, `libs/domain/tests/overlay_decision_proptest.rs` — não existem), conectar/desconectar + reconexão FR-018 (T031), script e suíte de regressão (T038), descoberta automática de entradas e integração real com `rcd` na CI. Permanecem intocadas como escritas: adaptadores Windows/macOS (T023/T024), Android/SAF (T033–T036) e o painel egui de T018 (substituído pela GUI Tauri, desvio registrado). `tasks.md` das specs 001/002 continua com 0 `[x]` por disciplina de evidência — a divergência é de bookkeeping, não de código. Na spec 006, leitura de 2026-12-12T22:56Z: 9/12 marcadas (T001–T009, incluindo spike e itens de shell mergeados no ciclo 128/#490); T010–T012 pendentes.

**Estimativa revisada:** escopo Linux do produto ~95% (faltam assinaturas formais de R4 e itens `[NV]` de compatibilidade); promessa multiplataforma completa ~60% por superfície (1/4 plataformas — Linux —; 4/4 gerenciadores Linux entregues contra 3/3 do SC-002; Windows, macOS e Android a 0%). Em 2026-12-05 a leitura era ~52% por tarefa e ~35% por superfície.

Desvios de implementação que não contam como pendência: o código vive em `libs/domain/src/model.rs` e `service/*.rs` (não em `model/`), e o painel egui de T018 (`apps/status-bar/`) não foi construído — a GUI Tauri cobre o caso de uso.

## 4. Fases

### M0 — Fundação (concluída)
Workspace Aroeira adaptado, toolchain 1.100.0, `verify.sh`, CI, gates SDD, fixtures de contrato, crates `rclone-domain`/`rclone-infra`.

### M1 — P1 Painel (quase concluído no Linux, ~95%)
Concluído: modelo canônico, `StatusService` (classificação, lote, retry limitado, present-current), pipeline RC real ponta a ponta exercitado na CI (integração permanente vs `rclone rcd`, descoberta automática, smoke de janela Tauri real, probe formal de latência), shell VFS Observatory com auto-refresh de 2 s, espectro/filtros, estados degradados, tema claro/escuro e guia `/design-system`.
Falta: R4 completo formal (o R4-1 de P1+P3 já foi aprovado pelo SWE com ressalva); auditoria axe/leitor de tela.

### M1.5 — Design system VFS Observatory (implementado; R4/a11y pendente)
Tokens MDMV (dark/light), tipografia Noto, double-bezel, componentes, dez estados canônicos, guia vivo `/design-system`, `PRODUCT.md`/`DESIGN.md`, capturas. Pendente: R4 da spec 002 (`validate.md` existe, aprovação não emitida), axe, decisão sobre Tailwind v4 (dívida 4 da ADR 0007: ligar ou emendar a ADR 0001).

### M2 — P2 Overlays (Linux concluído; Windows/macOS não iniciados)
Concluído no Linux: projeção efêmera com TTL lida em O(1) pelos plugins, payload Python embutido por `include_bytes!` (precedência override-completo-ou-erro-fixo, PNGs sized para o Nautilus), plugins C++ do Dolphin (emblemas + ações) com build em container na CI/release e staging com hash no `.deb`, broker de ações lite no app (refresh + link público gated), detecção de capacidade e instalação/remoção per-user pela GUI.
Falta: Explorer (Windows) e Finder Sync (macOS) — sem venue neste host; compatibilidade do `.so` do Dolphin em máquinas Qt/KF variadas `[NV]` até lab em alvo.

### M3 — P3 Remotes (quase concluído, ~95%)
Concluído: CRUD no `HttpRcClient`, lifecycle via `/mount/listmounts`, criação/remoção/edição pela GUI, conectar e desconectar (`mount_remote`/`unmount_remote`), reconexão FR-018 consolidada (invalidação sob o mount + refresh imediato, com testes unitários e e2e).
Falta: validação em mount FUSE real neste host segue `[NV]` por permissão; R4-1 já aprovado com ressalva.

### M4 — P4 Android (não iniciado, 0%)
Falta: `apps/android/provider`, `DocumentsProvider` mínimo sobre `StatusSource`, mapeamento de estado, aviso sem provedor, testes Kotlin — e venue (device/emulador + toolchain) a confirmar.

### M5 — Hardening e validação (substancial, ~60–70%)
Concluído: segurança de path/symlink, `0o600`, matriz bind/auth, secrets, supply chain, 10k em lotes, CI-heavy com integração real vs `rcd`, smoke de janela, instalação limpa em container, latência formal, workflow de regressão tripla.
Falta: R4 formal das specs 002/004/005 (SWE), matriz Windows/macOS, axe, e os itens `[NV]` de compatibilidade em máquinas variadas.

### M6 — Release (mecanismo pronto; ato pendente de decisão)
Pronto: `.deb` instalável construído na CI com payload completo (plugins Dolphin embarcados + payload Python embutido), workflow `release.yml` asset-gated por tag, tags até `v0.0.3-alpha`, `release.md` das cinco specs (spec 003 com R7 emitido).
Falta (decisão SWE): bump para `0.0.4-alpha` (mexendo junto em `tauri.conf.json` + `Cargo.toml` do crate Tauri), anexação/publicação do bundle na GitHub Release, deploy. O tag `v0.1.0` existente é do legado Python. `README.md` raiz ainda descreve o legado Python/GTK — README de produto é pendência documental conhecida.

## 5. Próximos passos 80/20

1. **Merge dos PRs #494 (ciclo 131) e #495 (este refresh)** para `dev`; a promoção **#493** (`dev → main`, ciclo 128) já está aberta na fila do SWE e absorve 131+ via `dev` — após o merge pelo SWE, reconciliação `main → dev` pelo ciclo seguinte (como em #457/#460/#489).
2. **Decisões SWE pendentes**: bump/tag `0.0.4-alpha` e emissão formal do R4 das specs 002/004/005 sobre os `validate.md` já escritos (a spec 001 tem R4-1 aprovado; a 003, R4+R7 emitidos).
3. **Portaria da dívida 4 da ADR 0007**: ligar Tailwind v4 (e afins) ou emendar a ADR 0001 — decisão própria, não subproduto cosmético. A dívida 5 (necessidade dos pins exatos do Tauri) pode ser registrada no mesmo ciclo de toolchain.
4. **Persistência (decidido 2026-12-13)**: ADR 0008 registra a exceção controlada — tema (e a dispensa do setup, ADR 0006) em `localStorage` são o estado persistido real da GUI; `FileStateStore` fica como capacidade de biblioteca até feature precisar persistir além do tema (gatilho na ADR).
5. **Windows/macOS e Android**: assess próprio por plataforma, somente com venue confirmada (SO/device/toolchain); fora dela, permanecem `[NV]`, não estimativa.
6. **A11y**: auditoria axe somente com violação demonstrada ou como parte do R4 formal — gate novo sem falso-verde provado é inelegível pelo critério 80/20.

## 6. Riscos e dependências

- Contrato upstream do rclone (issue #8779) segue `[NV]`; o desenho de dois adaptadores (fork/upstream) é a mitigação, não uma garantia.
- Topologia saudável neste momento (`main` ancestral de `dev`, exit 0); cada merge de promoção pelo SWE exige nova reconciliação `main → dev` antes da promoção seguinte.
- Sem device/emulador Android e sem `gradle`/`kotlinc` confirmados: P4 não é executável agora.
- Sem venue Windows/macOS neste host: overlays dessas plataformas não têm como ser provados aqui.
- Compatibilidade Qt/KF do `.so` do Dolphin embarcado em máquinas variadas segue `[NV]` até lab em alvo (proveniência do payload entregue está resolvida: build hasheado + staging conferido).
- `verify.sh` não cobre o crate Tauri; o CI-heavy cobre. Gate raiz verde não significa app instalável.
- Divergência de bookkeeping: `tasks.md` das specs 001/002 com 0 `[x]` apesar do código mergeado — não tratar a lista como backlog de código nem marcá-la sem `[EV]` por tarefa.
- Branches preservadas como não mescladas: `pr181` (local) e `origin/revert-156-feature/015-rc-client` (remota); não apagar sem decisão.

## 7. Definição de pronto

O projeto estará completo quando: P1–P4 funcionarem nas quatro plataformas e três gerenciadores Linux; SC-001–SC-008 tiverem evidência datada; R4 aprovado; R7 com SemVer/changelog/rollback; instalação limpa e regressão tripla verdes; release/deploy aprovados por humano. Até lá, nenhuma marcação de T### ou declaração de "completo" é válida. No recorte Linux já entregue, o restante é formal: assinaturas de R4, bump/publicação e os `[NV]` de compatibilidade acima.
