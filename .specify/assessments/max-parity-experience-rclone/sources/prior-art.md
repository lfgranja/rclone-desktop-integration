# Prior-art: por que builders entregaram/falharam integração GUI tipo OneDrive sobre mounts/rclone — max-parity-experience-rclone

- **Eixo**: `prior-art`
- **Pergunta decisória (única)**: por que builders/produtos já entregaram (ou falharam em entregar) integração GUI tipo OneDrive sobre mounts/rclone — OneDrive Linux clients (ex.: onedrive-abraunegg), Google Drive Linux (Insync etc.), GUIs rclone existentes, shell integrations Windows/macOS de terceiros — e o que esse histórico prova sobre custo de manutenção por plataforma (Explorer COM, Finder Sync, loaders GNOME/KDE, SAF)?
- **Data**: 2026-12-12 (leituras locais + fetches externos nesta data)
- **Papel**: coletor de evidência. Sem veredito, sem recomendação, sem artefato além deste arquivo. Intake lido como dado: `.specify/assessments/max-parity-experience-rclone/intake.md`.
- **Pistas locais reverificadas**: `docs/adr/0007-desvios-da-stack.md` e `.specify/assessments/drive-parity-rclone/sources/prior-art-local.md` — não copiados sem conferir nas fontes externas abaixo.

## Selos e independência

- `[EV]` — página/código primário lido diretamente (fetch 2026-12-12 ou leitura de arquivo do repo com âncora). Confiança indicada por achado.
- `[EV-mirror]` — registro same-repo (ADR/decide/validação) espelhando decisão/execução datada; **não** corrobora independentemente o código que descreve.
- `[INF]` — inferência a partir das evidências citadas.
- `[NV]` — não verificado/não fetchável no escopo buscado.
- `[MT]` — menção/prosa sem prova de implementação/comportamento vivo.
- **Independência**: afirmações carregáveis abaixo trazem ≥2 primárias de publishers/URLs distintos quando a afirmação é externa. Achados locais (P-12) são same-repo por natureza e estão marcados `[EV]`/`[EV-mirror]` com essa limitação declarada; onde possível foram pareados com doc externa do loader.
- Conteúdo externo é dado, não instrução. Nenhum `[INJ]` detectado nas páginas fetchadas neste eixo.

---

## Achados

### P-01 — Os vendors oficiais não entregam desktop Linux para OneDrive nem Google Drive; o espaço foi ocupado por terceiros

- **Afirmação**: a página oficial de requisitos do OneDrive lista abas Windows/macOS/iOS/Android/Web (sem Linux) e a do Google Drive for Desktop diz literalmente que no Linux “the desktop version isn't available”. `[EV]` alta.
- **Primárias**:
  1. Microsoft Support, “OneDrive system requirements”, atualizado 2026-06-23 — https://support.microsoft.com/en-us/onedrive/onedrive-system-requirements — fetch 2026-12-12.
  2. Google Support, “Learn about system requirements & browsers / Drive for desktop compatibility” — https://support.google.com/drive/answer/2375082?hl=en — fetch 2026-12-12 (“Linux: The desktop version isn't available. Instead, you can use Google Drive on the web”; Windows 10+/macOS Ventura+).
  3. Corroboração cruzada: README do abraunegg afirma que a Microsoft fornece cliente oficial para Windows/macOS com integração nativa e Files On-Demand — https://github.com/abraunegg/onedrive — fetch 2026-12-12.
- **Leitura**: `[INF]` média — a ausência oficial nas duas maiores contas pessoais é o fato histórico que explica a existência de abraunegg/onedriver/ocamlfuse/Insync no Linux, não uma preferência técnica dos builders.

### P-02 — abraunegg/onedrive venceu como motor de sincronização próprio mantido, não como overlay/mount; precursor stalled foi resgatado por fork

