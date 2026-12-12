# Restrições locais — stallite × expansão máxima de paridade

- **Slug**: `max-parity-experience-rclone` · **Eixo**: `restricoes-locais` · **Papel**: coletor de evidência (sem veredito)
- **Data da coleta**: 2026-12-12 · **Head observado**: `4b2cbff` (`git rev-parse --short HEAD`)
- **Entrada**: `.specify/assessments/max-parity-experience-rclone/intake.md:1-51`
- **Selos**: `[EV]` = lido/executado nesta coleta com saída observada; `[NV]` = não verificado; `[INF]` = inferência declarada do coletor. **Confiança**: alta/média/baixa por achado.
- **Nota de proveniência**: no início da coleta, `git status --short` já mostrava `M OBJETIVO.md`, `M ROADMAP.md` pré-existentes (não tocados por este coletor); linhas abaixo são da árvore de trabalho lida em 2026-12-12.

## Achados (R-01..)

### R-01 — Estado operacional só no rclone; sem banco/conta local `[EV]` · confiança alta
Fonte: `.specify/memory/constitution.md:48` (princípio VII, MUST) — remotes, cache VFS, uploads e jobs só em config/RC do rclone; `StateStore` só `Preference` + conexão, escrita atômica `0o600`; "Nenhum banco local, SQLite, Postgres, ORM ou IdP". Reforço: `OBJETIVO.md:28,36,54` (anti-metas §7) e `OBJETIVO.md:33` (invariante 2/5). **Alcance**: veda conta/identidade própria, índice/histórico local persistido, cota/contabilidade local e qualquer 2ª fonte de verdade de sync/cache/upload; pin simulado gravando retenção local colidiria se virasse estado persistido novo fora das 6 chaves de `Preference` (`AGENTS.md:7`).

### R-02 — Fonte única de estado; apresentação e plugins nunca falam com RC `[EV]` · alta
Fonte: `constitution.md:48` ("Nenhuma apresentação lê diretamente RC, arquivo de config do rclone ou arquivo de preferências"); `OBJETIVO.md:32,57` (invariante 1, anti-meta); `docs/adr/0005-projecao-efemera-de-overlay.md:11-16` (projeção derivada efêmera, TTL 5 s, leitura expirada = sem emblema, "Sem daemon"); `AGENTS.md:39-40` (publisher/plugins leitores O(1), sem chamadas rclone/RC/rede do plugin). **Alcance**: Explorer/Finder/SAF que consultem RC direto, sondem rede no menu ou por arquivo, ou mantenham estado próprio colidem — inclusive com ADR 0005, cujas alternativas rejeitadas incluem extensão→RC, helper CLI por arquivo e daemon (`0005…:34-37`).

### R-03 — Segurança de RC/segredos/path é teto, não piso negociável `[EV]` · alta
Fonte: `constitution.md:62-64` (loopback; auth obrigatória fora dele; recusa antes de conectar; segredos `0o600`/`CredentialRef`/comparação em tempo constante; `PathValidator` antes de qualquer I/O; fora do mount = `Unmanaged`). Reforço operacional mais estrito que o domínio: `AGENTS.md:33,35-36` (`HttpRcClient` loopback-only; segredo nunca em `Debug`/DTO/erro; `FileStateStore` rejeita chaves estranhas; symlink cap 40 saltos). **Alcance**: broker/ações em nova superfície não podem carregar credencial no shell (`AGENTS.md:40`: socket fala verbo+paths), nem expor RC não-loopback sem auth (`OBJETIVO.md:34,56`).

### R-04 — Orçamento de desempenho limita largura de qualquer expansão `[EV]` · alta
Fonte: `constitution.md:66` (p95 ≤5 s VFS→painel/overlay; ≤1 consulta/50 entradas visíveis; ≤4 consultas/ciclo; nenhuma por arquivo acima de 1.000 entradas; alvo 10k/200; UI não bloqueia); `OBJETIVO.md:39,59` (invariante 8, anti-meta de varredura); `shell_integration/dolphin/README.md:3-7` (resposta O(1) de cache em memória, sem processo/rede). **Alcance**: busca em nuvem varrendo tudo, histórico por arquivo síncrono ou polling contínuo por superfície esbarram no orçamento — não é só "mais código", é teto normativo de consultas.

