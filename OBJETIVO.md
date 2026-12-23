# OBJETIVO — rclone-desktop-integration

**Natureza:** satélite da MDMV Dark Factory. Documento de produto, subordinado a `.specify/memory/constitution.md`, `../../STACK_TECNOLOGICA_MDMV.md`, `specs/001-rclone-desktop-integration/spec.md` e aos ADRs 0001–0008.
**Atualizado em:** 2026-12-18 (nota de estado no §9; os textos de 2026-12-15/16 ficam preservados).

## 1. Propósito em uma frase

Dar ao usuário de `rclone` a experiência "OneDrive/Google Drive": ver, no painel e nos ícones do gerenciador de arquivos, se cada arquivo está local, remoto, parcial, pendente ou em upload — em Linux, macOS, Windows e Android — sem duplicar o estado operacional do rclone e sem exigir CLI.

## 2. Problema e usuário

O `rclone` resolve transporte e cache VFS, mas não oferece uma apresentação nativa do estado por arquivo. O usuário precisa interpretar respostas RC ou o terminal para saber se pode trabalhar offline. O produto-alvo é esse usuário em desktop e Android, não o operador de servidor.

## 3. Objetivo mensurável

| História | Resultado observável | Requisitos |
|---|---|---|
| P1 — Painel | estado canônico por arquivo, atualizado em ≤ 5 s (p95), UI responsiva | FR-001–FR-004, FR-014–FR-019, FR-022; SC-001, SC-007 |
| P2 — Overlays | mesmo estado no Explorer, Finder, Nemo, Nautilus e Dolphin, ≤ 5 s, sem varredura por arquivo | FR-005–FR-007; SC-002, SC-003 |
| P3 — Remotes | listar, adicionar, editar, remover, conectar e desconectar pela GUI, sem expor segredo | FR-010–FR-013; SC-005, SC-006 |
| P4 — Android | arquivos via `DocumentsProvider` (SAF), cache abrível, estado de upload, sem root/mount nativo | FR-020, FR-021; SC-002 |

Contrato de status: os dois formatos (fork `paths`/`statuses`; upstream `status`/`percentage`) convertem para o mesmo modelo; 20/20 casos de conformidade em ambos (FR-008/FR-009; SC-004).

## 4. Escopo

**Dentro:** domínio Rust puro, adaptadores RC/armazenamento, painel Tauri 2 + Svelte 5 (incl. painel de transferências/cota entregue via spec 006), overlays por SO, ações de menu via broker Unix acionadas no app e executadas pelo rclone via RC (atualizar, link público gated, copiar para local, montar/desmontar remotes), SAF Android, preferências locais, testes determinísticos e gates.
**Fora:** backend, login de usuário, banco local, telemetria, sincronização entre dispositivos, montagem nativa no Android, e transferência/mount **próprios** (quem transfere e monta é o rclone; o app apenas aciona via RC autenticado em loopback).

## 5. Invariantes de produto (não negociáveis)

1. Todo estado de arquivo passa por uma única porta (`StatusSource`); a apresentação nunca fala com RC/config do rclone.
2. Estado operacional (remotes, cache, uploads) pertence somente ao rclone; `StateStore` grava apenas `Preference`. (Realidade de 2026-12-12: o store existe em domínio/infra, mas o app Tauri ainda não o fia — a GUI persiste só o tema (e a dispensa do setup, ADR 0006) em `localStorage`; decidido por entrevista do SWE em 2026-12-13 e registrado na ADR 0008 (exceção controlada, precedente ADR 0005); fiar o store só com consumidor novo.)
3. RC em loopback; bind não loopback sem autenticação é recusado antes de qualquer I/O.
4. Nenhum segredo em log, erro, relatório ou arquivo legível; credenciais com permissão restrita.
5. Preferências com escrita atômica `0o600`; sem SQLite, Postgres, ORM ou IdP neste cliente.
6. Contrato de status é trocável por configuração externa; o formato fork não é congelado como final.
7. Paths fora do mount são `Unmanaged`; symlinks só são seguidos se o destino estiver dentro do mount.
8. Diretórios grandes usam lotes (≤ 1 consulta por 50 entradas; ≤ 4 consultas por ciclo em 10k/200).