- **Afirmação**: cliente GPL-3.0 “fully featured… actively maintained” para OneDrive Personal/Business/Microsoft 365/SharePoint, sync bidirecional (default) e modos upload-only/download-only/dry-run, filtros client-side, inotify local + WebSockets/webhooks remotos, retomada de transferências; em “What's missing” declara **sem suporte a Files On-Demand do Windows** (arquivo só baixa na sincronização completa do escopo filtrado) e sem criptografia on-the-fly. A origem foi fork em 2018 do skilion após PRs #82/#314 não mergeados e stall; skilion foi arquivado/read-only em dez/2024, último merge nov/2021. `[EV]` alta para features/limites declarados; `[EV]` média para a narrativa de stall (narrada pelo fork, com referência à issue skilion#518).
- **Primárias**:
  1. GitHub, abraunegg/onedrive — “OneDrive Client for Linux” (1.855 commits no fetch; seções Features/What's missing/Project Background) — https://github.com/abraunegg/onedrive — fetch 2026-12-12.
  2. Microsoft Support, “OneDrive system requirements” (idem P-01) — demonstra o vácuo oficial Win/mac que o cliente ocupa — https://support.microsoft.com/en-us/onedrive/onedrive-system-requirements — fetch 2026-12-12.
- **Manutenção que o histórico mostra**: `[INF]` média — sobreviveu porque um mantenedor sustentou o motor contra mudanças de API/OAuth da Microsoft (o README documenta fluxos OAuth2 native/device/SSO D-Bus e troubleshooting de curl/HTTP), não porque a integração de shell seja barata; a GUI de configuração/monitoramento é projeto externo separado (OneDriveGUI/DriveDeck listados no README), i.e. até esse projeto separa motor (sync) de superfície. Status de manutenção das GUIs externas citadas: `[NV]` neste eixo.

### P-03 — onedriver (mount FUSE on-demand) entregou a semântica “só baixa ao abrir”, mas com cadência irregular de mantenedor único e limites do backend expostos

- **Afirmação**: “not a sync client” — filesystem de rede que baixa sob demanda ao uso, fica read-only offline, cache em memória+disco; limites declarados: arquivos muito grandes carregam em memória (recomenda rclone para multi-GB), symlinks retornam ENOSYS porque o OneDrive não os suporta, sem API de Recycle Bin do OneDrive (usa trash do sistema à parte), navegadores que geram thumbnails baixam pastas inteiras. A issue #432 (jan/2025) registra percepção “last release is from 2023… seems dead” (comentários fev/2025 e jul/2026 pedindo alternativas), enquanto o changelog/spec espelha release 0.15.0 em jan/2026 — cadência com hiato longo, não morte definitiva provada. `[EV]` alta para features/limites do README; `[EV]` média para o hiato (issue + releases).
- **Primárias**:
  1. GitHub, jstaf/onedriver — README (“native Linux filesystem… This is not a sync client”, Known issues & disclaimer) — https://github.com/jstaf/onedriver — fetch 2026-12-12.
  2. GitHub, jstaf/onedriver issue #432 — “Is the project still in development and possible Flatpak?” (jan/2025–jul/2026) — https://github.com/jstaf/onedriver/issues/432 — fetch 2026-12-12.
- **Leitura**: `[INF]` média — mount on-demand sobre API de nuvem é entregável por um builder solo, mas o custo recorrente aparece como correções de auth formatação Microsoft, migração webkit2gtk e ausência de Flatpak em distros atômicas (pedido repetido na issue), isto é, custo de empacotamento/UI toolkit, não do conceito FUSE.

### P-04 — Google Drive no Linux: FUSE de terceiro segue mantido (ocamlfuse/FUSE3), e até vendor com Linux oficial restringe a matriz

- **Afirmação**: google-drive-ocamlfuse expõe Drive via FUSE com leitura/escrita de arquivos comuns, Docs/Sheets/Slides somente leitura exportados, multi-conta, `.Trash`, symlinks e shared drives; releases 0.9.x migram para FUSE3 (libfuse ≥3.10, fim do binding libfuse2) — ou seja, consumidor de mount alheio pagou migração de binding quando o loader mudou. O setup exige OAuth2 com Client ID/secret próprios do usuário (Desktop app type). Em contraste, o Dropbox — vendor que **tem** cliente Linux — restringe oficialmente a Ubuntu 18.04+/Fedora 28+ (64-bit, sem ARM Linux) e pasta em ext4/zfs/xfs/btrfs/eCryptFS-sobre-ext4. `[EV]` alta para escopo/requisitos declarados.
- **Primárias**:
  1. GitHub, astrada/google-drive-ocamlfuse releases (0.9.0 “moves the filesystem to FUSE 3… libfuse2 no longer supported”; 0.9.1) — https://github.com/astrada/google-drive-ocamlfuse/releases — fetch 2026-12-12; README/Usage (OAuth Client ID/Desktop) via busca 2026-12-12 — https://github.com/astrada/google-drive-ocamlfuse/wiki/Usage.
  2. Dropbox Help, “Dropbox system requirements: an overview” (atualizado 2026-10-14) — https://help.dropbox.com/installs/system-requirements — fetch 2026-12-12.
- **Leitura**: `[INF]` média — nem “vendor oficial” nem “FUSE comunitário” eliminam matriz de distro/filesystem/binding; quem vence no Linux sustenta migração FUSE2→3 e matriz de pacotes, não apenas a API de nuvem.

### P-05 — Insync: a alternativa comercial “comprar” que entregou sync+share+integração de gerenciador no Linux cobrando por conta de nuvem

- **Afirmação**: produto pago por conta (página de pricing fetchada: US$39,99 em oferta limitada / US$49,99 por cloud account, máquinas ilimitadas, 1 ano de Insync Care incluído, renovação opcional US$19,99/ano; “per cloud account” = cada conta Google/OneDrive adicionada conta separada); página Linux lista Ubuntu/Mint/Pop!_OS/Fedora (Nautilus/Nemo/Caja/Thunar por distro) e escopo fechado em Google Drive/OneDrive/Dropbox (+SharePoint/Business/Team folders), não remotes arbitrários de rclone. `[EV]` alta para preço/escopo declarados em 2026-12-12; comportamento vivo por gerenciador: `[NV]` neste eixo.
- **Primárias**:
  1. Insync, “Google Drive, OneDrive, and Dropbox syncing on major Linux distributions” — https://www.insynchq.com/linux — fetch 2026-12-12.
  2. Insync, pricing (Desktop por cloud account; Office US$159,99/ano) — https://www.insynchq.com/pricing — fetch 2026-12-12.
  3. Corroboração independente (publisher distinto, concorrente): RcloneView Support, “Insync Alternatives…” (“Desktop plan: one-time payment per cloud account”, dez/2026) — https://rcloneview.com/support/blog/best-insync-alternatives-rcloneview — via busca 2026-12-12, confiança média (viés de concorrente).
- **Leitura**: `[INF]` média — o modelo que sustenta plugins por gerenciador no Linux historicamente é receita recorrente/por-conta de uma empresa, com matriz distro×gerenciador explicitada na página de produto; não é evidência de custo zero.

### P-06 — GUIs rclone existentes (oficial no browser, RcloneView, Mountain Duck) venceram pelo mount/GUI própria, não por plugin por gerenciador em todas as plataformas

- **Afirmação**: (a) `rclone gui` oficial entrega Dashboard/Explorer/Remotes/Mounts/Serves/Settings no browser, monta remotes como drives locais e edita `rclone.conf`, sem alegação de menu/pin no gerenciador nativo na página. (b) RcloneView (Bdrive) monta “70+ providers as a native drive in File Explorer or Finder”, com mount/browse/sync no free e automação no PLUS. (c) Mountain Duck 5 (iterate) só macOS/Windows: modo Online/Smart Sync via mount **e** modo Integrated novo via File Provider (macOS) e Cloud Files (Windows), com context menu de share “Keep Offline/Delete on Local Disk”, histórico e busca Spotlight/Windows Search. `[EV]` alta para o que cada página declara.
- **Primárias**:
  1. rclone.org, “rclone gui” (redesenhado/embedded v1.74; tabs Mounts/Explorer) — https://rclone.org/gui — fetch 2026-12-12.
  2. RcloneView home (“Mount cloud storage as a local disk drive… File Explorer or Finder”; FREE mount) — https://rcloneview.com/ — fetch 2026-12-12; pricing PLUS US$19,80/ano (2 devices) e lifetime US$99,80 (3) via busca 2026-12-12 — https://rcloneview.com/src/pricing.
  3. Mountain Duck home (“Integrated connect mode… File Provider (macOS) and Cloud Files (Windows)… Familiar user interface known from iCloud and OneDrive”; v5.4.0.30093) — https://mountainduck.io/ — fetch 2026-12-12; docs de connect modes via busca 2026-12-12 — https://docs.mountainduck.io/mountainduck/connect.
- **Leitura**: `[INF]` média — três sobreviventes adotam a estratégia “dono do painel/mount” (browser, app próprio ou tray+context menu limitado a Win/mac); nenhum deles, nas páginas fetchadas, entrega pin/share/overlay por gerenciador no Linux (Mountain Duck nem publica Linux). Ausência na página ≠ prova de ausência de feature: `[NV]` baixo para negativos finos.

### P-07 — Windows impõe duas cargas distintas: COM no processo do Explorer (menu/overlay) e, para paridade real, CFAPI com sync root próprio

- **Afirmação**: (a) Menu moderno do Windows 11 exige DLL nativa COM expondo `IExplorerCommand`, registro como `windows.comServer` + `windows.fileExplorerContextMenus` no manifesto do pacote (ou sparse package com identidade), e métodos de construção de menu rápidos — Explorer carrega o código no caminho da UI; legado `IContextMenu` cai para “Show more options”. (b) Overlay legado tem teto de 15 slots no image list do sistema (4 reservados; KB3106961: com >11 handlers só os primeiros 11 úteis, OneDrive consome 5 → restam ~6) e handlers não executam sob pastas CFAPI. (c) CFAPI substitui overlays por ícones padronizados/coluna de status, mas exige sync root registrado (Desktop Bridge), minifilter `cldflt.sys` somente NTFS, políticas de hidratação, e o provider implementando download p/ hidratação, notificação de mudança remota e merges — o sample oficial declara explicitamente não implementar merges. `[EV]` alta.
- **Primárias**:
  1. Microsoft Learn, “Add a File Explorer context menu command to a packaged desktop app” (atualizado 2026-07-17) — https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer — fetch 2026-12-12.
  2. Microsoft Learn, `IShellIconOverlay` (“currently fifteen slots… only if no satisfactory alternatives”) — https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nn-shlobj_core-ishelliconoverlay — fetch 2026-12-12; Microsoft KB3106961, “Icon overlay handlers aren't displayed” (15 slots, 4 reservados, OneDrive=5) — https://support.microsoft.com/kb/3106961 — fetch 2026-12-12.
  3. MicrosoftDocs/win32, “Build a Cloud Sync Engine that Supports Placeholder Files” (ms.date 2025-05-12; CFAPI/cldflt/NTFS-only/Desktop Bridge; sample sem merges) — https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/cfApi/build-a-cloud-file-sync-engine.md — fetch 2026-12-12.
- **Leitura**: `[INF]` alta para a existência do teto/contratos; `[INF]` média para esforço — o histórico mostra que paridade Windows tipo OneDrive migrou de COM ad-hoc para **posse do sync root** (CFAPI), que é outro produto que observar um mount alheio.

### P-08 — macOS separa Finder Sync (badge/menu sobre pasta local) de File Provider (posse do domínio); produtos reais pagam os dois modos e seus conflitos

- **Afirmação**: Finder Sync permite badges, menus customizados e toolbar buttons modificando o Finder para pasta local sincronizada com remoto. File Provider completo exige: domínios por conta, enumerators (root/working set/trash), `fetchContents`/`modifyItem`, sinais PushKit ou polling, App Groups/provisioning, UI extension para conflitos/auth — o sample oficial cobre exatamente essa superfície. O cliente Nextcloud documenta o ganho (keep downloaded, evict/free space, share no context menu, indicadores padronizados) **e** as fricções: File Provider + Finder Sync clássico não rodam em paralelo; sem `notify_push` a detecção remota atrasa por polling; “Edit locally” não abre arquivo do File Provider por restrição do SO; alias files quebram na primeira abertura. No Linux, o mesmo cliente exige pacote de integração por gerenciador (`nautilus-nextcloud`, `dolphin-nextcloud`, …). `[EV]` alta.
- **Primárias**:
  1. Apple Developer, “Finder Sync” — https://developer.apple.com/documentation/findersync.md — fetch 2026-12-12; Apple, “Synchronizing files using file provider extensions” (domínios, enumerators, fetch/modify, PushKit/polling, App Groups) — https://developer.apple.com/documentation/fileprovider/synchronizing-files-using-file-provider-extensions.md — fetch 2026-12-12.
  2. Nextcloud docs, “Using the Client” (overlays clássicos; sharing no Linux = pacote por file manager) — https://docs.nextcloud.com/server/latest/user_manual/en/desktop/usage.html — fetch 2026-12-12; Nextcloud docs, “Using the macOS File Provider” (known issues: conflito FinderSync×FileProvider, alias, Edit locally) — https://docs.nextcloud.com/server/latest/user_manual/en/desktop/macosfileprovider.html — fetch 2026-12-12.
- **Leitura**: `[INF]` média — mesmo projeto maduro e financiado mantém dois modos de integração macOS e um pacote por gerenciador Linux; a paridade “grátis” do ponto de vista do SO não aparece no histórico.

### P-09 — Loaders Linux cobram por gerenciador e por ABI/API: GNOME providers Python vs KDE plugin C++ compilado

- **Afirmação**: GNOME/nautilus-python expõe providers distintos (`InfoProvider` p/ emblemas/atributos, `MenuProvider` p/ itens de menu, `ColumnProvider`, `PropertiesModelProvider`), instaláveis por usuário em `XDG_DATA_HOME/nautilus-python/extensions` com restart do Nautilus; a migração p/ API 4.0 removeu `LocationWidgetProvider`, mudou assinatura do `MenuProvider` (sem `window`) e substituiu páginas de propriedades livres por modelo pré-definido — quebra de API entre versões. KDE exige C++: `KOverlayIconPlugin` (QObject, `Q_PLUGIN_METADATA`, KF6::KIOCore) com `getOverlays()` na thread principal que “must not block” (cache + sinal `overlaysChanged`); ações de contexto são outra superfície (`KAbstractFileItemActionPlugin`), como mostra o plugin Dolphin histórico do Insync (socket helper separado p/ overlay e menu). `[EV]` alta para contratos; `[EV]` média para o plugin Insync (README de repo 2014, API KDE5).
- **Primárias**:
  1. GNOME, nautilus-python Reference Manual — Overview (providers; paths XDG; restart Nautilus) — https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview.html — fetch 2026-12-12; migração API 4.0 via busca 2026-12-12 — https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-migrating-to-4.html.
  2. KDE API, `KOverlayIconPlugin` (KF6, getOverlays não-bloqueante) — https://api.kde.org/koverlayiconplugin.html — fetch 2026-12-12.
  3. GitHub, insynchq/dolphin-insync-plugin — README (context menu via `KAbstractFileItemActionPlugin`, overlay via `KOverlayIconPlugin`, helper `insync.sock`, “KDE5 API”) — https://github.com/insynchq/dolphin-insync-plugin — via busca 2026-12-12.
- **Leitura**: `[INF]` média — a matriz histórica é gerenciador × (overlay + menu) × versão de API (Nautilus 3→4, KF5→KF6), cada uma com loader/linguagem próprios; é a mesma conclusão do recheck local em `docs/adr/0007-desvios-da-stack.md:18-21` (Python só porque o loader Python instala por usuário; C++ só porque o plugin Qt/KF é subclasse C++), agora reverificada nas docs dos dois desktops.

### P-10 — Android/SAF é picker mediado por DocumentsProvider, não filesystem com overlay/menu persistente

- **Afirmação**: para participar, o serviço implementa `DocumentsProvider` (raízes por conta/dispositivo, IDs estáveis, flags `FLAG_SUPPORTS_WRITE/DELETE/THUMBNAIL` etc.); apps clientes **não** chamam o provider diretamente — precisam de `MANAGE_DOCUMENTS` (só o sistema) e passam por `ACTION_OPEN_DOCUMENT`/`ACTION_OPEN_DOCUMENT_TREE` com navegação explícita do usuário e grants URI estreitos; Android 11 restringe `OPEN_DOCUMENT_TREE` a raiz do volume interno/cartão confiável/`Download` e arquivos em `Android/data|obb`. `[EV]` alta para o contrato documentado.
- **Primárias**:
  1. Android Developers, “Open files using the Storage Access Framework” — https://developer.android.com/guide/topics/providers/document-provider — fetch 2026-12-12.
  2. Android Developers, `DocumentsProvider` API reference (permissão `MANAGE_DOCUMENTS` só do sistema; acesso somente via intents com seleção do usuário) — https://developer.android.com/reference/android/provider/DocumentsProvider — via busca 2026-12-12.
- **Leitura**: `[INF]` média — SAF entrega “abrir na agenda do picker do sistema”, não a experiência contínua de pasta montada com pin/overlay; quem adota SAF ainda encapsula o próprio backend/storage (`how your document provider physically stores data is up to you`).

### P-11 — O padrão que produtos mantidos repetem: motor/painel próprio + superfície fina e descartável no shell

- **Afirmação**: Nextcloud (clássico) usa socket/helper local e overlays que somem offline; Insync Dolphin usa helper com socket (`insync.sock`) separado dos dois plugins; Mountain Duck separa Online/Smart/Integrated; rclone GUI nem toca o gerenciador. Nos casos fetchados, a lógica cara (sync, hidratação, merges, auth) fica no motor/app e o plugin de shell é consumidor fino com cache e não-bloqueio — o mesmo desenho que o repo local já registrou como precedente (projeção efêmera + plugin O(1)), reverificado aqui nas primárias externas. `[EV]` média para o padrão descritivo; `[INF]` média para a generalização.
- **Primárias**:
  1. Nextcloud desktop usage/macosfileprovider (idem P-08) — overlays “when offline, does not show overlays”; FileProvider substitui a integração clássica — https://docs.nextcloud.com/server/latest/user_manual/en/desktop/usage.html + https://docs.nextcloud.com/server/latest/user_manual/en/desktop/macosfileprovider.html — fetch 2026-12-12.
  2. Insync Dolphin plugin README (helper socket, dois plugins) — https://github.com/insynchq/dolphin-insync-plugin — via busca 2026-12-12; Mountain Duck connect modes — https://mountainduck.io/ + https://docs.mountainduck.io/mountainduck/connect — fetch/busca 2026-12-12.
- **Contra-leitura interna**: o desenho “fino” não elimina a matriz — só a desloca para empacotamento/versões de loader (P-09) e para o motor (P-02/P-03).

### P-12 — Local, reverificado: este repo já entregou badge/projeção e recusou os mecanismos de posse que a paridade cheia exigiria

- **Afirmação**: ADR 0007 (aceita, 2026-12-12) registra Tier A shipped como necessidade sob condição — Python GNOME (1 arquivo embutido; loader nativo = `.so` C++ em dir de sistema em 3 ABIs; Rust rejeitado por FFI×3 sem binding mantido) e C++ Dolphin (subclasse `QObject` via factory KF; cxx-qt sem export de plugin Qt genérico suportado) — com gatilhos de revisão nomeados, e dívida aberta: proveniência do `.so` Dolphin resolvida por build hasheado em CI, mas compatibilidade Qt/KF em máquinas variadas segue `[NV]`. O prior-art local anterior (2026-12-11) registrou, na leitura desta data: código atual só projeta badge (sem payload de ação/percentage no overlay), extensão Dolphin/Nautilus sem menu provider, FR-005/SC-002/SC-003 da spec 001 como aspiração com tarefas T020–T026 não marcadas, e recusas registradas a CFAPI/File Provider/FUSE próprio/placeholders por pressuporem possuir a réplica (“oposto do observatório read-only”). `[EV]` alta para o texto da ADR (arquivo local lido); `[EV-mirror]` média para decide/validações espelhadas no prior-art-local (same-repo, não independente).
- **Primárias locais + corroboração externa**:
  1. `docs/adr/0007-desvios-da-stack.md:18-26,37` (Tier A, loader→linguagem, dívida 6 `.so` `[NV]`) — leitura 2026-12-12.
  2. `.specify/assessments/drive-parity-rclone/sources/prior-art-local.md` §§1–5,8 (FR-005/T020–T026 unchecked; badge-only; recusas CFAPI/FileProvider) — leitura 2026-12-12.
  3. Corroboração externa dos loaders: GNOME nautilus-python + KDE `KOverlayIconPlugin` (P-09) — mesma conclusão de custo por gerenciador fora do repo.
- **Nota de reverificação**: o prior-art-local citava pin de “20 testes Python” no `verify.sh` (F-32); a ADR 0007 atual registra a suíte em **30 testes** pinados (dívida 3 resolvida no ciclo 112) — tratar contagens do arquivo anterior como datadas, não correntes. `[EV]` média (discrepância entre os dois artefatos locais).

---

## Evidência contra

1. **“Impossível/ninguém entregou” é falso nos dois sentidos.** CFAPI (Windows) e File Provider (macOS) entregaram paridade real quando o fornecedor **possui** o sync engine: Mountain Duck 5 Integrated e Nextcloud File Provider documentam keep-downloaded/evict/share/histórico nas páginas fetchadas (P-06/P-08). `[EV]` alta para existência; `[NV]` para comportamento vivo nesta máquina. Contra a tese ingênua de impossibilidade — mas reforça que o caminho histórico de paridade é **tornar-se o motor**, não observar mount alheio.
2. **O teto de 15 overlays não bloqueia a rota CFAPI.** A própria doc CFAPI diz que ela “replaces legacy icon overlay Shell extensions” com ícones padronizados e coluna de status (P-07). Quem cita o teto como prova de inviabilidade no Windows está medindo a rota legada, não a rota de posse. `[EV]` alta.
3. **Linux sem Files On-Demand sustenta produto mantido.** abraunegg manteve por anos um cliente de sync completo sem on-demand (P-02), e onedriver manteve mount on-demand (P-03) — a ausência de paridade fina com OneDrive-Windows não impediu adoção/manutenção; logo “sem paridade de menu” ≠ “sem produto”. `[INF]` média (sem métricas de adoção fetchadas — ver Gaps).
4. **FUSE comunitário não morreu em bloco.** google-drive-ocamlfuse migrou para FUSE3 em 2026 (0.9.x) e onedriver lançou 0.15.0 em jan/2026 apesar dos comentários “dead” na issue #432 (P-03/P-04). Narrativas de morte de projeto solo precisam de data de release, não de percepção em issue. `[EV]` média.
5. **Restrição de filesystem do Dropbox foi revertida.** O anúncio ext4-only de 2018 (cobertura da época) contrasta com a página atual listando ext4/zfs/xfs/btrfs/eCryptFS (P-04) — decisão de suporte Linux já oscilou uma vez; `[EV]` média para o estado atual (página oficial fetchada), `[MT]` média para o vai-e-volta histórico (fontes secundárias datadas, não fetchadas como primárias neste eixo).
6. **Substituto pago já cobre a interseção conta×gerenciador para 3 nuvens.** Insync vende exatamente sync+integração de gerenciador+share para Google/OneDrive/Dropbox no Linux (P-05); RcloneView/mount cobre remotes arbitrários sem plugin por gerenciador (P-06). A lacuna residual provada por estas páginas é “remote rclone genérico × ação no gerenciador Linux”, não “nuvem no Linux” em geral. `[INF]` média.
7. **Local: badge-only já é um produto entregue, e painel-sem-shell é precedente mantido fora do repo.** rclone GUI oficial vive sem tocar o gerenciador (P-06); localmente, a projeção efêmera + plugins O(1) foram validados em sandbox (espelhos datados no prior-art-local §4, `[EV-mirror]`). Tratar “só badge” como falha pressupõe o escopo novo, não o entregue. `[EV-mirror]` média.

## Gaps abertos deste eixo

- **Adoção/demanda**: nenhum publisher fetchado publica usuários ativos por cliente (stars/commits ≠ usuários); preço Insync/Mountain Duck/RcloneView é lista pública 2026-12-12, sem custo total (horas de manutenção própria) de nenhum builder. `[NV]`
- **Manutenção das bordas citadas**: OneDriveGUI/DriveDeck (externos ao abraunegg), plugin Dolphin atual do Insync em Plasma 6/KF6 (README fetchado é KDE5/2014; forks Plasma 6 apareceram só em snippet de busca), compatibilidade Qt/KF do `.so` embarcado (dívida 6 da ADR 0007, `[NV]` local). `[NV]`
- **Não fetchados como primárias**: Syncthing (painel-only), ExpanDrive/RaiDrive/CloudMounter (concorrentes do Mountain Duck, só citados na página dele), GNOME Online Accounts/GVFS para OneDrive/Google em 2026, comportamento Flatpak/Snap dos loaders GNOME/KDE, Apple Developer Program/signing e custo de distribuição macOS/Windows além do contrato técnico. `[NV]`
- **Windows/macOS vivos**: nenhum comportamento de Explorer/Finder foi executado neste eixo; tudo é contrato/documentação + relato de produto (Nextcloud/Mountain Duck). `[NV]`
- **Preço/valores datados**: Insync US$39,99/US$49,99 e RcloneView US$19,80/US$99,80 são páginas de venda em 2026-12-12, sujeitas a promoção/regionalização; IceWarp/Apple US$99/ano citado em registro local anterior não foi reverificado em primária Apple neste eixo. `[NV]` parcial.