### R-05 — Princípios I–III/V e gates: determinismo, proptest, lint máximo, TDD `[EV]` · alta
Fonte: `constitution.md:8,14,20,32-34,74-76` (I determinístico primeiro; II invariantes em `proptest`; III `fmt max_width=100`, `clippy::pedantic=deny`, `-D warnings`, `unsafe=forbid`; V fluxo SDD R1–R7 sem pular portaria; TDD com `EXPECT RED`; gate `./verify.sh` em ordem, "Nenhum gate é relaxado para obter verde" `:75`). Gate executável: `verify.sh:5-34` (fmt→clippy→nextest→deny/audit→Python pinado→docs→npm check/unit/e2e→secrets). **Alcance**: cada item novo de paridade entra com fixture/contrato antes do código, cobertura proptest quando tocar invariante e passagem nos três registros de comando Tauri (`AGENTS.md:45`); "atalho" para demonstrar paridade não tem caminho no gate.

### R-06 — Princípio VIII: contrato de status trocável, nunca congelado `[EV]` · alta
Fonte: `constitution.md:54-58` (dois formatos fork/upstream; escolha em config externa; conversão só na camada de acesso; suíte 20/20 nos dois; resposta do mantenedor `[NV]`, risco carregado); `OBJETIVO.md:37,58`. **Alcance**: nenhuma superfície nova (Explorer/Finder/SAF) pode nascer acoplada ao formato fork; toda expansão visual carrega custo duplicado de adaptador+conformidade nos dois parsers (`AGENTS.md:34`).

### R-07 — Hierarquia normativa fecha a porta a "GO por declaração" sem emenda `[EV]` · alta
Fonte: `constitution.md:80-82` (ordem: constituição → stack → spec/plan → ADRs → `AGENTS.md`; emendas exigem PR + SemVer + changelog + revisão; "Violação de princípio MUST exige ajustar os artefatos, nunca diluir a regra"); `OBJETIVO.md:3,66` (subordinado à constituição; mesma ordem). O intake registra voz do operador declarando decisão já tomada (`intake.md:30-32`) **e** a pergunta aberta NC-3 (`intake.md:51`: quais itens exigem emenda para entrar no shape). Este coletor não resolve o conflito; evidencia que, pela hierarquia escrita, intenção declarada ≠ dispensa de emenda. Confiança alta quanto ao texto; `[NV]` quanto à intenção emendada.

### R-08 — Plataformas-alvo são normativas; entrega Win/mac/Android é 0% `[EV]` · alta
Fonte: `constitution.md:67` (Linux Nemo/Nautilus/Dolphin; macOS Finder Sync; Windows shell overlay/icon handlers; Android SAF sem mount/root; ausência de mecanismo degrada com aviso); `specs/001-…/spec.md:97,112-113,129` (FR-005, FR-020/021, SC-002 4/4); estado: `OBJETIVO.md:74-76` (Explorer/Finder 0% sem venue; P4/SAF 0% sem venue); `ROADMAP.md:35-37,55,98,105-106`. Evidência de código nesta coleta: `ls apps/android` → ausente; `apps/desktop/src-tauri/src/commands/overlay.rs:19` → `COMPILED_OVERLAY_ADAPTERS = &[]`. Tarefas escritas seguem abertas: `specs/001-…/tasks.md:87-88` (T023 Windows, T024 Finder), `:126-132` (T033–T036 SAF).

### R-09 — ADR 0007 Tier A: linguagem do shell é imposta pelo loader, por plataforma `[EV]` · alta
Fonte: `docs/adr/0007-desvios-da-stack.md:19-21` — GNOME = Python (1 arquivo, 524 linhas embutido; loader Python per-user; loader nativo `.so` C++ de sistema em 3 ABIs; Rust exigiria FFI ×3 sem binding mantido); Dolphin = C++ (2 plugins, 468 linhas; subclasse `QObject` via factory KF; cxx-qt sem export de plugin Qt genérico suportado). Conferido por contagem nesta coleta (2026-12-12, `wc -l`): `rclone_overlay.py=524`, `rcloneactionplugin.cpp=211`, `rcloneoverlayplugin.cpp=257` (soma C++ = 468). **Alcance**: cada superfície nova tende a virar Tier A próprio (linguagem/provider do ecossistema), não reuso da stack Rust+Svelte — custo não é "um adaptador a mais", é uma linguagem/runtime de plataforma a manter.

