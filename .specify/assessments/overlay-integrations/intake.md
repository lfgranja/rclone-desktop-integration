# Idea Intake: Integrações de overlay e estado no gerenciador de arquivos

- **Slug**: overlay-integrations
- **Created**: 2026-12-06
- **Source**: prioridade do operador registrada na sessão + código local + frentes de pesquisa `assess` (local, Dolphin/KDE, demais gerenciadores Linux, Windows Explorer, macOS Finder, Android/iOS e concorrentes/precedentes)
- **Type**: refinement / extension da story P2 (overlays) e P4 (Android) já especificadas em `specs/001-rclone-desktop-integration/spec.md`
- **Branch**: `docs/overlay-integrations-assess`

## Idea (as captured)

> Avaliar, na ordem **Dolphin primeiro, demais gerenciadores Linux em segundo, Windows Explorer em terceiro, macOS em quarto, Android em seguida e iOS por último**, como apresentar no gerenciador de arquivos o mesmo estado canônico por arquivo que o painel já mostra — sem transformar o observatório read-only em motor de sincronização, sem duplicar estado operacional do rclone e sem consultas síncronas por arquivo no caminho de pintura do shell.

A pergunta não é “qual API de overlay existe?”, e sim: **qual mecanismo, por plataforma, preserva os invariantes do produto** (fonte única de estado, sem segredo no IPC, sem estado velho apresentado como atual, sem escrita nos arquivos monitorados) a um custo de instalação/manutenção compatível com um projeto open-source sem backend.

## Restated

O painel (P1) já é a superfície canônica do estado por arquivo. Falta decidir, com evidência primária por plataforma, se e como projetar esse estado para dentro dos gerenciadores:

1. **Dolphin (KDE/Linux)** — plugin `KOverlayIconPlugin` com cache + push, nunca consulta síncrona por arquivo.
2. **Outros gerenciadores Linux** — Nautilus, Nemo, Caja (API `InfoProvider`/`add_emblem`) e Thunar/PCManFM(-Qt) (sem API de emblema dinâmico).
3. **Windows Explorer** — overlay clássico COM versus Cloud Files API (CFAPI).
4. **macOS Finder** — FinderSync versus File Provider.
5. **Android** — provedor de documentos do sistema (SAF), sem mount nativo.
6. **iOS** — File Provider extension e seu modelo de distribuição.

## Origin & Context

- **Trigger de produto**: os ciclos 043–053 entregaram painel contra `rclone rcd` real, descoberta automática, janela Tauri real, bundle `.deb` e matriz SC-001–SC-008; a story P2 segue arquitetural, com **zero adaptadores concretos** compilados. `[EV]` `apps/desktop/src-tauri/src/commands/overlay.rs:9` declara `COMPILED_OVERLAY_ADAPTERS = &[]` e o painel reporta honestamente a limitação FR-007.
- **Trigger de verificação ao vivo**: em teste com o app real nesta máquina e rclone real, o painel listou o remote configurado e degradou com honestidade para `Unavailable` diante do endpoint upstream que respondeu 404; o mount OneDrive preexistente do operador não foi tocado. `[EV]` (sessão anterior; `[NV]` para o estado fork contra daemon real).
- **Trigger de governança**: a promoção `dev → main` do ciclo 053 (PR #273) foi fundida pelo SWE em 2026-12-06 com CI verde; este assess não altera R4, release nem deploy. `[EV]` `gh pr view 273` → estado `MERGED`, checks `SUCCESS`.
- **Autoridade**: `.specify/memory/constitution.md` v1.3.0 (fluxo `intake → research → define → shape → decide`, invariantes II/V–VIII), `specs/001-rclone-desktop-integration/spec.md` (FR-001, FR-004–FR-007, FR-012–FR-015, FR-020–FR-021; SC-001–SC-003, SC-007), `AGENTS.md` do satélite.

## First-Glance Unknowns

- `[NV]` **Packaging do plugin Dolphin por usuário**: `KPluginMetaData::findPlugins` varre os `libraryPaths()` do Qt; instalação *per-user* sem root depende da configuração da distro (`QT_PLUGIN_PATH` e afins) e pode colidir com o pacote `dolphin-plugins` (Dropbox/Nextcloud). É o risco nº 1 da primeira prioridade.
- `[NV]` **Modelo residente**: Dropbox/Nextcloud mantêm daemon/tray permanentes; este app é uma janela Tauri sob demanda com polling de 2 s dirigido pelo frontend. Sem processo residente, overlay “sempre presente” não é promessa honesta — o spike deve declarar “app em execução” como pré-condição ou introduzir projeção efêmera com TTL curto.
- `[NV]` **Estado real de ponta a ponta**: enquanto o contrato fork/upstream contra daemon real e um mount FUSE real seguirem `[NV]`, qualquer overlay exibe a mesma degradação honesta do painel (`Unavailable`), nunca um verde inventado.
- `[EV]` **Base de código pronta para projetar, não para servir shells**: domínio puro já tem `OverlayAdapter` (push por lote), `BadgeKind` (9 emblemas), `OverlayCapabilities`/`OverlaySupport` e `OverlayDecisionService` com deduplicação por geração e exclusão de *stale*/`Unmanaged`; falta apenas o transporte/projeção e os adaptadores por SO. `[EV]` `libs/domain/src/ports.rs:149-164`, `libs/domain/src/model.rs:662-733`, `libs/domain/src/service/overlay_decision.rs:15-97`.
- `[EV]` **Sem cache de projeção no backend**: cada `query_status` constrói um `StatusService` novo e consulta a fonte (`apps/desktop/src-tauri/src/state.rs:354-363`); o frontend faz poll de 2 s (`apps/desktop/src/App.svelte:147`). Um overlay alimentado “do poll existente” exige reter a última projeção no processo do app — decisão de desenho, não detalhe. `[INF]`
- `[NV]` **Demanda medida por plataforma**: não há telemetria (por desenho) nem pesquisa de usuários que ordene Windows/macOS/Android/iOS além da prioridade declarada pelo operador; os vereditos ponderam custo de distribuição/manutenção, não audiência alegada.
