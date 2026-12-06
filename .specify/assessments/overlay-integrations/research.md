# Idea Research: Integrações de overlay e estado no gerenciador de arquivos

- **Slug**: overlay-integrations
- **Created**: 2026-12-06
- **Evidence confidence (overall)**: medium-high para existência/contrato das APIs e custos de distribuição (documentação primária + código aberto de precedentes, consultados em 2026-12-06); **low/[NV]** para comportamento ao vivo nesta máquina (nenhum plugin foi instalado, nenhum SO não-Linux foi executado).
- **Método**: frentes paralelas somente-leitura — (1) arquitetura local, (2) Dolphin/KDE, (3) demais gerenciadores Linux, (4) Windows Explorer, (5) macOS Finder, (6) Android/iOS, (7) concorrentes e precedentes. Triangulação EN/PT/DE/JP: EN como fonte normativa (docs de Apple/Microsoft/GNOME/KDE/Xfce e repositórios), PT/DE/JP como confirmação localizada (ajudas Dropbox/Google/OneDrive, Tech Talk JP da Apple), nunca como autoridade isolada.

## Convenção de evidência

- `[EV]` — arquivo/comando local lido diretamente nesta wave (código, spec, PR).
- `[EXT]` — afirmação externa com fonte primária citada e data de consulta 2026-12-06 (documentação oficial, repositório do fornecedor ou código do precedente).
- `[NV]` — alegação ainda não verificada ao vivo neste ambiente.
- `[INF]` — inferência do agente; hipótese, não evidência.

## 1. Baseline local: o que já existe e o que falta

| Fato | Evidência |
|---|---|
| A porta já é *push* por lote: `OverlayAdapter::apply(decisions)` recebe decisões derivadas, nunca consulta a fonte por arquivo. | `[EV]` `libs/domain/src/ports.rs:149-164` |
| Domínio tem 9 `BadgeKind` (todos os estados canônicos exceto `Unmanaged`), `OverlayCapabilities{badge,percentage}`, `OverlaySupport` agregada e `OverlayDecision` imutável com `source_generation`. | `[EV]` `libs/domain/src/model.rs:662-836` |
| `OverlayDecisionService` já filtra *stale*/futuro/`Unmanaged`, colapsa duplicados pela maior geração e emite só o que mudou de geração. | `[EV]` `libs/domain/src/service/overlay_decision.rs:15-97`; testes `:100-279` |
| **Nenhum adaptador está compilado**: `COMPILED_OVERLAY_ADAPTERS = &[]`; o painel mostra o aviso FR-007 em vez de inventar suporte. | `[EV]` `apps/desktop/src-tauri/src/commands/overlay.rs:5-22` |
| **Não há projeção retida no backend**: cada `query_status` instancia `StatusService` novo sobre a fonte única (`StatusSource` via `AppState`), com `generation` monotônica compartilhada (`Arc<AtomicU64>`). | `[EV]` `apps/desktop/src-tauri/src/state.rs:184-207,354-363`; `commands/status.rs:29-40` |
| O frontend é o relógio do sistema hoje: auto-refresh de status/remotes a cada 2 s, single-flight; overlay é lido uma vez. | `[EV]` `apps/desktop/src/App.svelte:129-156`; `lib/stores/overlay.svelte.ts:51-84`; `lib/api/overlay.ts:9-24` |
| `Preference` persiste exatamente 6 chaves (`theme`, `rclone_config_path`, `overlay_enabled`, `last_remote_id`, `contract`, `credential_ref`); estado operacional não é duplicado localmente. | `[EV]` `libs/domain/src/model.rs:305-319`; constituição VII |
| Requisitos que amarram o desenho: fonte única (FR-001), sem bloqueio síncrono na UI (FR-004), mesmo estado no overlay ≤5 s p95 (FR-005/SC-001), incremental e ≤1 consulta/50 visíveis (FR-006/SC-007), degradação honesta sem mecanismo (FR-007), fora do mount sem consulta nem emblema (FR-014/FR-015). | `[EV]` `specs/001-rclone-desktop-integration/spec.md:93-99,106-107,128-130,134` |