### R-10 — Desvio novo exige registro datado + gatilho de revisão na ADR 0007 `[EV]` · alta
Fonte: `docs/adr/0007-desvios-da-stack.md:25` ("nenhum item fora da stack entra sem necessidade ancorada em fonte datada + gatilho de revisão escritos aqui", emenda à ADR, não prosa solta); dono/cadência `:26,62`; registro pode apodrecer se ignorado `:43`. Reforço: `AGENTS.md:98`. **Alcance**: COM C++ (Windows), Swift/ObjC (Finder Sync) e Kotlin (SAF) cada um precisa nascer como emenda à ADR 0007 com necessidade datada — fricção de governança anterior a qualquer código.

### R-11 — Broker/projeção atuais são Linux-cêntricos e vivem com o app `[EV]` · alta
Fonte: `AGENTS.md:40-41` (broker Unix socket no runtime dir, vida = vida do app, mounts = snapshot de partida fail-closed, sem `XDG_RUNTIME_DIR` não há broker nem projeção por desenho; payload Python com precedência override-completo-ou-erro, sem fallback silencioso; `.so` Dolphin não embutido, staging CI/release hash-conferido); `docs/adr/0005…:12,16,29` (projeção em runtime dir/`0700`/`0600`; no macOS futuro, container do App Group; sem app, TTL neutraliza em ≤5 s; "overlays sempre presentes estilo Dropbox" fora até decisão separada). **Alcance**: portar ações lite para Win/mac/Android exige redesenhar transporte/credencial/vida do canal por SO (hoje: arquivo TTL + socket Unix); manter menu com app fechado exige daemon — vedado pelo desenho atual (`OBJETIVO.md:105`).

### R-12 — `Preference` existe em domínio/infra mas não está fiado no app `[EV]` · alta
Fonte: `AGENTS.md:7`, `OBJETIVO.md:33`, `ROADMAP.md:32,97` (store de 6 chaves completo e testado; app Tauri persiste só tema em `localStorage`; fiar ou emendar o invariante é decisão pendente). **Alcance**: itens de paridade que pressuponham preferências/roots/conta persistidas por superfície (ex.: roots do Finder Sync, conta SAF) não têm substrato fiado hoje.

### R-13 — Venue deste host: Linux; toolchains Win/mac/Android ausentes `[EV]` · alta (execução local 2026-12-12)
Fonte: coleta por shell (`uname`, `command -v`, `adb devices`) — host `Linux 7.3.8-200.fc44.x86_64`; **ausentes**: `gradle`, `kotlinc`, `kotlin`, `xcodebuild`, `swift`, `cl.exe`, `msbuild`, `emulator`, `moc`; `ANDROID_HOME`/`ANDROID_SDK_ROOT`/`JAVA_HOME` vazios; `~/Android/Sdk` e `/opt/android-sdk` inexistentes; `adb devices` → lista vazia (daemon subiu, zero devices); presentes e irrelevantes sem SDK: `java 25.0.5.1`, `adb`, `dotnet` (sem `cl`/`msbuild`/Windows SDK confirmado). Corrobora `ROADMAP.md:37,105` ("sem device/emulador nem toolchain gradle/kotlinc confirmados"). **Alcance**: Windows/macOS/Android não são "trabalho remoto neste host" — exigem venue externa (SO/device/emulador + toolchain) que hoje não está evidenciada.

### R-14 — FUSE real: divergência binário-presente × permissão documentada `[EV]`+`[NV]` · média
Fonte documental: `AGENTS.md:102`, `OBJETIVO.md:75`, `ROADMAP.md:36` ("sem permissão `fusermount3`", mount FUSE real `[NV]`). Execução nesta coleta (2026-12-12): `fusermount3 3.18.3` presente, `/dev/fuse` gravável pelo usuário, mas `/mnt/rclone` ausente e **nenhum mount foi tentado/provado**. **Leitura evidenciada**: presença de binário/device não prova permissão de mount útil ponta a ponta; o selo documental `[NV]` permanece até probe de mount+leitura/escrita. Lacuna registrada em Gaps.

