# Capacidades reais — rclone-desktop-integration vs README.md atual

- **Axis**: `capacidades-reais` (assess `readme-rewrite`, intake 2026-12-14)
- **HEAD observado**: `797b4d9` (branch `dev`, conforme intake) · **produto**: `0.0.9-alpha` [EV high — source: `apps/desktop/src-tauri/tauri.conf.json:3-5`, `apps/desktop/src-tauri/Cargo.toml:4-5`]
- **Método**: leitura de fontes primárias do repo (código Tauri/Svelte, specs 005–007, `release.yml`, `CHANGELOG.md`, `AGENTS.md`, ADRs) + fontes externas primárias (rclone.org, api.github.com). Nenhuma execução do app nem inspeção de daemon real nesta fonte — o que não foi provado ao vivo está marcado `[NV]`.
- **Labels**: `[EV]` verificado em leitura de fonte primária · `[EV-mirror]` espelho/publicação externa lida · `[MT]` material/testemunho no repo sem prova viva · `[NV]` não verificado · `[INF]` inferência. Números sem fonte+config+data = `[NV]`.

## (a) O que o produto REALMENTE faz hoje (shipped, rastreado à fonte)

### Identidade e forma de entrega

| # | Capacidade | Label | Fonte |
|---|---|---|---|
| A1 | App desktop Tauri 2 + Svelte 5 ("VFS Observatory"), não uma simples coleção de extensões: painel local-first sobre a RC API em loopback, sem duplicar o estado operacional do rclone (remotes/cache/uploads/jobs ficam no rclone). | `[EV]` high | `apps/desktop/src-tauri/tauri.conf.json:40-41` ("longDescription"); `apps/desktop/src-tauri/Cargo.toml:13` (`tauri = "=2.13.0"`) |
| A2 | Versão `0.0.9-alpha` sincronizada em 3 sítios vivos e pré-release. | `[EV]` high | `tauri.conf.json:4`; `Cargo.toml:5`; `CHANGELOG.md:3-5` |
| A3 | Instaladores por formato `.deb` **e** `.rpm` na mesma tag, com gate por formato (rerun anexa só o asset ausente) e build-before-create da release. | `[EV]` high | `tauri.conf.json:28-31` (`"targets": ["deb","rpm"]`); `.github/workflows/release.yml:37-38,49-75,151-201`; `specs/007-platform-installers/spec.md:55-60` (FR-001..FR-006) |
| A4 | Release `v0.0.9-alpha` publicada em 2026-12-14 com dois assets: `.deb` (amd64, 3.696.456 B) e `.rpm` (x86_64, 3.703.131 B). Existência do asset ≠ instalação provada em toda distro (ver `[NV]`). | `[EV-mirror]` high | `https://api.github.com/repos/lfgranja/rclone-desktop-integration/releases/tags/v0.0.9-alpha` (lido 2026-12-14; assets `rclone-desktop-integration_0.0.9-alpha_amd64.deb`, `rclone-desktop-integration-0.0.9-alpha-1.x86_64.rpm`) |
| A5 | Plugin Dolphin (C++) recompilado no container `fedora:44` e estagiado (com hash conferido) em `resources/overlay-payload/` dentro dos bundles `.deb`/`.rpm`; `.so` do Dolphin **não** é embutido pelo build local. | `[EV]` high | `.github/workflows/release.yml:81-100,185-201`; `AGENTS.md:6` (split coverage) |

### Superfícies do app (painéis)