**Conclusão da frente local**: o domínio está pronto para *decidir*; falta a camada de **projeção efêmera** (reter a última decisão por path, com geração/TTL, fora do `Preference`) e os adaptadores finos por gerenciador. Extensão falando direto com o RC foi **rejeitada** nas frentes: duplicaria parse de contrato, auth e tratamento de segredo em N processos de shell, violando FR-001 e a constituição VI/VII.

## 2. Padrões que se repetem em todo precedente bem-sucedido (transversal)

Síntese da frente de concorrentes (Dropbox, Google Drive, OneDrive, Nextcloud/ownCloud, Insync, Seafile, oDrive, Syncthing, rclone+GUIs, RaiDrive, Mountain Duck) `[EXT]`:

1. **Helper local dono do estado + extensão fina e burra.** Dropbox (`~/.dropbox/command_socket` pull + `iface_socket` push), Nextcloud (`$XDG_RUNTIME_DIR/Nextcloud/socket` no Linux, named-pipe no Windows; protocolo `RETRIEVE_FILE_STATUS:` → `STATUS:…`, `REGISTER_PATH`, push `STATUS/BROADCAST`), Seafile (named-pipe assíncrono), Insync (`insync.sock`). A Apple documenta a mesma regra: sync/estado/rede num serviço separado; a extensão só pinta badges/menus. `[EXT]`
2. **Cache na extensão + push para invalidar; pull só em *miss* e assíncrono.** O plugin Dolphin do Nextcloud mantém `QHash<path,status>` e emite `overlaysChanged` só quando o estado muda; o de Nautilus guarda `skipNextUpdate` para não re-puxar o que acabou de chegar por push. `[EXT]`
3. **Zero consulta síncrona por pintura é a linha divisória.** `getOverlays` (Dolphin), `IsMemberOf` (Explorer, thread STA), `requestBadgeIdentifierForURL:` (FinderSync) e `update_file_info` (Nautilus) são chamados **por arquivo visível, na thread de UI do gerenciador**. O anti-padrão documentado é o Insync no Dolphin: “criamos um novo `QLocalSocket` em cada chamada, pois pode causar segfault com muitos arquivos consultados” — socket novo por pintura, sem cache compartilhado `[EXT]`. A recomendação formal da frente: resposta O(1) a partir de cache pré-computado; *miss* = fila assíncrona *single-flight* + invalidação em lote com debounce (~0,5–1 s); primeira pintura pode ser NOP e o push corrige.
4. **Escopo registrado para *short-circuit*.** Todos registram as pastas sincronizadas/monitoradas e respondem “nada” instantaneamente fora delas — porque o gerenciador pergunta sobre **todo** arquivo do sistema. `[EXT]`
5. **Vocabulário pequeno de emblemas; pasta = agregação dos filhos.** Nextcloud usa ~5 famílias (`OK/SYNC/shared/WARNING/ERROR/NOP`), com regra explícita de que “ignorado” não contamina o pai. Dropbox desperdiça handlers com variantes “bloqueado” do mesmo estado — anti-modelo. `[EXT]`
6. **Offline/ausente = sem ícone (NOP), nunca estado velho.** Nextcloud: “quando o cliente está offline, não mostra overlays”. É a tradução de shell do `current_state_as_of(now)` do domínio. `[EXT]`
7. **Desligável e com *unregister* na saída.** O Nextcloud criou em dez/2026 um *toggle* para desligar a integração porque “as extensões podem lentificar o gerenciador” (PR #11546); fechar o app deve derrubar socket/projeção e sumir com os overlays, sem domínio-fantasma. `[EXT]`
8. **OS-VFS (CFAPI/FileProvider/WinFsp/FUSE) é outro produto.** OneDrive/Google/Dropbox/Mountain Duck Integrated usam placeholders e hidratação sob demanda porque **possuem** a réplica e transferem arquivos ao abrir. Para um observatório read-only sobre um mount rclone alheio, isso inverte o contrato (passaria a transferir, registrar sync-root/domínio e responder callbacks permanentes). `[EXT]` `[INF]`
9. **O painel-only é precedente legítimo, não fracasso.** Syncthing (binário único + Web GUI embutida, zero overlay oficial) e as GUIs de rclone (RcloneBrowser/NG, RcloneView: gerenciadores próprios, sem anexar nada ao shell) mantêm o estado dentro do app. O mantenedor do rclone declarou no fórum oficial que integração fina via `vfs-stats` seria trabalho novo, fora do escopo do rclone. `[EXT]`

| Precedente | Shell por plataforma | Modelo | Lição direta |
|---|---|---|---|
| Dropbox | Win COM legado → CFAPI; Mac FinderSync → FileProvider; Nautilus C `.so`; Dolphin via `KVersionControlPlugin` + `QLocalSocket` | Daemon dono + extensão fina | Push pelo `iface_socket`; mas plugin KDE de VCS é semanticamente errado (bug KDE 483080) para estado de sync `[EXT]` |
| Nextcloud/ownCloud | Win `NCOverlays.dll` (5 GUIDs); Mac FinderSync (+broker XPC) ou FileProvider; Linux Python (`syncstate.py`) e Dolphin C++ `KOverlayIconPlugin` | Cliente tray + socket texto/local | O desenho de referência a copiar (podado): registro de escopo, cache, push, toggle; e os avisos: Win11 24H2 sem integração (issue #7759), Dolphin ~45 s para reconectar `[EXT]` |
| Insync | Pacote por gerenciador; Dolphin GPL-2.0 | Pull síncrono por arquivo | Anti-padrão de custo a evitar `[EXT]` |
| Seafile/SeaDrive | COM HKLM, 1 CLSID por estado, pipe assíncrono + cache | Daemon + COM residente | Caso-texto do limite de 15 overlays do Windows `[EXT]` |
| oDrive | Estado no nome (`.cloud`/`.cloudf`) + overlay | Placeholder por sufixo | Codificar estado no nome quebra ordenação/busca/drag — rejeitar `[EXT]` |
| Syncthing | Nenhum overlay oficial; Web GUI embutida | Zero código no shell | Valida “painel canônico, overlay opcional” `[EXT]` |
| RaiDrive/Mountain Duck (legado) | Driver WinFsp/FUSE ou NFS | Mountador residente | Driver/admin/reboot são o gargalo; só se justificam se o produto virar mountador `[EXT]` |

## 3. Prioridade 1 — Dolphin (KDE, Linux)

- **Mecanismo público de produção**: `KOverlayIconPlugin` (KF6::KIOCore, namespace de plugin `kf6/overlayicon`), o mesmo usado por Nextcloud/ownCloud (`dolphin/ownclouddolphinoverlayplugin.cpp`) e Insync (GPL-2.0) `[EXT]`. É a API certa para “uma lista de ícones de overlay por URL”, semântica distinta do `KVersionControlPlugin` do Dropbox, que continua acoplado a conceito de controle de versão e carrega o conflito documentado KDE 483080 `[EXT]`.
- **Contrato de custo**: `getOverlays(url)` roda na thread principal do Dolphin e é chamado por arquivo/todas as abas; **não pode bloquear**. O desenho viável (frentes Dolphin + concorrentes) é cache em memória na extensão alimentado por push (`overlaysChanged(url)` só quando o estado muda), com *short-circuit* fora dos roots registrados `[EXT]`.
- **Packaging é o risco dominante**: `KPluginMetaData::findPlugins` varre os `libraryPaths()` do Qt. Instalação system-wide funciona; instalação **por usuário sem root** depende de a distro incluir os caminhos de usuário (`~/.local/share/kio/...`/env) — comportamento não uniforme entre Kubuntu/Fedora/Arch/openSUSE `[NV]`. Coexistência com `dolphin-plugins` (Dropbox/Nextcloud montam overlays no mesmo namespace) precisa ser provada em spike: namespaces iguais podem sombrear-se por pasta/ordem de carregamento `[EXT]` `[NV]`.
- **Veredito da frente**: **ADAPT** — adotar o mecanismo, adaptando o transporte (projeção efêmera do app, §8) e condicionando a entrega a gates de packaging/coexistência/custo-zero. Não é `ADOPT` puro porque a instalação per-user é `[NV]`.

## 4. Prioridade 2 — demais gerenciadores Linux

Existem **dois mecanismos distintos**, e confundi-los é o erro central `[EXT]`:

1. **Dinâmico/transitório**: `InfoProvider.update_file_info(file)` + `file.add_emblem(name)` + `invalidate_extension_info()`. A extensão roda **dentro** do processo do gerenciador (Python via PyGObject ou C `.so`), é chamada para cada arquivo da listagem atual e o emblema é calculado na hora, sem persistir nada. Só existe em **Nautilus, Nemo e Caja** (família fork, API quase idêntica).
2. **Persistente**: atributo GIO `metadata::emblems`, servido pelo daemon `gvfsd-metadata` via D-Bus/GIO (`~/.local/share/gvfs-metadata/`). É **lido/renderizado pelos cinco** gerenciadores — o Nautilus atual concatena emblemas de extensão ∪ `metadata::emblems` com dedupe (`nautilus-file.c`) `[EXT]` — mas **nenhum dos cinco expõe API de extensão para gravá-lo dinamicamente**, a não ser escrevendo via GIO/`gio set`.

| Gerenciador | API de emblema dinâmico | Linguagens | Instalação por usuário (sem root) | Maturidade / risco |
|---|---|---|---|---|
| **Nautilus (GNOME Files)** | `InfoProvider` síncrono + variante assíncrona `update_file_info_full`; `add_emblem` (API C 4.1) `[EXT]` | C (`libnautilus-extension`) ou Python (`nautilus-python`) | Python: `~/.local/share/nautilus-python/extensions/*.py`; ícones hicolor por usuário; reiniciar `nautilus -q`. Pacote hospedeiro é da distro (`python3-nautilus`) `[EXT]` | API 4.0 (Nautilus 43, 2022) removeu widgets, **não** `InfoProvider` (nautilus-python 4.1.0/4.2.0 seguem lançando) `[EXT]`; riscos: crash da extensão derruba o Files — ownCloud registrou loop de crash em fev/2026 (Python 3.14/PyGObject 3.54) quebrando até diálogos via portal `[EXT]`; Nautilus Flatpak exige *extension point*, fora do alcance de um shim solto `[EXT]` |
| **Nemo (Cinnamon)** | Idêntica (API 3.0 preservada): `InfoProvider`/`add_emblem` `[EXT]` | C (`libnemo-extension`) ou Python (`nemo-python`) | Python: `~/.local/share/nemo-python/extensions/`; C de sistema em `/usr/lib/*/nemo/extensions-3.0/` `[EXT]` | Fork que preservou a API antiga inteira; monorepo `nemo-extensions` ativo (6.8.x em 2026). Alvo mais estável para shim Python `[EXT]` |
| **Caja (MATE)** | Idêntica: `Caja.InfoProvider` + `add_emblem` (exemplo oficial `mixed.py`) `[EXT]` | C (`libcaja-extension`) ou Python (`python-caja`) | Python: `~/.local/share/caja-python/extensions/` (README do python-caja) `[EXT]` | API congelada GTK3; o Nextcloud gera o plugin Caja por `sed s/Nautilus/Caja/g` do mesmo `syncstate.py` — portabilidade literal provada `[EXT]` |
| **Thunar (Xfce)** | **Inexistente**: thunarx expõe só 4 providers (Menu, PropertyPage, Preferences, Renamer); lacuna reconhecida pela Xfce como tarefa GSoC 2021 e ainda aberta na doc 4.21.7 `[EXT]` | C (`.so`, dirs por usuário via `THUNARX_DIRS` ≥4.17.8) ou Python (`thunarx-python`, defasado) `[EXT]` | C/Python por usuário existe, mas **sem** função de emblema `[EXT]` | Dropbox no Thunar = só menu (`thunar-dropbox` comunitário: “você não terá emblemas”) `[EXT]`; plugin Python do Insync causou segfaults (2022/2024) `[EXT]` |
| **PCManFM / PCManFM-Qt** | **Inexistente**: sem loader de plugins; só *custom actions* `.desktop` (`~/.local/share/file-manager/actions/`) `[EXT]` | — (só actions de menu) | Actions por usuário (reiniciar LXQt Session Settings) `[EXT]` | Lê `metadata::emblems` via libfm (`GEmblemedIcon`), mas o refresh é fraco (“F5 manual” na wiki) `[EXT]` |

**Como os grandes resolvem** `[EXT]`: Dropbox = C `.so` + dois sockets Unix com push (`iface_socket`) e corotinas, nunca spawn por arquivo; Nextcloud/ownCloud = shim Python de um arquivo (gerado por `sed` para Nemo/Caja) que só faz *realpath* + prefix-check + envio da pergunta, cacheia a resposta e adiciona o emblema a partir do cache (menu lê o socket com timeout de 100 ms; sem daemon = sem emblema/menu); Insync = o anti-exemplo (1 round-trip IPC síncrono por arquivo visível).

**Custo por chamada (o ponto crítico)** `[EXT]`: o contrato é hostil — `InfoProvider` é invocado por arquivo visível a cada listagem/refresh, na thread de UI; a variante síncrona bloqueia o Nautilus (foi por isso que criaram a `_full`). Desenho barato = lookup em hashmap pré-computado + push na transição. O caminho `metadata::emblems` desloca o custo para **1 escrita GIO por mudança de estado** (zero por enumeração), ao preço de persistência, colisão com emblemas/star do usuário e refresh inconsistente — e o truque do `nemo-emblems` oficial (um `touch` no arquivo para forçar re-render) é incompatível com read-only.

**Vereditos da frente**: núcleo **ADAPT** para {Nautilus, Nemo, Caja} (rótulo alinhado ao `decide.md`, que prevalece) (um `.py` por namespace, gerado por substituição, formato API 4.0 já compatível com Nemo/Caja); **ADAPT** como *fallback* para {Thunar, PCManFM(-Qt)} via escrita `metadata::emblems` somente na transição, preservando emblemas do usuário, com limpeza no uninstall e flag opt-in explícita; **DEFER** para extensões C nativas (3 ABIs GObject) até o shim Python demonstrar custo real; **AVOID** spawn/IPC síncrono por arquivo, install root e xattr como canal (`metadata::emblems` não é xattr); **REJECT** plugin de emblema em Thunar/PCManFM (não há onde pousar), extensão Rust *in-process* sem bindings e suporte Flatpak presumido.

## 5. Prioridade 3 — Windows Explorer

- **Overlay clássico**: `IShellIconOverlayIdentifier` é uma DLL COM **in-process** no `explorer.exe`, chamada via `IsMemberOf(path)` por arquivo × handler. O registro é **HKLM** (`ShellIconOverlayIdentifiers`) — instalação elevada *per-machine*; o shell oferece **15 slots no total, 11 úteis** a terceiros (4 bits em `fStyle`, 4 reservados ao sistema) `[EXT]`. Raymond Chen (Microsoft) documenta a arbitrariedade: “um ícone só comporta um overlay; se vários se aplicam, um vence” `[EXT]`. O Nextcloud registra o sintoma no instalador: overlay só por máquina — instalação per-user exclui `NCOverlays` (comentário literal no `.wxs`) `[EXT]`. Crash da DLL derruba o Explorer (thread STA) `[EXT]`; órfãos pós-uninstall e corrida por “espaços no registro” (Seafile/Dropbox/Nextcloud disputando a fila) são o estado normal do ecossistema `[EXT]`.
- **CFAPI (Cloud Files API)**: exige ser **dono de um sync root** com placeholders/reparse points NTFS e responder callbacks de hidratação — é um motor de sincronização, não um observador read-only sobre um mount alheio `[EXT]`. O OneDrive trocou o overlay legado por ele justamente porque passou a possuir a réplica `[EXT]`.
- **Windows 11 recente**: menu de contexto compacto só aceita `IExplorerCommand` com identidade de pacote (MSIX/sparse), rebaixando `IContextMenu` legado para “Mostrar mais opções” `[EXT]` — o custo de manter *qualquer* integração de shell subiu, e o bug aberto do Nextcloud no Win11 24H2 (“sem integração no Explorer”, #7759) mostra que até quem vive disso quebra `[EXT]`.
- **Veredito da frente**: **DEFER/AVOID** o overlay clássico no escopo atual (o gargalo não é polling — Nextcloud/Tortoise provam o padrão cache+pipe — e sim distribuição HKLM/assinatura/11 slots/manutenção); **REJECT** CFAPI para este produto.

## 6. Prioridade 4 — macOS Finder

- **Única via para badgear pasta local existente: FinderSync** — subclasse `FIFinderSync` numa app extension (`.appex`) dentro do bundle do app. `requestBadgeIdentifier(for:)` é chamado **uma vez por item exibido** (+ updates só dos já badged); `setBadgeIdentifier(_:for:)` remove com `""`; `begin/endObservingDirectory` delimitam o escopo visível; `menu(for:)` é opcional `[EXT]`. Correção factual: FinderSync existe desde **macOS 10.10 (Yosemite)** — não é “desde Catalina”; Catalina endureceu 64-bit/notarização e trouxe File Provider. FinderSync **não foi depreciado** (engenheiro da Apple, 2024), mas a UI de habilitação sumiu no Sequoia 15.0–15.1 e voltou em 15.2 (*General › Login Items & Extensions › File Providers*), com relatos de falha em Tahoe/ARM (nov/2025): suportado ≠ estável `[EXT]`.
- **File Provider é para outro produto**: quem *possui a réplica* (Dropbox/Drive/OneDrive/Nextcloud VFS) enumera/materializa/evicta via sistema em `~/Library/CloudStorage`. Para um observatório read-only de mount existente, violaria o contrato “verdade fica no rclone; não duplicar estado”. Conflito estrutural documentado: só **uma** extensão vence por pasta (Insync, desde 2018) e o macOS permite apenas **uma** entre FinderSync e FileProvider ativa por vez (Nextcloud) `[EXT]`.
- **Custo dominante é o processo separado, não o callback**: appex Swift/ObjC **sandboxada obrigatória** (“Finder Sync extensions must be sandboxed” — DTS da Apple, mai/2023; sem sandbox o `pkd` ignora) `[EXT]`, App Group compartilhado com o host, assinatura *inside-out*, notarização, habilitação manual do usuário e matriz de QA por versão do macOS. Rota viável = Developer ID fora da Store: **US$ 99/ano perpétuo** + Hardened Runtime/notarização `[EXT]`; Mac App Store exigiria sandbox no app inteiro (incompatível com Tauri/sidecars neste escopo) `[EXT]`.
- **Desenho mínimo retomável (se/quando)**: appex badge-only compilada por `xcrun swiftc` no `beforeBundleCommand` (precedente Tauri real: CompareCraft `[EXT]`) lendo um **snapshot atômico no container do App Group** (`roots[]`, `pathNormalizadoNFC→badgeId`, `generatedAtMs`, `schemaVersion`), layout O(1) com cache por mtime do snapshot; FSEvents (quando usado) fica no app principal para invalidar o snapshot, nunca na appex; broker XPC/login-item (padrão Nextcloud) só entra se um menu precisar de comando ao vivo. Estimativa da frente `[INF]`: spike 3–5 dias; MVP badge-only +2–4 semanas; hardening/binário universal/matriz Sequoia–Tahoe +2–4 semanas.
- **Veredito da frente**: **DEFER**; sub-vereditos **REJECT** para File Provider e Mac App Store neste escopo; retomada como **ADAPT** somente na variante FinderSync badge-only com snapshot em App Group.

## 7. Prioridades 5–6 — Android e iOS

### Android (5ª)

- **Via viável**: provedor de documentos read-only do sistema (`DocumentsProvider`/SAF): `queryRoots`, `queryChildDocuments`, `queryDocument`, `openDocument` em *streaming*, `EXTRA_LOADING` para carregamento sob demanda e *foreground service* apenas para uploads — sem mount nativo, sem root, sem permissões elevadas `[EXT]`.
- **Precedente**: RSAF usa **rclone embutido (`librclone`)**; reimplementar 80+ backends de rclone em Rust foi rejeitado na frente `[EXT]`. Isso implica que o MVP Android é um **app/provedor separado** que consome o mesmo estado canônico por uma ponte local, não uma extensão do binário desktop `[INF]`.
- **Veredito da frente**: **ADAPT** um MVP read-only de `DocumentsProvider`, **diferido até a estabilização do desktop** (a story P4 já nasce assim no `spec.md`: FR-020/FR-021).

### iOS (6ª, última)

- **Tecnicamente provado**: `NSFileProviderExtension` (precedente VitalysRDT/rclone-gui-ios) `[EXT]`.
- **Distribuição é o bloqueio**: US$ 99/ano de Apple Developer Program, Mac/Xcode, provisioning, App Groups e um processo de extensão com limite prático de memória (~20 MB) tornam a distribuição open-source sem backend inviável como produto `[EXT]`.
- **Veredito da frente**: **REJECT** como distribuição open-source sem backend; **DEFER** indefinidamente como spike (só com sponsor e backend).

## 8. Síntese de arquitetura local (frente local, reconciliada com os precedentes)

| Opção de transporte | Custo por pintura | Frescor/segredo | Veredito |
|---|---|---|---|
| Extensão consulta o RC direto | 1+ HTTP/auth por arquivo visível | Duplica parse/auth em N processos; segredo fora do adaptador | **REJECT** (viola FR-001/VI/VII) |
| Helper CLI por arquivo (spawn) | 1 processo por pintura | Lento, jank na thread de UI | **REJECT** (anti-padrão Insync) |
| Daemon permanente próprio | O(1) | Exige vida residente que o produto não tem; novo ciclo de vida/updates | **DEFER** (só se o produto ganhar tray/serviço por outra razão) |
| Socket local servido pelo app (padrão Nextcloud) | O(1) após push/cache | Bom, mas exige servidor/conexão persistente dentro de cada shell | **ADAPT possível** se o spike Dolphin rejeitar leitura de arquivo |
| **Projeção efêmera (snapshot) escrita pelo app** | O(1): extensão lê/cacheia por mtime+hash e observa mudanças | Exige ADR: arquivo derivado, não `Preference`; TTL curto + geração + `observed_at` impedem “verde velho”; sem segredo; atômico `0600` | **ADAPT — recomendada** como transporte comum (Linux: runtime dir; macOS futuro: App Group) |

Desenho recomendado `[EXT]`+`[INF]`: o processo do app (único dono da consulta via `StatusSource`) publica, a cada ciclo de poll bem-sucedido, uma **projeção derivada e efêmera** — `{schemaVersion, generatedAtMs (wall-clock na borda Tauri), generation, expiresAtMs, roots[], entries{pathNormalizado → badgeVisual}}` — escrita atomicamente em arquivo `0600` sob diretório runtime do usuário (Linux: `$XDG_RUNTIME_DIR/<app>/`, que some no logout; nunca dentro do mount-root). As extensões apenas (a) fazem *short-circuit* fora dos `roots`, (b) respondem O(1) a partir do cache, (c) invalidam só o que mudou (hash/mtime ou *watcher*), e (d) tratam projeção vencida/ausente como NOP. Um helper CLI de leitura entra apenas como **oráculo de teste/diagnóstico** (imprime o badge projetado para um path), nunca no caminho de pintura. Socket persistente continua sendo o *fallback* de transporte se o spike mostrar que *watch*/leitura não sustenta o refresh dentro do prazo.

**Invariantes não-negociáveis da projeção** (derivados das frentes): nenhuma credencial, remote ou config na projeção; identidade por `generation` monotônica (a mesma do `AppState`); TTL amarrado ao ciclo de poll (vencida ⇒ NOP, nunca último estado com cara de atual); escrita atômica (tmp+rename) para leitores nunca verem JSON parcial; paths normalizados por plataforma (NFC no macOS — o Nextcloud relatou badges vazios em paths não-ASCII por mismatch NFD/NFC `[EXT]`); o agregado de pasta é calculado na ingestão do poll (precedência determinística erro > sincronizando > indisponível > parcial > remoto > ok; `Unmanaged`/ignorado não contamina o pai `[EXT]`, alinhada ao `shape.md`).

## 9. O que continua `[NV]` depois da pesquisa

1. Instalação per-user do plugin Dolphin sem root e coexistência com `dolphin-plugins` em distros reais (item nº 1 do spike).
2. Crash/estabilidade do shim Python no Nautilus atual (e Flatpak) e custo real de `update_file_info` em pastas grandes.
3. Estado fork/upstream contra **daemon real** e mount FUSE real (a metade “overlay” do SC-001/SC-003) — hoje o painel já degrada honestamente para `Unavailable` nesse cenário.
4. Carga da appex FinderSync em Sequoia/Tahoe ARM+Intel e custo de QA contínuo por versão do macOS.
5. Microsoft/Apple não têm ambiente nesta máquina: Windows/macOS/iOS são vereditos de custo/contrato, não de execução local.
6. Demanda medida por plataforma (sem telemetria por desenho): a ordem vem da prioridade do operador + custo de distribuição.

## Fontes selecionadas (primárias; consulta 2026-12-06)

**KDE/Dolphin**: repo `nextcloud/desktop` (`shell_integration/dolphin`, `KOverlayIconPlugin`), repo `insynchq/dolphin-insync-plugin` (GPL-2.0), `KDE/dolphin-plugins/dropbox/fileviewdropboxplugin.cpp` (`KVersionControlPlugin`); bug KDE 483080.

**Linux/GNOME/Xfce/MATE/LXQt**: docs `Nautilus.InfoProvider`/`FileInfo.add_emblem` (gnome.pages.gitlab.gnome.org), `nautilus-python` NEWS (API 4.0, Nautilus 43), `src/nautilus-file.c` (GNOME/nautilus), `nemo-python` README e `nemo-emblems.py` (linuxmint/nemo-extensions), `python-caja` (mate-desktop; `examples/mixed.py`, README), thunarx Reference Manual + Xfce Docs (`THUNARX_DIRS`, FAQ gvfs-metadata, wiki `thunar/dev/gio_metadata`, GSoC 2021 “Extend Thunarx API to set emblems”), PCManFM-Qt Wiki (Emblems/Custom Actions) + `libfm` (`fm-file-info.c`), RHEL “Using GVFS Metadata”; precedentes: `dropbox/nautilus-dropbox`, `nextcloud/desktop/shell_integration/nautilus/syncstate.py` + `CMakeLists.txt` (gera Nemo/Caja por sed), fórum Insync (IPC por arquivo), ownCloud issue #12464 (crash Nautilus/Python 3.14, fev/2026).

**Windows**: Microsoft Learn *Build a Cloud Sync Engine that Supports Placeholder Files* (2025-11-18), *Working with Shell Extensions* (STA/crash; 2026-07-17), Raymond Chen *Why is there a limit of 15 shell icon overlays?* (2019-03-13); Nextcloud PR #11546 (toggle de integração, 2026-12-03) e issue #7759 (Win11 24H2).

**macOS**: Apple Developer Documentation (FinderSync desde 10.10, `requestBadgeIdentifier(for:)`, `setBadgeIdentifier(_:for:)`, `FSEventStreamCreate`, File Provider, App Groups, notarização, enrollment US$ 99/ano), WWDC21 *Sync files to the cloud with FileProvider* (2021-06-10) + Tech Talk JP (2022-10-11), fórum DTS *Finder Sync extensions must be sandboxed* (mai/2023) e thread Sequoia “not deprecated” (2024); Microsoft OneDrive Blog macOS (2022-01-12), Dropbox/Google Help (File Provider), `nextcloud/desktop/doc/macOS-FinderSync-extension.md` (broker XPC; só um ativo), Insync Help (2018-09-13), Tauri docs (bundle/signing macOS) + precedente CompareCraft (appex via `xcrun swiftc`).

**Android/iOS**: documentação oficial Android (`DocumentsProvider`/SAF) e Apple (File Provider); precedente RSAF (`librclone` embutido) e spike VitalysRDT/rclone-gui-ios, conforme frentes dedicadas.

**Concorrentes**: Microsoft Learn (CFAPI/shell), Dropbox Help PT/EN (2025–2026), Google Support PT (Drive macOS), OneDrive DE (build 23.066+), iFun.de DE (Sonoma, out/2023), `nextcloud/desktop` (issues/PRs acima), ownCloud Client Wiki *Overlay Icons* (2016), `insynchq/dolphin-insync-plugin`, `seafile-client/extensions` + fórum oficial (mai/2026), GNOME Discourse (extensões Nautilus G43, 2022-09-24), oDrive Docs/Fórum, RaiDrive Docs/Release Notes (2026-10-21), Mountain Duck *Integrated Connect Mode* + changelog v5 (2025-08-19), rclone.org *rclone mount* + fórum oficial (mantenedor, 2023-05-27), Syncthing Docs/*Working on the Web GUI* + Syncthing Tray, experimento OpenVFS Dolphin overlay (custos de xattr/cache medidos).