### R-15 — Superfície de teste real por plataforma é assimétrica `[EV]` · alta
Fonte: `verify.sh:17-23` (Python Nautilus pinado "Ran 30 tests" — qualquer teste novo exige atualizar a linha); `AGENTS.md:6` (Dolphin C++ **fora** do `verify.sh` local; build só CI/release em container + hash-check; "Never expect local verify.sh to prove Dolphin"); `shell_integration/dolphin/README.md:57-60` (CMake **nunca configurado neste host**, só `moc`+`g++` manual verificado); `docs/adr/0007…:23` (9 labs Tier C provam manager real); `.github/workflows/ci.yml:27,67,91,286` (jobs em `ubuntu-latest`), `:191,201,220,251,265` (heavy: `rcd` real `--ignored`, smoke Tauri, Dolphin container, install limpa, latência — tudo camada Linux). `[NV]` restantes: compatibilidade Qt/KF do `.so` em máquinas variadas (`adr0007…:37,58`), sessão Wayland real e temas além de Adwaita/Yaru (`intake.md:26`). **Alcance**: CI atual não prova Explorer, Finder nem SAF em nenhum runner evidenciado nesta coleta (grep por `windows|macos` em `ci.yml` sem hits além de `ubuntu`).

### R-16 — Itens REJECT do assess anterior mapeiam 1:1 nas anti-metas `[EV]` · alta
Fonte: `.specify/assessments/drive-parity-rclone/decision.md:30-36,45,56` (pin simulado, liberar-espaço `forget≠evict`, share por pessoa, motor de sync contínuo, conta/busca/cota/web = REJECT; percentual no emblema = AVOID; condições: canal in-process sem credencial, gating por cache, sem promessa de expiração, sem app = sem menu, nunca daemon); `OBJETIVO.md:98-107` (mesma fronteira por item, com §7 como fundamento). **Alcance**: reabrir qualquer REJECT exige emenda constitucional/anti-metas (R-07), não backlog comum — o próprio `OBJETIVO.md:107` diz "nunca por acúmulo de features".

### R-17 — Itens DEFER/AVOID têm gatilho nomeado, não são "só venue" `[EV]` · alta
Fonte: `OBJETIVO.md:95-97` ("Baixar cópia para local escolhido" DEFER — chooser por shell é trabalho próprio, spike dedicado; versões/atividade/lixeira DEFER — sem list/restore uniforme no RC, reabrir se upstream expuser); `OBJETIVO.md:87` + `decision.md:36` (percentual no emblema AVOID permanente de desenho — emblema é nome de ícone, número já está no painel). **Alcance**: DEFER depende de primitiva upstream ou spike por shell (não resolvido com venue); AVOID é decisão de desenho registrada, cuja reversão também pede assess próprio.

### R-18 — Custo primário Windows (Explorer): COM in-process + registro + dois caminhos `[EV]`+`[INF]` · confiança alta nos fatos, média na extrapolação
Fonte primária (buscada 2026-12-12, URL sanitizada sem query): Microsoft Learn, "Add a File Explorer context menu command to a packaged desktop app" — `learn.microsoft.com/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer`: DLL nativa implementando COM `IExplorerCommand`; manifesto registra `windows.comServer` (CLSID, path da DLL) e `windows.fileExplorerContextMenus`; Explorer carrega o código **na experiência do shell** e métodos `GetTitle/GetIcon/GetState` devem ser rápidos, sem trabalho caro no caminho da UI (operar só após `Invoke`). Microsoft Learn, "How to Implement Icon Overlay Handlers" — `learn.microsoft.com/windows/win32/shell/how-to-implement-icon-overlay-handlers`: handler é objeto COM in-process (DLL) com `IShellIconOverlayIdentifier` (`GetOverlayInfo`/`GetPriority`/`IsMemberOf`); Microsoft Learn, "How to Register Icon Overlay Handlers" — chave `…ShellIconOverlayIdentifiers` sob `HKLM` com CLSID. `[INF]` de manutenção: processo Explorer hospeda a DLL (crash/lentidão = shell), exige toolchain Windows/C++ e SDK ausentes aqui (R-13), e convive com dois modelos de integração (registro clássico × pacote/manifesto) — cada um com matriz de teste própria. Gap: assinatura/distribuição não evidenciada em fonte local (ver Gaps).