| # | Capacidade | Label | Fonte |
|---|---|---|---|
| A6 | Painel de status por path: consulta o estado canônico (10 estados — `LocalAvailable, Uploading, PendingUpload, Partial, RemoteOnly, Error, Disconnected, Unavailable, CacheRestarting, Unmanaged`) com auto-refresh de 2 s; paths monitorados via `?paths=`/`PathManager` (lista de paths para o painel, **não** seleção de sync). | `[EV]` high | `apps/desktop/src/App.svelte:354-359,453,462`; `apps/desktop/src/lib/design/states.ts:26-113`; `apps/desktop/src/lib/components/PathManager.svelte:30-35` |
| A7 | Gestão de remotes pela RC API: listar, **criar, atualizar, remover, montar e desmontar** remote (mutações reais via RC, não só leitura). | `[EV]` high | `apps/desktop/src-tauri/src/main.rs:25-28,112-119` (comandos registrados); `apps/desktop/src-tauri/src/commands/remotes.rs` (`create_remote`, `update_remote`, `remove_remote`, `mount_remote`, `unmount_remote`); `apps/desktop/src/lib/components/RemoteManager.svelte:53,81,273-280` |
| A8 | Painel de transferências: linhas em curso com velocidade/ETA quando válidos, botão **Parar** por job (`group == "job/N"` derivado de `/core/stats`, sem poll de `/job/list`), seções **Concluídos** e **Falharam** (ids retidos na sessão, sem texto de erro do daemon; job parado pelo usuário nunca aparece como falha) e **cota por remote** gated pela feature do backend. | `[EV]` high | `apps/desktop/src/lib/components/TransfersPanel.svelte:41-42,99-122,133-156`; `apps/desktop/src-tauri/src/main.rs:127-132`; `CHANGELOG.md:5,9,13`; `specs/006-max-parity-experience-rclone/spec.md:75-78` (FR-006..FR-008) |
| A9 | Ações de paridade gated: cota do remote e link público só quando a feature do backend está provada em cache app-side; nenhuma superfície rotula expiração de link sem prova por backend. | `[EV]` high | `specs/006-max-parity-experience-rclone/spec.md:77-79` (FR-008, FR-009); `specs/005-drive-parity-rclone/spec.md:49-50` (FR-005, FR-006) |

### Overlays de file manager + broker

