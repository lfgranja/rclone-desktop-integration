# ROADMAP — rclone-desktop-integration

**Atualizado em:** 2026-12-14 (ciclos 164–177; leituras git/GitHub em 2026-12-14T22:53Z–23:03Z).
**Autoridade:** `.specify/memory/constitution.md` → `../../STACK_TECNOLOGICA_MDMV.md` → `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` → ADRs 0001–0008 → `AGENTS.md`. `OBJETIVO.md` é documento derivado de produto, não autoridade acima da constituição.
**Escopo:** este repositório (satélite). Não é o roadmap consolidado do HQ.

## 1. Estado verificado (2026-12-14T22:53Z–23:03Z)

| Item | Estado | Evidência |
|---|---|---|
| Checkout | principal em `dev` local `797b4d9`, **3 atrás** de `origin/dev` (`2646ff1`, merge do #561/ciclo 177); worktrees: principal + `178-docs-atualizacao` (este ciclo; a worktree 177 foi removida no fechamento do ciclo 177); sem stash; working tree principal sujo apenas pelos arquivos desta atualização documental | `git status --short`, `git worktree list`, `git stash list` |
| `dev` | `origin/dev` = `2646ff1` (merge do PR #561, ciclo 177; inclui promoção #557, reconciliação #559, releases 0.0.5–0.0.9 e ciclos 164–177) | `git rev-parse --short origin/dev` |
| `main` | `dfb36d7` = `origin/main` (merge da promoção #557 pelo SWE, 2026-12-14T21:13:47Z; release `v0.0.9-alpha` publicada às 21:18:17Z, run 49394309588) | `gh pr view 557`; `gh pr view 560` |
| Topologia | `origin/main` **é** ancestral de `origin/dev` (exit 0); `main...dev = 0 10` na leitura de 22:53Z (`0 12` após o merge do #562) | `git merge-base --is-ancestor origin/main origin/dev`, `git rev-list --left-right --count` |
| PRs abertos | **nenhum** além deste PR do ciclo 178 no instante da leitura (o #562 foi mergeado às 23:03:15Z, `5e51472`, encerrando o ciclo 177) | `gh pr list --state open` |
| CI/CD | **nenhuma falha vigente** na amostragem das 23:03Z: runs concluídos recentes todos `success` — checks do #562 no head `6516fc0` (heavy + verify.sh, run 49413452919) e push do merge #561 em `dev` (49413398068); único não concluído no instante da leitura: o push do merge #562 em `dev` (49415270533) | `gh run list` |
| Gate autoritativo | `verify.sh` local (fmt → clippy pedantic → nextest → deny → audit → suíte Python do Nautilus pinada em 34 → `docs_gates.sh` → npm ci → svelte-check → vitest → playwright → secrets) **mais** job CI-heavy (crate Tauri, testes reais vs `rclone rcd` `--ignored`, smoke de janela Tauri real, build/staging dos plugins Dolphin, probe de instalação limpa, probe de latência) — verde local não substitui check remoto | `verify.sh`, `.github/workflows/ci.yml` |
| Release/deploy | tags do produto `v0.0.1-alpha`…`v0.0.9-alpha`; mecanismo provado em **seis promoções** (0.0.4→0.0.9, 2026-12-13/14), desde a `0.0.6-alpha` com gate **por formato** (`.deb` + `.rpm`, spec 007, build antes de criar a release); deploy é consequência do merge em `main` pelo SWE, nunca do agente | `git tag --list`, `release.yml`, `gh release view v0.0.9-alpha` |
| Tag `v0.1.0` | pertence ao legado Python (`bc9995d`, 2025-09-15), **não** a este produto | `git show -s v0.1.0` |
| T001–T040 (spec 001) | **0 marcados `[x]`** no arquivo (idem spec 002: 0/20) — divergência de bookkeeping: o código existe e está mergeado, mas marcar exige `[EV]` por tarefa ou autorização do operador, nunca inferência | `specs/001-…/tasks.md`, `specs/002-…/tasks.md` |
| Specs 003/004/005/007 | tasks todas marcadas e implementadas: 003 = 7/7, 004 = 8/8, 005 = 12/12, 007 = 6/6 (`.rpm` + gate por formato, ciclos 164–165) | `specs/003-…/tasks.md` etc. |
| Spec 006 (paridade, fechada) | 12/12 marcadas — spec **fechada** (T012: labs de cópia nos dois managers + gate completo, ciclo 155; `converge.md` registrado) | `specs/006-max-parity-experience-rclone/tasks.md` |

O progresso abaixo deriva de `spec.md`/`tasks.md`, do código mergeado e dos runs de CI citados. Percentuais por trilha/superfície são estimativas de leitura (metodologia na §3), não gates.

**Atualização 2026-12-14 (ciclo 167):** `dev = 1109c34` (pós-#533), `main = 9b6a46e` (promoção #530 mergeada pelo SWE), release corrente `v0.0.6-alpha` (`.deb` + `.rpm`, run 49193798663) — as linhas de `dev`/`main`/release da tabela acima são a leitura de 13/12 e ficam preservadas como histórico. Correção de runtime: o painel de transferências deixou de ler `/job/list` (o daemon cria um job para cada chamada RC — o próprio poll aparece sempre em `runningIds` e `finishedIds` acumula ids de RPC até expirar —, então a lista não descreve transferências do usuário) e passou a derivar `running_jobs` do `group: "job/N"` de `/core/stats`, tratando `transferring` ausente como daemon ocioso; evidência real em `.specify/validations/transfers-real-rclone/evidence.md`. **Atualização 2026-12-14 (ciclo 168):** o FR-005 adiado acima foi fechado — o cliente rastreia os ids que o próprio `copy_file` emitiu e sonda `/job/status` (`finished && success` entra em `finished_jobs`; erro/parado/desconhecido sai do rastreio), sem mudança de DTO/frontend; evidência em `.specify/validations/transfers-completion/evidence.md`. **Atualização 2026-12-14 (ciclo 171):** Parar inline por transferência — `TransferView` ganhou o `job_id` canônico derivado do `group` (entidade `TransferJobView` da spec 006), exposto no DTO, validado no `parity.ts` e renderizado como botão na linha vinculada, sem mudar store nem semântica de parada; evidência em `.specify/validations/transfers-inline-stop/evidence.md`. **Atualização 2026-12-14 (ciclo 172):** velocidade/ETA por transferência — `speed`/`eta` válidos de `/core/stats` atravessam domínio/DTO/validação TS e o painel os exibe (`1.5 MiB/s · ~3s`), omitindo zero/ausente/malformado sem fabricar número; interpretação do FR-006 no `converge.md` da spec 006; evidência em `.specify/validations/transfers-speed-eta/evidence.md`. **Atualização 2026-12-14 (ciclo 175):** falha de cópia assíncrona ganha superfície — terminados com erro não parados pelo cliente entram em `failed_jobs` retido na sessão (texto do daemon nunca exposto; parada pelo gesto Parar segue fora de ambas as listas), com seção **Falharam** no painel; evidência em `.specify/validations/transfers-failed/evidence.md`. **Atualização 2026-12-14 (ciclo 176):** promoção #557 mergeada pelo SWE (`dfb36d7`), `v0.0.9-alpha` publicada (run 49394309588, assets `.deb`+`.rpm` verificados via `gh release view`), reconciliação `main→dev` #559 e fechamento de estado #560 — ciclo 176 fechado de ponta a ponta (bump→promoção→release→reconciliação). **Atualização 2026-12-14 (ciclo 177):** utilities Tailwind nos painéis de operação — primeira fatia no `TransfersPanel` (6 regras scoped convertidas com valores idênticos dos tokens `--ds-*`, prova pixel-a-pixel antes/depois AE=0 no padrão do piloto do ciclo 153); evidência em `.specify/validations/tailwind-transfers/evidence.md`. Restam os demais painéis, shadcn/`cn()`/lucide e a decisão de escopo `@source` (dívida 4 da ADR 0007). Merged via PR #561 (`2646ff1`); encerramento de estado em PR #562.

## 2. Progresso por trilha

| Trilha | % | O que está pronto | Gap principal |
|---|---:|---|---|
| Fundação, workspace e gates | 100% | crates, toolchain pinado, CI path-aware (light/heavy), 4 gates SDD, secrets, supply chain (`deny`/`audit`) | — |
| Domínio canônico e portas | ~95% | 10 estados, `PathStatus`, portas RPITIT, classificação, staleness, geração, lifecycle, `StatusService` em lotes | contrato de status upstream real (`/vfs/file-status`, issue #8779 do rclone) segue `[NV]` — os dois parsers existem e passam 20/20 em fixtures |
| Adaptadores RC | ~95% | HTTP loopback/Basic auth/5 s, fork+upstream 20/20, chunked, CRUD + mount/unmount de remotes, `/mount/listmounts`; testes reais vs `rclone rcd` rodam no CI-heavy (`--ignored`) e a janela Tauri real é exercitada pelo smoke na CI | comportamento contra daemon upstream real em produção segue `[NV]` |
| Persistência de preferências | infra 100%; fiação no app 0% | `FileStateStore` (atômico, `0o600`, rejeita chaves estranhas), `PathValidator` (40 saltos de symlink), `SecureFileCreator`, proptest — tudo em `libs/infra`, **sem uso pelo app Tauri** | a GUI persiste só o tema (e a dispensa do setup, ADR 0006) em `localStorage` — store não fiado por decisão registrada na ADR 0008 (`vfs-observatory-theme`); fiação só com consumidor novo (ADR 0008) |
| P1 — Painel | ~95% (Linux) | pipeline de status ponta a ponta (RC → `HttpRcClient` → `parse_contract` → `StatusService` → `StatusDto` → store → UI), shell VFS Observatory, espectro/filtros, auto-refresh 2 s single-flight, `?paths=`, descoberta automática (`discover_paths`), timestamp por arquivo, foco acessível no erro, aviso FR-007, tema claro/escuro, guia `/design-system`; R4-1 (P1+P3 desktop Linux) **aprovado pelo SWE em 2026-12-09 com ressalva** | R4 completo formal (evidence-first); leitor de tela real (axe executada no ciclo 147, zero violações) |
| Design system | implementado; R4/a11y pendente | tokens MDMV, temas, 10 estados com texto+ícone+tom, componentes, guia vivo, `PRODUCT.md`/`DESIGN.md`, capturas; auditoria axe executada (ciclo 147, zero violações após 5 fixes WCAG 2.5.3); Tailwind v4 fundação + ponte `@theme` + adoção piloto pixel-idêntica (ciclos 152–153) | `validate.md` da spec 002 com **R4 não emitido** (evidence-first, assinatura SWE); utilities adotadas no `TransfersPanel` (ciclo 177); demais painéis de operação + shadcn/`cn()` pendentes — lucide ligado no ciclo 181 (base `Icon.svelte`); dívida 4 da ADR 0007 em migração |
| P2 — Overlays | Linux ~100%; multipataforma ~40% | projeção efêmera TTL (ADR 0005) + payload Python embutido (script + 6 SVGs + 24 PNGs sized) para Nautilus/Nemo/Caja, plugins C++ do Dolphin (overlay + ações) construídos em container na CI e embarcados no `.deb` e no `.rpm` com hash conferido (base do container `fedora:44` — o achado `Qt_6.12` do ciclo 149 foi resolvido por construção na spec 007, ciclos 164–165; carga do plugin em janela Dolphin real segue `[NV]`), broker Unix de ações lite (spec 005: refresh + link público gated, sem credencial no plugin), detecção de capacidade e instalação per-user | Explorer (Windows) e Finder Sync (macOS): 0%; carga do `.so` embarcado em janela Dolphin real em máquinas variadas `[NV]` (install/símbolos provados em Fedora 44/45, ciclos 149/164) |
| P3 — Remotes | ~95% | CRUD, lifecycle via `/mount/listmounts`, conectar/desconectar (`mount_remote`/`unmount_remote`), reconexão FR-018 (invalida status sob o mount ao desconectar; refresh imediato ao conectar), validação de nome, erros fixos sem segredo | R4-1 já aprovado com ressalva; mount FUSE real provado neste host (lab ciclo 148); cenários contra remote de nuvem real seguem `[NV]` |
| Paridade máxima (spec 006) | **12/12 — fechada** | broker download-copy (ciclo 126), comandos Tauri + picker no app (ciclo 127), itens de menu nos shells (ciclo 128), painel de transferências/cota (ciclo 142), testes de paridade (ciclo 143) e labs de cópia click-through nos dois managers (ciclo 155) mergeados | — (converge registrado; R4 formal segue pendente por decisão evidence-first) |
| P4 — Android | 0% | — | `DocumentsProvider`/SAF, projeto Kotlin, ponte de status, testes de dispositivo; venue de emulador headless provada via runner gratuito (ciclo 151); projeto Kotlin/toolchain ainda inexistentes |
| Validação e release | ~65% | gates locais + CI-heavy com probes (smoke de janela real, instalação limpa em container, latência formal), workflow de regressão tripla (SC-008, semanal/dispatch), `.deb`+`.rpm` instaláveis com payload completo, mecanismo de release provado em seis promoções (0.0.4→0.0.9; gate por formato desde a spec 007), `validate.md` das sete specs e `release.md` das sete (spec 003 com R4+R7 emitidos); labs R$0 executados: axe (147), FUSE real (148), matriz Qt/KF (149), runners Win/mac (150), emulador Android (151); CHANGELOG sincronizado até `0.0.9-alpha` (ciclos 146/157/165/169/173/176) | R4 formal pendente nas specs 002/004/005/006/007 (+ completo da 001), evidence-first — restante é runtime/consolidação (fix broker `sun_path` `[INF]` macOS, portabilidade Windows, runtime Qt descendente); R7 só na 003; próximos bumps = decisão SWE por promoção |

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

**Atualização 2026-12-13 (leitura, não marcação):** desde a baseline, entraram por specs próprias e ciclos mergeados — overlays Linux completos + projeção/broker (specs 003–005; substitui a arquitetura prevista em T020–T025, cujos arquivos como escritos — ex.: `tests/contract/overlay_windows_explorer.rs`, `libs/domain/tests/overlay_decision_proptest.rs` — não existem), conectar/desconectar + reconexão FR-018 (T031), script e suíte de regressão (T038), descoberta automática de entradas e integração real com `rcd` na CI. Permanecem intocadas como escritas: adaptadores Windows/macOS (T023/T024), Android/SAF (T033–T036) e o painel egui de T018 (substituído pela GUI Tauri, desvio registrado). `tasks.md` das specs 001/002 continua com 0 `[x]` por disciplina de evidência — a divergência é de bookkeeping, não de código. Na spec 006, leitura de 2026-12-13T18:19Z: 12/12 marcadas — spec fechada no ciclo 155 (T012 labs + gate completo; converge registrado). Spec 007: 6/6 marcadas e fechada nos ciclos 164–165 (`.rpm` no release + gate por formato; `converge.md` registrado).

**Estimativa revisada (2026-12-14):** escopo Linux do produto ~96–97% (faltam utilities Tailwind nos painéis restantes — `TransfersPanel` adotado no ciclo 177 —, shadcn/lucide/`cn()`, assinaturas formais de R4 e os `[NV]` de runtime); promessa multiplataforma completa ~60% por superfície (1/4 plataformas — Linux —; 4/4 gerenciadores Linux entregues contra 3/3 do SC-002; Windows, macOS e Android a 0%). Em 2026-12-05 a leitura era ~52% por tarefa e ~35% por superfície.

Desvios de implementação que não contam como pendência: o código vive em `libs/domain/src/model.rs` e `service/*.rs` (não em `model/`), e o painel egui de T018 (`apps/status-bar/`) não foi construído — a GUI Tauri cobre o caso de uso.

## 4. Fases

### M0 — Fundação (concluída)
Workspace Aroeira adaptado, toolchain 1.100.0, `verify.sh`, CI, gates SDD, fixtures de contrato, crates `rclone-domain`/`rclone-infra`.

### M1 — P1 Painel (quase concluído no Linux, ~95%)
Concluído: modelo canônico, `StatusService` (classificação, lote, retry limitado, present-current), pipeline RC real ponta a ponta exercitado na CI (integração permanente vs `rclone rcd`, descoberta automática, smoke de janela Tauri real, probe formal de latência), shell VFS Observatory com auto-refresh de 2 s, espectro/filtros, estados degradados, tema claro/escuro e guia `/design-system`.
Falta: R4 completo formal (o R4-1 de P1+P3 já foi aprovado pelo SWE com ressalva); leitor de tela real (axe executada no ciclo 147 com zero violações).

### M1.5 — Design system VFS Observatory (implementado; R4/a11y pendente)
Tokens MDMV (dark/light), tipografia Noto, double-bezel, componentes, dez estados canônicos, guia vivo `/design-system`, `PRODUCT.md`/`DESIGN.md`, capturas. Pendente: R4 da spec 002 (`validate.md` existe, aprovação não emitida — evidence-first; axe executada no ciclo 147), utilities nos demais painéis + shadcn/lucide/`cn()` (fundação e piloto pixel-idênticos nos ciclos 152–153; primeiro painel operacional adotado no ciclo 177).

### M2 — P2 Overlays (Linux concluído; Windows/macOS não iniciados)
Concluído no Linux: projeção efêmera com TTL lida em O(1) pelos plugins, payload Python embutido por `include_bytes!` (precedência override-completo-ou-erro-fixo, PNGs sized para o Nautilus), plugins C++ do Dolphin (emblemas + ações) com build em container na CI/release (base `fedora:44`) e staging com hash no `.deb`/`.rpm`, broker de ações lite no app (refresh + link público gated), detecção de capacidade e instalação/remoção per-user pela GUI.
Falta: Explorer (Windows) e Finder Sync (macOS) — sem venue neste host; carga do `.so` do Dolphin em **janela Dolphin real** em Qt/KF variado `[NV]` (install/símbolos provados em Fedora 44/45 — matriz ciclo 149 + spec 007 ciclos 164–165; o achado `Qt_6.12` foi resolvido construindo na base mais antiga).

### M3 — P3 Remotes (quase concluído, ~95%)
Concluído: CRUD no `HttpRcClient`, lifecycle via `/mount/listmounts`, criação/remoção/edição pela GUI, conectar e desconectar (`mount_remote`/`unmount_remote`), reconexão FR-018 consolidada (invalidação sob o mount + refresh imediato, com testes unitários e e2e).
Falta: cenários contra remote de nuvem real seguem `[NV]` (mount FUSE real provado neste host no lab do ciclo 148); R4-1 já aprovado com ressalva.

### M4 — P4 Android (não iniciado, 0%)
Falta: `apps/android/provider`, `DocumentsProvider` mínimo sobre `StatusSource`, mapeamento de estado, aviso sem provedor, testes Kotlin — e toolchain/projeto Android (venue de emulador headless já provada no ciclo 151; device físico segue `[NV]`).

### M5 — Hardening e validação (substancial, ~60–70%)
Concluído: segurança de path/symlink, `0o600`, matriz bind/auth, secrets, supply chain, 10k em lotes, CI-heavy com integração real vs `rcd`, smoke de janela, instalação limpa em container, latência formal, workflow de regressão tripla.
Falta: R4 formal das specs 002/004/005/006/007 (+ completo da 001; SWE, evidence-first), runtime Windows/macOS/Android (venues provadas nos ciclos 150–151; fixes de portabilidade pendentes), e os itens `[NV]` de compatibilidade em runtime.

### M6 — Release (mecanismo provado em release real)
Provado `[EV]` em seis promoções (2026-12-13/14): da `v0.0.4-alpha` (run 49048840390, `.deb` inspecionado) à `v0.0.9-alpha` (run 49394309588, `.deb`+`.rpm` verificados via `gh release view`), cada uma = bump sincronizado nos 3 sítios + CHANGELOG → merge da promoção `dev→main` pelo SWE → `release.yml` (tag de `tauri.conf.json`; desde a spec 007, gate por formato `.deb`/`.rpm` com build antes de criar a release). Tags do produto: `v0.0.1-alpha`…`v0.0.9-alpha`.
Falta: nada no mecanismo — repetibilidade provada em seis promoções; próximos bumps/publicações seguem decisão SWE a cada promoção com mudança releasável (CHANGELOG obrigatório pelo assess `auto-release-main`); formalizar R7 por spec segue pendente (só a spec 003 tem R7 emitido). O tag `v0.1.0` existente é do legado Python. `README.md` raiz ainda descreve o legado Python/GTK — README de produto é pendência documental conhecida.

## 5. Próximos passos 80/20

1. **Merge deste PR do ciclo 178** (atualização de AGENTS/OBJETIVO/ROADMAP) para `dev` — o #562 já foi mergeado (`5e51472`), encerrando o ciclo 177. Nenhuma promoção pendente (`main` é ancestral de `dev`, exit 0; topo de `dev` já reconciliado); a próxima promoção só nasce quando `dev` tiver mudança releasável — com bump + entrada de CHANGELOG no mesmo PR (política do assess `auto-release-main`).
2. **R4 evidence-first (decisão SWE)**: evidência já produzida — axe (147), FUSE real (148), matriz Qt/KF com achado `Qt_6.12` (149), venues Win/mac/Android provadas (150–151); emissão depende de consolidar o restante de runtime (broker `sun_path` `[INF]` macOS, portabilidade Windows `cfg(unix)`, runtime Qt descendente) e de nova decisão do SWE sobre os `validate.md` das specs 002/004/005/006 (+ R4 completo da 001 e R4 da 007; a 003 já tem R4+R7).
3. **Migração Tailwind (decisão SWE: ligar de verdade)**: fundação + ponte `@theme` + adoção piloto no `/design-system` entregues (152–153, pixel-idênticos); feito desde então: utilities no `TransfersPanel` (ciclo 177, PR #561); próximos: utilities nos demais painéis de operação, shadcn-svelte/`cn()`/lucide e decisão de escopo `@source` (dívida 4 da ADR 0007 sai por implementação). A dívida 5 (pins exatos do Tauri) permanece registrada na ADR.
4. **Persistência (decidido 2026-12-13)**: ADR 0008 registra a exceção controlada — tema (e a dispensa do setup, ADR 0006) em `localStorage` são o estado persistido real da GUI; `FileStateStore` fica como capacidade de biblioteca até feature precisar persistir além do tema (gatilho na ADR).
5. **Windows/macOS e Android (implementação deferida; venue R$0 provada)**: runners gratuitos e emulador exercitados (150–151) com achados localizados (broker `sun_path` `[INF]`, portabilidade `cfg(unix)`); assess/implementação por plataforma só com a fatia aprovada — fora dela, permanecem `[NV]`, não estimativa.
6. **Spec 006 (paridade)**: **fechada (12/12)** no ciclo 155 — labs de cópia nos dois managers + gate completo + `converge.md`; resta apenas o R4 formal (item 2).

## 6. Riscos e dependências

- Contrato upstream do rclone (issue #8779) segue `[NV]`; o desenho de dois adaptadores (fork/upstream) é a mitigação, não uma garantia.
- Topologia saudável neste momento (`main` ancestral de `dev`, exit 0); cada merge de promoção pelo SWE exige nova reconciliação `main → dev` antes da promoção seguinte.
- Sem device físico Android nem toolchain/projeto confirmados neste host (emulador headless provado via runner gratuito no ciclo 151): P4 só é executável como ciclo próprio com scaffold.
- Sem venue Windows/macOS neste host: overlays dessas plataformas não têm como ser provados aqui.
- Carga do `.so` do Dolphin em janela Dolphin real em máquinas variadas segue `[NV]` (install/símbolos provados em Fedora 44/45; proveniência do payload entregue resolvida: build hasheado na base mais antiga `fedora:44` + staging conferido nos dois formatos).
- `verify.sh` não cobre o crate Tauri; o CI-heavy cobre. Gate raiz verde não significa app instalável.
- Divergência de bookkeeping: `tasks.md` das specs 001/002 com 0 `[x]` apesar do código mergeado — não tratar a lista como backlog de código nem marcá-la sem `[EV]` por tarefa.
- Branches preservadas como não mescladas: `pr181` (local) e `origin/revert-156-feature/015-rc-client` (remota); não apagar sem decisão.

## 7. Definição de pronto

O projeto estará completo quando: P1–P4 funcionarem nas quatro plataformas e três gerenciadores Linux; SC-001–SC-008 tiverem evidência datada; R4 aprovado; R7 com SemVer/changelog/rollback; instalação limpa e regressão tripla verdes; release/deploy aprovados por humano. Até lá, nenhuma marcação de T### ou declaração de "completo" é válida. No recorte Linux já entregue, o mecanismo de release está provado em seis promoções (0.0.4→0.0.9); o restante é formal/runtime: assinaturas de R4 (evidence-first; specs 001-completo/002/004/005/006/007), utilities Tailwind nos painéis restantes + decisão lucide/shadcn/`cn()`, e os `[NV]` acima (fork real no app, janela Tauri/Dolphin reais, remote de nuvem real).