### R-19 — Custo primário macOS (Finder Sync): extensão separada, roots monitorados `[EV]`+`[INF]` · alta nos fatos, média na extrapolação
Fonte primária (2026-12-12): Apple Developer Documentation, "Finder Sync" — `developer.apple.com/documentation/findersync`: subclasse de `FIFinderSync` para badges/menus customizados/toolbar; protocolo com `beginObservingDirectory(at:)`, `requestBadgeIdentifier(for:)`, `menu(for:)`; "Finder Sync" em App Extension Programming Guide (arquivado): registrar pastas monitoradas, badges até 320×320, menus contextuais por tipo. Apple, "App and system extensions" — `developer.apple.com/documentation/technologyoverviews/app-extensions`: extensão é bundle separado que embarca no app e pode ser lançada pelo sistema independentemente. `[INF]`: exige Xcode/macOS (ausentes, R-13), conjunto `directoryURLs` mantido em sincronia com mounts/roots (hoje snapshot fail-closed, R-11), e o próprio repo já antecipa container do App Group como transporte futuro (`adr0005…:12`). Badge deve ser definido só para item já exibido — vocabulário pequeno e assíncrono, não sonda por arquivo (convergente com R-02/R-04).

### R-20 — Custo primário Android (SAF/Kotlin): provider exportado + SDK/Gradle obrigatórios `[EV]` · alta
Fonte primária (2026-12-12): Android Developers, "Create a custom document provider" — `developer.android.com/guide/topics/providers/create-document-provider`: declarar `<provider>` com `android:exported=true`, permissão `MANAGE_DOCUMENTS`, authority `<package>.documents`, intent `DOCUMENTS_PROVIDER`; subclasse de `DocumentsProvider` implementando no mínimo `queryRoots/queryChildDocuments/queryDocument/openDocument`, com colunas Cursor obrigatórias; amostra oficial pré-requisitos via Android SDK + Gradle. Enquadramento local: `constitution.md:71` (`apps/android/provider/` em Kotlin), `spec…/plan.md:17` ("Kotlin apenas onde a API Android o exige"), `spec…/tasks.md:127,131-132` (proptest de mapeamento de 10 estados→colunas SAF, testes de URI traversal, fallback sem provedor). `[INF]`: provider **exportado** amplia superfície de ataque além do app (R-03) e `openDocument` precisa servir bytes do cache/VFS sem criar segunda fonte de verdade (R-01) — a ponte de status sobre `StatusSource` está desenhada (`plan.md:159`) mas não implementada (`apps/android` ausente, R-08).

## Tabela item × restrição

Legenda de classe (evidência, não veredito): **INV** = colide com invariante/anti-meta vigente · **VENUE** = sem colisão de desenho evidenciada, bloqueado por venue/toolchain · **COND** = condicional a primitiva upstream ou spike próprio · **DESENHO** = decisão de desenho registrada (AVOID/ADOPT/ADAPT anterior).

| Item de paridade | Classe | Restrições (IDs) | Fonte-chave |
|---|---|---|---|
| Emblemas de status no FM (Linux) | DESENHO (entregue) | R-02, R-04, R-06 | `OBJETIVO.md:86`, `decision.md:26` |
| Atualizar listagem + link público gated no FM | DESENHO (entregue, ADAPT) | R-02, R-03, R-11 | `OBJETIVO.md:88`, `decision.md:27-28,45` |
| Percentual dentro do emblema | DESENHO (AVOID) | R-04 | `OBJETIVO.md:87`, `decision.md:36` |
| Baixar cópia p/ local escolhido (chooser) | COND | R-09, R-15 | `OBJETIVO.md:95`, `decision.md:29` |
| Versões/atividade/lixeira na UI | COND | R-01, R-06 | `OBJETIVO.md:96`, `decision.md:33` |
| Pin "sempre neste dispositivo" (simulado) | INV | R-01, R-16 | `OBJETIVO.md:100`, `decision.md:30` |
| "Liberar espaço" por arquivo | INV | R-01, R-16 | `OBJETIVO.md:101`, `decision.md:31` |
| Share por pessoa/permissões; link com expiração | INV | R-01, R-03, R-16 | `OBJETIVO.md:102`, `decision.md:32,45(iii)` |
| Motor de sync contínuo (seletivo/pausa/conflitos) | INV | R-01, R-02, R-04, R-16 | `OBJETIVO.md:103`, `decision.md:34` |
| Conta/login, busca em nuvem, cota, web, notificações, colaboração | INV | R-01, R-16 | `OBJETIVO.md:104`, `decision.md:35` |
| Backend novo, telemetria, login de usuário final, DB local | INV | R-01, R-07 | `OBJETIVO.md:28,54,60` |
| Daemon/tray mantendo menu com app fechado | INV | R-02, R-11, R-16 | `OBJETIVO.md:105`, `adr0005…:16,29` |
| Explorer overlay + ações lite (equiv. spec 005) | VENUE (+Tier A) | R-08, R-09, R-10, R-13, R-15, R-18 | `OBJETIVO.md:93`, `tasks.md:87` |
| Finder Sync overlay + ações lite | VENUE (+Tier A) | R-08, R-09, R-10, R-13, R-15, R-19 | `OBJETIVO.md:93`, `tasks.md:88` |
| Android SAF `DocumentsProvider` + estado | VENUE (+Tier A) | R-08, R-09, R-10, R-13, R-15, R-20 | `OBJETIVO.md:94`, `tasks.md:126-132` |
| Provar mount FUSE real / RC real por plataforma | VENUE (prova) | R-13, R-14, R-15 | `ROADMAP.md:36,79,106` |