| # | Capacidade | Label | Fonte |
|---|---|---|---|
| A10 | Emblemas/status no file manager por **projeção efêmera** publicada pelo app (`overlay-projection.json` sob `$XDG_RUNTIME_DIR/rclone-desktop-integration/`, TTL 5 s por padrão): snapshot expirado/ausente = sem emblema. Plugins são leitores O(1) — nunca consultam rclone/RC/rede. | `[EV]` high | `AGENTS.md` (seção Overlays & broker); `apps/desktop/src-tauri/src/main.rs:59-71` |
| A11 | Broker em socket Unix (`broker.sock` no mesmo runtime dir `0700`), vivo só enquanto o app vive, verbos fixos `REFRESH`/`PUBLICLINK` (spec 005) estendidos por `DOWNLOAD_COPY` (spec 006): payload = verbo+paths canônicos, sem credencial no plugin; mounts são snapshot fail-closed (RC fora do ar na subida ⇒ tudo gated). | `[EV]` high | `specs/005-drive-parity-rclone/spec.md:45-54` (FR-001..FR-011); `libs/infra/src/overlays/broker.rs:581-612`; `apps/desktop/src-tauri/src/main.rs:72-94` |
| A12 | `DOWNLOAD_COPY` só estaciona a seleção (TTL pendente 120 s) e responde `PICKER_REQUIRED`: o destino é escolhido **dentro do app** (`pending_copy_request`/`confirm_copy`/`cancel_copy`), nunca enviado pelo plugin. | `[EV]` high | `libs/infra/src/overlays/broker.rs:551-590,1082`; `apps/desktop/src-tauri/src/main.rs:127-129`; `specs/006-max-parity-experience-rclone/spec.md:71-74` (FR-002..FR-005) |
| A13 | Instalação/remoção dos overlays a partir do próprio app (comandos Tauri): família Python (Nautilus/Nemo/**Caja**) e Dolphin (C++), com disponibilidade por host detectada (Qt/KF). Payload Python embutido no binário via `include_bytes!` (script + 6 SVGs + PNGs nos 4 tamanhos); override `RCLONE_OVERLAY_PAYLOAD_DIR` incompleto ⇒ erro fixo "overlay payload is not available", **sem fallback silencioso**. | `[EV]` high | `apps/desktop/src-tauri/src/main.rs:120-126`; `apps/desktop/src-tauri/src/commands/overlay.rs:74,83,297-426,460` |
| A14 | Sem `XDG_RUNTIME_DIR`: **não há broker nem projeção** — comportamento por design, não erro. | `[EV]` high | `AGENTS.md` (Overlays & broker); `apps/desktop/src-tauri/src/main.rs:61-71,89-94` |

### Requisitos de ambiente (o README atual omite todos)

| # | Capacidade/requisito | Label | Fonte |
|---|---|---|---|
| A15 | `RCLONE_CREDENTIAL_ROOT` **obrigatório**: sem ele o app falha na subida ("required for the authenticated loopback RC"); o material da credencial RC deve ser UTF-8 `username:password`. | `[EV]` high | `apps/desktop/src-tauri/src/main.rs:38-47` |
| A16 | Endpoint RC: padrão `http://127.0.0.1:5572` (`RCLONE_RC_ENDPOINT`), modo `AuthenticatedLoopback`; o cliente HTTP é **mais estrito** que o domínio — só loopback, só `http://`, sem userinfo/porta 0 (rejeitado antes de qualquer socket). | `[EV]` high | `apps/desktop/src-tauri/src/main.rs:33-36`; `libs/infra/src/rc/http_client.rs:148,177-179,1014-1034` |
| A17 | `RCLONE_DESKTOP_MOUNT_ROOT` (padrão `/mnt/rclone`) define a raiz sob a qual o app monta/desmonta remotes via RC (`mount_remote`/`unmount_remote`) — o app pode montar ele mesmo, não depende de um `rclone mount` manual prévio. | `[EV]` high | `apps/desktop/src-tauri/src/main.rs:55-56`; `apps/desktop/src-tauri/src/commands/remotes.rs:327-361,386-400` |
| A18 | `RCLONE_RC_CONTRACT` seleciona o formato de contrato (`fork` vs `upstream`), inválido cai para fork. | `[EV]` high | `AGENTS.md` (Infra & security); `apps/desktop/src-tauri/src/main.rs:48-53` |
| A19 | Mock mode é explícito (`?mock=1`, clientes determinísticos + `window.__*Panel` para Playwright); produção nunca cai para mock. | `[EV]` high | `AGENTS.md` (Frontend); `apps/desktop/src/App.svelte:86-88,283-331` |

### Fora do produto (não confundir com o app)

| # | Item | Label | Fonte |
|---|---|---|---|
| A20 | A árvore Python/GTK (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`) é **legado Tier D inerte** (ADR 0004/0007): presente na árvore, fora do `verify.sh`, referenciada só pelo tooling próprio. `gui/main.py` é um GUI GTK4 antigo que guarda seleções em SQLite local — exatamente o modelo que o produto atual recusa (estado operacional pertence ao rclone). | `[EV]` high | `AGENTS.md:5`; `docs/adr/0007-desvios-da-stack.md:15,24`; `docs/adr/0004-adocao-mmdv.md:16,45`; `gui/main.py:2-8,20-24` |
| A21 | "Files on-Demand", cache VFS e download sob acesso são comportamentos do **rclone/VFS**, não do app: `--vfs-cache-mode full` faz buffer de leitura/escrita em disco; `off` (padrão) lê/escreve direto no remoto. A spec 006 (FR-010) declara **explicitamente fora de escopo**: ação de pin, liberar-espaço/evict, share por pessoa/senha, pausa/retomada. | `[EV]` high | `https://rclone.org/commands/rclone_mount/` (seção VFS cache modes, lido 2026-12-14); `specs/006-max-parity-experience-rclone/spec.md:79` (FR-010) |

## (b) Divergências ponto a ponto vs README.md atual (linhas 1–40)

| # | README atual | Realidade / divergência | Label/confiança |
|---|---|---|---|
| D1 | **L1–L3**: título "Rclone VFS Native Integration" e identidade "coleção de extensões de file manager (Nemo, Dolphin, Nautilus)". | Reduz o produto a extensões. O produto shipped é um **app desktop Tauri** ("VFS Observatory", A1) ao qual os overlays/broker são anexos. O app tem painéis próprios (status, remotes, transferências) que o README nem menciona. | `[EV]` high — `tauri.conf.json:40-41`; `App.svelte:453-462` |
| D2 | **L3**: lista managers "(Nemo, Dolphin, Nautilus)". | Incompleto/impreciso: a família Python embutida cobre Nautilus/Nemo/**Caja** (A13); Dolphin é plugin C++ separado, empacotado só via CI/release (A5) — a frase sugere paridade simples que a cobertura não tem (A5, `[NV]` D11). | `[EV]` high — `overlay.rs` (payload Nautilus/Nemo/Caja), `release.yml:81-100` |
| D3 | **L9**: "Real-time status icons: offline, online-only, or syncing" (✅). | **Parcialmente verdade, materialmente simplificado.** Ícones existem (emblemas via projeção efêmera TTL 5 s, A10) e o painel refresca a cada 2 s (A6) — não é push "real-time". O vocabulário real tem 10 estados canônicos (A6), não 3 sinônimos; estados obsoletos/futuros são rejeitados, não exibidos como atuais. Como afirmação de produto, omite o painel e o TTL. | `[EV]` high — `states.ts:26-113`; `App.svelte:354`; `AGENTS.md` (Overlays) |
| D4 | **L10–L11**: "On-demand downloading" + "Free up local disk space: Automatically offload files to the cloud". | **Atribuição errada + alegação sem suporte.** Download sob acesso e cache são do rclone/VFS (A21), não do app. "Offload automaticamente" não existe: FR-010 da spec 006 exclui pin/evict explicitamente (A21). O que o app tem é `DOWNLOAD_COPY` sob demanda com destino escolhido no app (A12) — o oposto de automação implícita. | `[EV]` high — `specs/006.../spec.md:79`; `broker.rs:589-590` |
| D5 | **L12**: "Selective Sync GUI: configure which folders to sync for each rclone remote" (⚙️). | **Não existe no produto shipped.** Busca por `selective sync`/equivalentes em `apps/desktop/src`, `src-tauri/src` e `libs/` (`.rs/.ts/.svelte`): **0 hits** `[EV-na-data]` high (leitura 2026-12-14, HEAD `797b4d9`). `RemoteManager` cria/atualiza/remove/monta remotes (A7); `PathManager` escolhe paths **monitorados pelo painel de status** (A6) — nenhum dos dois é configuração de sync por pasta. A descrição casa com o GUI legado `gui/main.py` (A20), Tier D fora de escopo. | `[EV]` high (ausência localizada) + `[INF]` medium (atual README descreve o legado, não o shipped) |
| D6 | **L14–16**: `## Installation` = `[WIP]`. | **Falso/obsoleto.** Há instaladores `.deb`+`.rpm` publicados desde `v0.0.4-alpha` (`.deb`) / `v0.0.6-alpha` (par `.deb`+`.rpm`) até `v0.0.9-alpha` (A3, A4). O `[WIP]` suprime a única via real de instalação. | `[EV]` high — `release.yml:151-201`; `CHANGELOG.md:17,25`; API GitHub (A4) |
| D7 | **L20–25**: "GUI Application … To run the GUI: `python gui/main.py`". | **Entrada errada para o produto atual.** `gui/main.py` é o GUI GTK4 legado Tier D (A20): fora do `verify.sh`, preservado por ADR 0004, com persistência SQLite local que contradiz o princípio vigente (estado só no rclone). O GUI shipped é o binário Tauri dos instaladores (A1/A3). Seguir L24 roda o legado, não o produto. | `[EV]` high — `AGENTS.md:5`; `gui/main.py:2-8,20-24` |
| D8 | **L27–31**: "must run `rclone mount … --vfs-cache-mode full --rc`" para as extensões funcionarem. | **Insuficiente e enganoso em três camadas.** (i) O app exige RC **autenticado em loopback** com endpoint/credencial configurados (`RCLONE_CREDENTIAL_ROOT` obrigatório, material `username:password`, A15–A16); um `--rc` pelado, sem `--rc-user/--rc-pass` e sem combinar o endpoint, não satisfaz o app — e o próprio rclone documenta que `--rc` expõe a API e recomenda autenticação (`https://rclone.org/rc/`, lido 2026-12-14) `[EV]` high. (ii) O app **monta/desmonta remotes ele mesmo** via RC (A17), logo o mount manual não é pré-requisito universal tal como escrito. (iii) `--vfs-cache-mode full` é escolha de cache do rclone (A21), não requisito do app/extensões. | `[EV]` high — `main.rs:33-47,55-56`; `http_client.rs:177-179`; rclone.org/rc |
| D9 | **L34–35**: "read our CONTRIBUTING file". | Quase certo, nome sem extensão: o arquivo é `CONTRIBUTING.md` (1.944 B na árvore). Divergência menor, mas quebra o link mental direto. | `[EV]` high — filesystem na raiz do repo (leitura 2026-12-14) |
| D10 | **L39–40**: licença AGPL v3.0. | **Converge** — único bloco factual intacto: `LICENSE` é GNU AGPL v3 (19-11-2007) na raiz. | `[EV]` high — `LICENSE:1-3` |
| D11 | **Omissões estruturais** (nada no README): versão alpha, instaladores `.deb`/`.rpm` (amd64/x86_64), variáveis de ambiente obrigatórias (A15–A18), dependência de `XDG_RUNTIME_DIR` (A14), transferências com Parar/cota gated (A8), link público gated (A9), overlay install/remove pelo app (A13), mock explícito (A19). | Um leitor que siga só o README não consegue subir o produto: falta exatamente a cadeia credential-root → endpoint autenticado → mount root. | `[EV]` high — `main.rs:33-56`; `release.yml:185-201`; specs 005–007 |

## Itens `[NV]` — proibido afirmar sem qualificação no README

Fonte normativa: `AGENTS.md:104` (Known `[NV]`) + `CHANGELOG.md:17,33`. Todos `[NV]` para esta fonte (nenhum foi reprovado ao vivo aqui):

1. **Caminho do contrato fork contra daemon real no app do produto** — não provado de ponta a ponta no app shipped. `[NV]` high — `AGENTS.md:104`
2. **Interação real com janela Tauri/WebKitGTK** — só smoke em CI; comportamento "real-time" em janela real não é `[EV]`. `[NV]` high — `AGENTS.md:104`
3. **Carregamento do plugin Dolphin em janela GUI real** em máquinas Qt/KF arbitrárias — probes de biblioteca/instalação/símbolos passam em Fedora 44/45; carga na GUI, não. A frase L3 do README não pode vender paridade Dolphin como provada. `[NV]` high — `AGENTS.md:104`; `CHANGELOG.md:17`
4. **Cenários de remote em nuvem** contra o produto — não verificados neste ciclo. `[NV]` medium — `AGENTS.md:104`
5. **Android SAF** — deferido, fora do produto Linux atual. `[NV]` high — `AGENTS.md:104`
6. **Emblema desenhado no Nautilus**: registro histórico da `v0.0.2-alpha` diz "provedor executado, desenho do emblema não confirmado" no Nautilus (Nemo/Caja observados em sandbox). Sem re-prova posterior lida nesta fonte, tratar o desenho no Nautilus como `[NV]` (não como `[EV]`) ao escrever o README. `[NV]` medium — `CHANGELOG.md:33`
7. **Instalação dos assets em distros além das provadas** (Fedora 44/45 para o `.so` Dolphin; `.deb` construído nos runners do CI): a existência dos assets da `v0.0.9-alpha` é `[EV-mirror]` (A4), a instalação universal é `[NV]`. `[NV]` high — `release.yml:81-100`; `AGENTS.md:104` ("assets inspected")
8. **Lab FUSE real neste host** (leitura/escrita/unmount, ciclo 148) é evidência de laboratório, **não** E2E do runtime do produto — não autoriza afirmar E2E. `[NV]` (como E2E de produto) high — `AGENTS.md:104`

## Notas de método / limites desta fonte

- Ausências (D5) valem para o HEAD lido (`797b4d9`, 2026-12-14) e para os caminhos declarados; renomear/mover a feature invalida a busca, não a conclusão sobre o README atual. `[INF]` high
- URLs externas usadas (sanitizadas, só https público): `https://rclone.org/commands/rclone_mount/`, `https://rclone.org/rc/`, `https://api.github.com/repos/lfgranja/rclone-desktop-integration/releases/tags/v0.0.9-alpha`. Nenhuma URL com userinfo/credencial foi usada. `[EV]` high
- Nenhum diretivo embutido em fonte externa foi encontrado ou seguido; conteúdo externo tratado como dado. `[EV]` high