## 6. Critérios de sucesso

- SC-001/SC-003: p95 ≤ 5 s entre mudança no VFS e painel/overlay.
- SC-002: 4/4 plataformas e 3/3 gerenciadores Linux cobertos por contrato.
- SC-004: 20/20 casos nos dois contratos.
- SC-005: instalação limpa até primeiro estado real ≤ 10 min (mediana), ≥ 90% sem intervenção.
- SC-006: 100% das conexões em loopback/autenticadas; zero segredos encontrados.
- SC-007: 10k entradas / 200 visíveis com p95 ≤ 5 s e ≤ 4 consultas por ciclo.
- SC-008: três execuções consecutivas da regressão sem regressão funcional.

## 7. Anti-metas (o que este projeto nunca fará)

- Não será um cliente de sincronização nem um provedor de mount: não transfere arquivos por si nem cria FUSE — dispara as operações via RC e quem executa é o rclone; não substitui o rclone.
- Não duplicará estado operacional em banco local, nem introduzirá SQLite/Postgres/ORM/IdP no cliente.
- Não armazenará, exibirá ou registrará credenciais em claro.
- Não aceitará RC exposto fora de loopback sem autenticação.
- Não deixará painel, overlay ou SAF consultarem RC ou config do rclone diretamente.
- Não tratará o contrato do fork como estável nem exigirá mudança de apresentação quando o upstream mudar.
- Não fará varredura por arquivo em diretórios grandes.
- Não terá backend, login, telemetria de usuário final ou sincronização entre dispositivos nesta feature.
- Não usará o legado Python/GTK (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`) como runtime de produto.
- Não promoverá `dev → main`, release ou deploy de forma autônoma: decisão humana.

## 8. Autoridade e estado

Autoridade, da maior para a menor: constituição → stack MDMV → `spec.md`/`plan.md` → ADRs → `AGENTS.md`. O estado corrente e os gaps estão em `ROADMAP.md`; evidência em `.specify/validations/rclone-desktop-integration/evidence.md`. `[EV]` = comando + saída + data; `[NV]` = não verificado; nunca promover `[NV]` por inferência.

## 9. Estado verificado e o que falta (2026-12-15)

**Atualização 2026-12-22 [EV, pós-`fetch` + `gh`]:** `dev = c3be7f0` com CI-heavy verde (run 51135574891); última release `v0.0.16-alpha` (2026-12-19, `.deb`+`.rpm`) e `origin/main = 0eac0df` não é ancestral de `dev` (reconciliar antes da próxima promoção). Desde a leitura de 2026-12-15, as specs 013–023 foram convergidas (saúde do VFS por mount, opções de montagem, unmount seguro, histórico de transferências, persistência de mounts, formulário dinâmico de remote, descoberta de capacidades, navegador de remote, ferramentas read-only + revogação de link público, bwlimit em runtime, lote de verificação) e a escrita SAF no Android (012) foi validada no device 2201117TY; o `:app` Android instalável e o status de remote de nuvem pelo produto (#723) também foram provados. Seguem pendentes: Explorer/Finder Sync (Windows/macOS), UI de status por arquivo no Android (defer com gatilho), distribuição do app Android, exploração manual completa com leitor de tela, Dolphin em máquinas/temas/Qt variados e o contrato upstream real do rclone. R4 foi emitido nas specs 002/004/005/006/007 (2026-12-17) e completo na 001 (2026-12-19); R7 foi unificado no release train (2026-12-19) [EV 2026-12-22, leitura dos `validate.md`/decisão registrada].

**Atualização 2026-12-18 [EV, pós-`fetch`]:** `origin/dev = a0a9fc6`, `origin/main = 8e48b64` (`v0.0.12-alpha`, 2026-12-17, `.deb`+`.rpm` conferidos via `gh release view`); `main` não é ancestral de `dev` (1/44) e o PR #657 faz a reconciliação. O Android (P4) deixou de ser 0%: provider SAF read-only em `apps/android/` (Kotlin/Gradle, `:provider`), 44 testes JVM/Robolectric + 3 instrumentados, AAR multi-ABI do fork com SHA pinado, ponte gomobile/RPC in-process provadas no device e `openDocument` por proxy FD em chunks; o mapeamento canônico tem `libs/domain/src/android.rs` como contrato de referência e `SafStatusMapper` como espelho testado. Decisão C3 (2026-12-17): engine Go in-process no provider; status por arquivo no Android fica `defer` com gatilho mensurável até o fork expor status sem mount. Seguem pendentes: app Android instalável (só a library existe), escrita e UI de status Android, Explorer/Finder Sync (0%), R4 completo da 001 (os R4 de 002/004/005/006/007/010 foram emitidos em 2026-12-17 com ressalvas nomeadas), R7 por spec (só a 003 tem) e os `[NV]` de runtime.

**Correção 2026-12-18 [EV, pós-#695/#696, leitura git/GitHub]:** `v0.0.13-alpha` foi publicada (13:51Z, `.deb`+`.rpm`; `origin/main = 2bc6c45`) e a topologia foi reconciliada (#693, `main` volta a ser ancestral de `dev`). O módulo Android `:app` instalável (Activity que mostra o que o engine vê, empacotando `:provider` e o engine Go) foi mergeado (#696, 18:14Z) e a DocumentsUI interativa foi provada no device no ciclo 236 (#695; `.specify/validations/android-documentsui-236/`) — a frase "app Android instalável (só a library existe)" acima fica superada. Escrita e UI de status por arquivo no Android seguem pendentes; as demais pendências (Explorer/Finder Sync, R4 completo da 001, R7 por spec, `[NV]` de runtime) permanecem.

**Decisões 2026-12-19 [TRANS, SWE]:** R4 completo da 001 aprovado com ressalvas nomeadas (registro em `.specify/validations/rclone-desktop-integration/validate.md`); R7 do produto = release train (release.md por spec encerrados como superseded; a 003 mantém o único R7 por spec); overlays Windows/macOS em defer formal com gatilho de venue; escrita Android vira spec própria; `[NV]` do fork fechado no cliente contra o fork real + daemon real (`.specify/validations/fork-contract-real-daemon/`); `.specify/queue/` (ledger local gitignored) excluído do scan de segredos. Release corrente `v0.0.14-alpha`; contagens no fonte: 50 JVM + 7 instrumentados `@Test`.

**Atualização 2026-12-22 (pós-#789; release `v0.0.17-alpha`) [EV, `git` + `gh`]:** `dev = origin/dev = f9d0202`, `origin/main = 5223ee9` (promoção #789; `main` 1 à frente de `dev` → reconciliar antes da próxima), nenhum PR aberto, nenhum worktree extra e CI verde no head de `dev` (run 51232142327). Release corrente `v0.0.17-alpha` (pré-release, `.deb` + `.rpm` conferidos via `gh release view`), o que supersede a nota acima que ainda dizia não existir a 0.0.17. O que falta não mudou de natureza: Explorer (Windows) e Finder Sync (macOS), UI de status por arquivo e distribuição do app Android, exploração manual completa com leitor de tela, Dolphin em máquinas/temas/Qt variados, contrato upstream real do rclone e as assinaturas R4/R7 por spec que ainda faltem (R7 unificado no release train em 2026-12-19).
**Superado em 2026-12-18:** `v0.0.13-alpha` publicada (tag 13:51:08Z, `.deb`+`.rpm`); `origin/main = 2bc6c45`, `origin/dev = 47e0f7c` e a topologia `main ⊂ dev` foi restaurada pelo #693; contagens atuais de teste: 50 JVM + 5 instrumentados. O bloco acima fica como histórico datado.

**Atualização 2026-12-16 [EV, pós-`fetch`]:** os fatos de git/release abaixo são de 2026-12-15 e ficam preservados como histórico. Leitura atual: `origin/main = 26a99f1` (promoção #630; `v0.0.10-alpha` e `v0.0.11-alpha` publicadas, a última com `.deb`+`.rpm` conferidos via `gh release view`); `origin/dev = 745e124` (3 commits de docs à frente de `main`; `main` não é mais ancestral de `dev` → reconciliação `main→dev` antes da próxima promoção); checkout local `dev = 753a3d3`, 40 commits atrás de `origin/dev`. Entregue desde a leitura: setup zero-terminal + wizard OAuth (spec 010, ciclos 196–197, PRs #621/#623) e reconciliação/inventário do backlog legado (ciclos 198/200). Seguem pendentes: P4 Android, overlays Windows/macOS, R4 formal (002/004/005/006/007 + completo da 001 + 010; o `validate.md` da 010 existe e está aprovado com ACR, falta a emissão formal) e os `[NV]` de runtime.

- **Git/topologia `[EV 2026-12-15T13:54Z, pós-fetch]`**: `origin/dev` = `dev` local = `97f9889` (merge do PR #583, fechamento do ciclo 185; inclui ciclos 178–185); `origin/main = dfb36d7` (promoção #557 pelo SWE, 2026-12-14T21:13:47Z, **inalterada** — nenhuma promoção desde então, ciclos 178–185 ainda não releasados) **é** ancestral de `dev` (exit 0; `main...dev = 0 58`). Worktrees: principal (`dev` sincronizado com `origin/dev`) e `186-overlay-hosts-tailwind` (branch `feature/186-overlay-hosts-tailwind`, **em andamento** — suja às 13:54Z, commit `6486f5f` às 14:01:23Z + PR #584 aberto; não mergeada, não conta como entregue); sem stash; working tree principal: às 13:54Z suja apenas pela atualização documental desta sessão (`AGENTS.md`/`ROADMAP.md`/`OBJETIVO.md`); limpa após a abertura deste ciclo, exceto o untracked pré-existente `-.en.vtt`. PRs abertos na re-leitura pós-14:01Z: **#584 (ciclo 186) e #585 (este ciclo)** — era nenhum às 13:54Z; CI: últimos 15 runs `completed/success` (head `97f9889`, run 49553467437). Releases do produto seguem `v0.0.1-alpha`…`v0.0.9-alpha` (última: run 49394309588, `.deb`+`.rpm` inspecionados via `gh release view`). Preservadas intactas: `pr181` (local) e `origin/revert-156-feature/015-rc-client` (remota). A leitura de 2026-12-14 (ciclos 164–177) está superseded por esta.
- **Suítes/gates `[EV]`**: o gate local `verify.sh` (fmt → clippy pedantic → nextest → deny/audit → suíte Python do Nautilus pinada em 34 testes → gates SDD → npm ci → svelte-check → vitest → playwright → secrets) e o job CI-heavy (que acrescenta crate Tauri, testes reais vs `rclone rcd`, smoke de janela Tauri real, build/staging dos plugins Dolphin, instalação limpa em container e latência formal) estão verdes no head atual pelos runs citados. Contagens finas por suíte desta data não são consolidadas aqui — a evidência carregada é o CI no head exato, não um número local reexecutado. (A última contagem consolidada neste documento, do ciclo 038, está superseded.)
- **Funciona hoje (código mergeado + testes + CI verde no head)**: painel P1 completo com dez estados, filtros, espectro, auto-refresh de 2 s single-flight, `?paths=`, descoberta automática de entradas, timestamp por arquivo, foco acessível, tema claro/escuro e guia `/design-system`; painel de transferências completo contra o daemon real — velocidade/ETA por linha, botão Parar inline por job vinculado e seção **Falharam** para cópias assíncronas terminadas com erro (ids retidos na sessão, sem expor texto do daemon) (ciclos 142/167–175; releases 0.0.7–0.0.9); auditoria axe com zero violações nas superfícies auditadas (ciclo 147) — com pipeline real RC→domínio→DTO→UI exercitado na CI contra `rcd` real; contratos fork/upstream 20/20 em fixtures; remotes P3 completos na GUI (listar, criar, editar parâmetros, remover, conectar, desconectar) com reconexão FR-018 (invalidação sob o mount ao desconectar + refresh imediato ao conectar) testada em unitários e e2e; **overlays Linux completos**: projeção efêmera com TTL lida em O(1), payload Python embutido no binário (script + 6 SVGs + 24 PNGs sized) instalado per-user para Nautilus/Nemo/Caja, plugins C++ do Dolphin (overlay + ações) construídos em container na CI/release e embarcados no `.deb` e no `.rpm` com hash conferido (build na base `fedora:44`, spec 007), broker Unix no app servindo ações lite (atualizar listagem + copiar link público gated) sem credencial no plugin; menu de cópia provado por labs containerizados nos dois managers com click-through ao broker fake (ciclo 155, fechando a spec 006 em 12/12); `.deb` instalável com payload completo, workflow `release.yml` asset-gated; tags do produto até `v0.0.9-alpha`, seis releases reais publicadas e inspecionadas (0.0.4 run 49048840390 → 0.0.9 run 49394309588, esta com `.deb`+`.rpm`); fundação Tailwind v4 + ponte `@theme` + adoção piloto (ciclos 152–153), utilities no `TransfersPanel` (177), `OverlaySetup` (182), `StateSpectrum` (183), `StatusTile` (184) e `PathManager` (185) — cada adoção com prova pixel-a-pixel AE=0 nos temas/fixtures do ciclo —, `lucide-svelte` ligado atrás da API de `Icon.svelte` (181; troca para `@lucide/svelte` só com mudança no documento de stack) e ETA humanizado no painel de transferências (180); restam utilities em `StatusBar`/`RemoteManager`/`OverlayHosts`/`OverlayNotice` (186 em andamento em worktree, não mergeado) e `shadcn-svelte`/`cn()` ainda não ligados (dívida 4 da ADR 0007).
- **P1 — falta pouco**: R4 completo formal (o R4-1 de P1+P3 desktop Linux foi **aprovado pelo SWE em 2026-12-09 com ressalva**) e exploração manual completa com leitor de tela em outras rotas (axe, contraste, 320 px e sessão Orca no painel julgadas compreensíveis pelo SWE estão em `[EV]` desde 2026-12-16; ver `.specify/validations/a11y-audit/`). Consulta real ponta a ponta e p95 já são exercitados pelos probes da CI-heavy.
- **P2 — falta**: Explorer (Windows) e Finder Sync (macOS) — 0%, sem venue neste host; carga do `.so` do plugin de overlay do Dolphin em janela Dolphin real **provada neste host** em 2026-12-16 (Fedora 44, Dolphin 26.12, KF6 6.33, Qt 6.11.3; `dolphin_overlay_validate.sh --gui`, evidência em `.specify/validations/dolphin-gui-load/`), com o plugin de ações no menu, temas e list view ainda `[NV]`, e máquinas variadas `[NV]` (install/símbolos provados em Fedora 44/45; o achado descendente `Qt_6.12` do ciclo 149 foi resolvido construindo na base mais antiga, spec 007). No Linux (Nautilus, Nemo, Caja, Dolphin), P2 está implementado e provado por unitários, labs versionados e build/staging na CI — a perna Linux do SC-002 (3/3) está superada.
- **P3 — falta**: mount FUSE real **provado neste host** (lab do ciclo 148: leitura, escrita com write-back e desmontagem limpa); remote de nuvem real acessível e montável read-only em 2026-12-16 (OneDrive; rclone stock e 1.76.1); a consulta de status do produto contra ele segue `[NV]` porque `/vfs/file-status` é do fork; o fluxo de reconexão (FR-018), antes pendente, está implementado e testado.
- **P4 — falta tudo**: `DocumentsProvider`/SAF, projeto Kotlin, ponte de status e testes de dispositivo — 0%; venue de emulador headless provada via runner gratuito (ciclo 151), sem projeto Android ainda.
- **Validação/release — falta**: emissão formal do R4 das specs 002/004/005/006/007 (+ R4 completo da 001) segue **evidence-first** por decisão do SWE — axe executada (147) e FUSE real provado (148); restam runtime/compatibilidade em máquinas variadas (matriz provada em 149; `Qt_6.12` resolvido por construção na spec 007) (os `validate.md` existem para as oito specs; spec 001 tem R4-1 aprovado com ressalva e R4 completo pendente, spec 003 tem R4 aprovado com ressalvas + R7 e spec 008 tem veredito aprovado no ciclo 179 — todos `[EV]` nos artefatos; R4 segue não emitido nas specs 002/004/005/006/007). Bumps sincronizados e releases publicadas/inspecionadas até `v0.0.9-alpha` (seis promoções, 2026-12-13/14; CHANGELOG obrigatório por promoção — assess `auto-release-main`; gate por formato `.deb`/`.rpm` desde a spec 007). Regressão tripla (SC-008) com workflow/suíte versionados `[EV]`; instalação limpa com perna provada (ciclo 049 + probe CI-heavy), demais plataformas `[NV]`. O tag `v0.1.0` é do legado Python, não deste produto.
- **Contagem de tarefas (bookkeeping)**: spec 001 com 0/40 `[x]` e spec 002 com 0/20 `[x]` apesar do código mergeado — marcar exige `[EV]` por tarefa ou autorização do operador; specs 003/004/005 estão 7/7, 8/8 e 12/12; spec 006 (paridade) está **fechada em 12/12** (T012 labs+gate no ciclo 155; `converge.md` registrado); spec 007 (instaladores) está **fechada em 6/6** (ciclos 164–165); spec 008 (README de produto) está **5/5** (ciclo 179, `validate.md` aprovado no ciclo). Leitura de produto (2026-12-15): escopo Linux ~97–98%, promessa multiplataforma ~60% por superfície, inalterada (metodologia no `ROADMAP.md` §3).

## 10. Paridade com OneDrive/Google Drive/Dropbox — o que falta (2026-12-14)

**Premissa (não negociável):** paridade de 100% como *produtos de sincronização* não é o objetivo deste satélite e contradiria as anti-metas da §7. O alvo de paridade é a **camada de apresentação/gestão sobre o rclone** — o rclone continua dono de transferência, sync, mount e conta. A análise item a item começou no assess `.specify/assessments/drive-parity-rclone/decision.md` (2026-12-11, `Verdict: go` estreito, 11 itens) e foi refeita no assess mais amplo `.specify/assessments/max-parity-experience-rclone/decision.md` (2026-12-12, `Verdict: go` para a Option B): **14 itens — ADOPT 1, ADAPT 5, DEFER 2, AVOID 1, REJECT 5**. É esta matriz que esta seção segue.

**Já em paridade no escopo entregue (Linux):**

- Emblemas de status por arquivo no gerenciador (disponível local / somente-remoto / parcial / pendente / enviando / erro) — ADOPT, baseline entregue para Nautilus, Nemo, Caja e Dolphin.
- Percentual de upload, filtros e espectro no painel (o equivalente ao "ver progresso/sincronização" dos concorrentes); percentual *dentro do emblema* é AVOID de propósito — emblema é nome de ícone e o número já está no painel.
- Ações no menu do gerenciador: **atualizar listagem** e **copiar link público gated** pelo backend (ADAPT, spec 005 entregue) — sem promessa de expiração, porque o backend não a prova.
- Gestão de remotes pela GUI (listar/criar/editar/remover/conectar/desconectar) como análogo de "conectar conta/pasta" — sem expor segredo.

**Falta, mas é alcançável dentro do produto (ADAPT na matriz nova; exige spec própria por fatia; estado em 2026-12-14 abaixo):**

- **"Baixar cópia para local escolhido"** — ADAPT entregue (spec 006, fechada): verbo de cópia no broker (ciclo 126) e comandos Tauri + picker no app (ciclo 127) já mergeados; itens de menu no Dolphin/Nautilus e o spike formal T001 mergeados no ciclo 128 (PR #490); labs de cópia click-through nos dois managers mergeados na T012 (ciclo 155).
- **Painel de transferências/jobs/stats** — ADAPT entregue no Linux e completo contra o daemon real (ciclos 142/167–175: fila, progresso, velocidade/ETA, cota gated, botão Parar por job — nunca pausar, que não tem primitiva —, seção **Falharam** e cópias concluídas rastreadas por `/job/status`; releases 0.0.7–0.0.9).
- **Cota/uso do remote gated** — ADAPT entregue no painel (ciclo 142, via `operations/about` quando o backend expõe a feature; indisponibilidade é explícita, nunca inventada).
- **Superfícies Windows e macOS**: overlay do Explorer e Finder Sync equivalentes (pernas restantes do SC-002) — venues provadas via runners gratuitos (ciclo 150, com achados de portabilidade); implementação segue deferida por fatia própria.
- **Android (P4)**: `DocumentsProvider`/SAF com estado por arquivo — leitura de 2026-12-14: 0%; venue de emulador headless provada via runner gratuito (ciclo 151), sem projeto Android ainda. **Atualização 2026-12-18:** provider SAF read-only implementado (navegação, `openDocument` por proxy FD para bytes locais/em cache, colunas de estado, disponibilidade fail-closed); o estado por arquivo no Android segue `defer` com gatilho (sem VFS status sem mount) e não há app Android instalável nem escrita.

**DEFER (só reabre com primitiva upstream ou venue):**

- **Versões / atividade / lixeira na UI**: sem list/restore uniforme no RC; só o recorte gated por feature do backend (ex.: cleanup/untrash onde provado) poderia entrar em assess futuro.

**Não é paridade possível sem mudar a natureza do produto (REJECT no assess; §7):**

- **Pin "sempre neste dispositivo"** (Always keep on this device): sem primitiva de retenção no VFS/RC — simulá-lo seria paridade falsa.
- **"Liberar espaço" por arquivo**: `forget ≠ evict`; emular arrisca upload pendente e o cache.
- **Compartilhar por pessoa/permissões e senha; expiração garantida sem prova do backend**: o RC só tem link público; ACL por pessoa é serviço de conta de nuvem, fora do ALVO; expiração só onde o backend a honra.
- **Motor de sync contínuo** (sync seletivo, pausa/retomada, resolução de conflitos): é outro produto — sync-ownership foi rejeitado pelo repo; o motor é o `rclone` (ex.: `bisync` sob demanda/agendado) fora desta GUI, e pausa de transfer não tem primitiva.
- **Serviços de conta dos fornecedores**: identidade/login, busca em nuvem indexada, web app, colaboração/coautoria/comentários, notificações — camada de serviço das nuvens, explicitamente fora (§4/§7). (Cota *exibida* via `about` gated é ADAPT acima; cota como serviço de conta fica aqui.)
- **Daemon/tray** para manter ações vivas com o app fechado: vedado pelo desenho (broker vive com o app; sem app, sem menu).

**Leitura de fechamento:** na matriz vigente (max-parity, 14 itens), estão entregues no Linux: o ADOPT de emblemas, os 2 ADAPT do lite (refresh/link público) e os ADAPT da spec 006 já executados (cópia p/ local escolhido, painel de jobs/stats, cota gated — T001–T011 executadas e labs completos da T012 entregues (ciclo 155) — spec 006 fechada em 12/12); 2 DEFER só reabrem com primitiva upstream (versões/atividade/lixeira) ou venue (superfícies Win/mac/Android); 1 AVOID é decisão permanente de desenho; 5 REJECT são fronteira de produto. Portanto, "100% de paridade OneDrive/Drive/Dropbox" é inalcançável **por desenho** neste satélite: o máximo coerente é a paridade de apresentação multiplataforma (Windows/macOS/Android pendentes) mais os ADAPT/DEFER condicionais acima. Qualquer item REJECT só entra com emenda à constituição/às anti-metas — nunca por acúmulo de features.