## Evidência contra a expansão (síntese, sem veredito)

1. **Fronteira de produto já escrita em três camadas concordantes** — constituição (`:48,62-67`), anti-metas (`OBJETIVO.md:51-62`) e assess anterior (`decision.md:30-36,45`): pin simulado, liberar-espaço, share-por-pessoa, sync-ownership, conta/busca/cota e daemon caem por invariante, não por falta de venue (R-01, R-02, R-16).
2. **Hierarquia**: remover qualquer INV exige emenda à constituição com PR/SemVer/changelog (R-07, `constitution.md:82`) — a declaração de voz do operador no intake (`intake.md:30`) convive com NC-3 aberta (`intake.md:51`), e nenhum dos dois textos, por si, emenda a constituição.
3. **Multiplicação por superfície**: cada SO novo soma (a) linguagem Tier A imposta pelo loader (R-09/R-18/R-19/R-20), (b) emenda à ADR 0007 (R-10), (c) transporte credencial-free próprio (R-11), (d) matriz de teste real inexistente hoje (R-15) — custo estrutural por plataforma, não margem de features no mesmo shell.
4. **Teto de consultas e frescor** (R-04) e **contrato duplo não congelado** (R-06) limitam profundidade por arquivo em qualquer superfície nova.
5. **Substrato pendente**: `Preference` não fiado (R-12), `COMPILED_OVERLAY_ADAPTERS` vazio (R-08), `apps/android` inexistente (R-08), transporte Win/mac não desenhado em ADR (R-11; só menção futura em `adr0005…:12`).
6. **Governança de evidência**: `[NV]` não vira `[EV]` por inferência e tarefa T### só marca com evidência (`constitution.md:76`, `AGENTS.md:99`) — percentuais de paridade por superfície nova nasceriam `[NV]` até venue+lab dedicados (R-13/R-15).

## Gaps

- **G-01** `[NV]`: nenhum desenho/ADR local de transporte app↔shell para Windows (named pipe/arquivo equivalente) nem para macOS além da menção ao App Group (`adr0005…:12`); vida/ciclo de extensão e assinatura/notarização (Apple) e assinatura/instalador (Microsoft) sem fonte primária coletada neste eixo — R-18/R-19 param nos mecanismos de extensão.
- **G-02** `[NV]`: canais de distribuição/atualização por plataforma (lojas, notarização, sideload) não constam das fontes locais lidas; não afirmados.
- **G-03** Divergência R-14: binário/device FUSE presentes × permissão de mount documentada ausente — falta probe de mount real nesta coleta (não executado por ser destrutivo de estado do host? não tentado) para promover/rebaixar o `[NV]`.
- **G-04** `[NV]` upstream: resposta sobre contrato de status (`constitution.md:56`) afeta custo de toda superfície nova (dois adaptadores, R-06).
- **G-05** `[NV]`: matriz de versões Android/API/SDK, pool de devices/emuladores e política de `minSdk` sem definição local; toolchain aqui ausente (R-13/R-20).
- **G-06** Dívida de stack aberta que toca UI nova: Tailwind v4/shadcn/lucide prescritos e não ligados (`adr0007…:35` dívida 4; `AGENTS.md:56`) — expansão visual no painel herda essa pendência se/de quando ligar.
- **G-07** `[NV]` reconciliação NC-3 (`intake.md:51`): intenção de emendar constituição/anti-metas vs. manter fronteira — eixo de restrições evidencia o obstáculo, não a intenção.
- **G-08** Estimativas de esforço/prazo por superfície: nenhuma fonte local ou primária coletada quantifica custo em tempo — apenas mecanismos e multiplicadores estruturais (R-09, R-18–R-20); qualquer número seria invenção.
