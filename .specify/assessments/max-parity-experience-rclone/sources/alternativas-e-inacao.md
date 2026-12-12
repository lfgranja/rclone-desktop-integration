# Evidência — alternativas e custo de inação

- **Slug**: `max-parity-experience-rclone` · **Eixo**: `alternativas-e-inacao`
- **Papel**: coletor de evidência; sem veredito, sem recomendação de adoção/expansão.
- **Pergunta**: custo nomeado de não expandir vs. adotar solução existente (cliente/GUI pronta) vs. construir a expansão máxima sobre o rclone.
- **Captura**: 2026-12-12 (fuso da sessão). `intake.md` desta slug lido como dado; constituição em `.specify/memory/constitution.md` (v1.3.0, princípios I, VI, VII) lida na íntegra.
- **Selos**: `[EV]` lido na primária · `[EV-mirror]` retorno de busca/síntese do mesmo repo datada · `[INF]` inferência declarada · `[NV]` não verificado/não medido. Confiança: alta, média ou baixa, por achado.
- **URLs**: sanitizadas (sem query string, token, e-mail ou parâmetro de campanha).

## Achados

### A-01 — Inação fora da GUI: sem primitiva de evict/pin, o workaround observado é apagar cache na mão e reiniciar `[EV, alta]`

- Usuário com mount rclone relata que, ao encher o cache a 100%, reorganiza os arquivos e precisa “wipe it from cache” apagando arquivos das pastas `vfs/`/`vfsMeta/` fora do rclone; pergunta se pode fazer isso com o rclone rodando. Outro usuário no mesmo thread: “manually wipe the VFS folders and restart rclone”, chamando isso de workaround “clunky”; propõe comando RC dedicado para evict sem apagar da nuvem. Terceiro: apagar manualmente das pastas `vfs/` e `vfsMeta/` “when running mount”. Um quarto alerta que deletar atrás do processo deixa a visão em memória do rclone imprecisa e sugere usar limites embutidos (`--vfs-cache-max-size`/`--vfs-cache-max-age`) ou limpar só com o mount parado.
- Fonte: “Is it bad to delete files from vfs cache manually without restarting rclone?” — rclone forum, criado 2025-12-20, posts até 2026-07-21 — https://forum.rclone.org/t/is-it-bad-to-delete-files-from-vfs-cache-manually-without-restarting-rclone/53174 — capturado em 2026-12-12.

### A-02 — `vfs/forget` não apaga conteúdo; deletar cache com mount rodando tem risco nomeado `[EV, alta]`

- O autor do thread de 2023 testou três workarounds para expurgar conteúdo do cache VFS: desligar o cache, renomear o arquivo no remoto + `vfs/forget` + refresh (descrito como tedioso), e apagar manualmente do diretório de cache usando ainda `vmtouch -e` para purgar o cache em memória do SO; declara ficar nervoso ao fazer isso com o rclone rodando. Resposta de mantenedor no thread: “There isn't any way through API to do that” (um moderador) e, do mantenedor, que a operação seria “a nice addition”, com o aviso de que deletar pode ao menos causar erros de I/O em corner cases.
- Fonte: “Is it impossible to manually force a file, and its contents, to be erased from the vfs file cache?” — rclone forum, 2023-04-02/03 — https://forum.rclone.org/t/is-it-impossible-to-manually-force-a-file-and-its-contents-to-be-erased-from-the-vfs-file-cache/37319 — capturado em 2026-12-12.
- Corroboração `[EV-mirror, média]` (busca, 2026-12-12): a página de RC define `vfs/forget` como esquecer paths no cache de diretório (metadados), sem apagar conteúdo — https://rclone.org/rc/ .

### A-03 — “Sempre local” sem pin: flags extremas e montagens emendadas `[EV, alta]`

- Pergunta “manter alguns arquivos no disco local com o mount montado” recebe: “Always not really” (sempre não dá), com workaround de `--vfs-cache-mode full` + `--vfs-cache-max-age` em ~9999h e, alternativamente, duas montagens + `union`/`combine` para separar o que deve ficar sempre em cache; outro respondente sugere `union` com remote `:writeback`, avisando que provavelmente exigirá manejo manual.
- Fonte: “Always keep some files local when mounted” — rclone forum, 2024-02-03 — https://forum.rclone.org/t/always-keep-some-files-local-when-mounted/44420 — capturado em 2026-12-12.
- Leitura `[INF, média]`: o custo de inação aqui não é uma API ausente numa GUI, e sim configuração artesanal de mount (flags de horas extremas, remotes compostos) mantida pelo usuário fora de qualquer gerenciador.

### A-04 — Custo de inação no gerenciador: troca de contexto, sem medição de tempo/dinheiro `[EV-mirror, média]`

- O problema registrado no assess anterior: quem usa mount no Dolphin/Nautilus enxerga emblemas, mas para agir (atualizar listagem, obter link, baixar cópia) precisa sair para painel, CLI ou GUI web do rclone; a seção “Cost of Inaction” desse assess nomeia o custo como **baixo e conhecido**: conveniência de troca de contexto, não perda de dados nem bloqueio, com a ressalva de que a demanda externa provada era por status (já atendida por emblemas) e que ação explícita em Dolphin/Nautilus era **0** nos retornos inspecionados em 2026-12-11 (escopo de varredura declarado, não ausência universal).
- Fontes: `.specify/assessments/drive-parity-rclone/problem.md` (seções Problem Statement e Cost of Inaction, 2026-12-11) e `.specify/assessments/drive-parity-rclone/sources/demanda-forum.md` (varredura fórum/GitHub, 2026-12-11) — arquivos locais do repo, capturados em 2026-12-12.
- `[NV]`: nenhuma fonte lida mede esse custo em minutos, cliques ou R$; “0 pedidos explícitos de menu Linux” vale só para os retornos inspecionados daquela varredura.

### A-05 — Recorte Linux já entregue: emblemas + broker lite, com fronteiras explícitas `[EV, alta]`

- O entregue, por documento de produto do repo: overlays/emblemas de status por arquivo em Nautilus, Nemo, Caja e Dolphin; ações no menu do gerenciador limitadas a **atualizar listagem** e **copiar link público gated**, sem promessa de expiração; broker Unix no app, que vive com o app (app fechado ⇒ sem menu), sem credencial no plugin.
- Fontes: `OBJETIVO.md` §9–§10 (atualizado 2026-12-12) e `specs/005-drive-parity-rclone/spec.md` (FR-001 a FR-011: socket em `$XDG_RUNTIME_DIR`, verbos fixos `MENU_ITEMS`/`REFRESH`/`PUBLICLINK`, sem daemon novo, sem expiração rotulada, Dolphin via plugin de ações e Nautilus via `MenuProvider`, Nemo/Caja sem menu) — arquivos locais, lidos em 2026-12-12.
- Consequência nomeada para a inação **dentro** desse recorte: fora das duas ações lite, o usuário volta aos caminhos de A-01 a A-04 (painel/CLI/GUI web, flags de mount, wipe manual de cache).

### A-06 — Cliente oficial do fornecedor no Linux: inexistente nas páginas primárias `[EV, alta]`

- Google: a página de requisitos lista Drive for desktop para Windows 10+/Server 2016+, ARM64 Windows 11+ e macOS Ventura 13+; para Linux: “The desktop version isn't available. Instead, you can use Google Drive on the web”.
- Fonte: “Learn about system requirements & browsers” — Google Support (Drive Help) — https://support.google.com/drive/answer/2375082 — capturado em 2026-12-12.
- Microsoft: a tabela “Which OneDrive app?” lista plataformas Windows, Mac, Android, iPhone, Windows Phone, Xbox, HoloLens, Surface Hub, Windows 10 S e navegador web — sem Linux; a página de requisitos traz abas Windows/macOS/iOS/Android/navegadores.
- Fonte: “Which OneDrive app?” — Microsoft Support — https://support.microsoft.com/en-us/onedrive/which-onedrive-app — capturado em 2026-12-12.
- `[INF, alta]`: “adotar o cliente oficial” não é uma alternativa Linux nas primárias lidas; o que resta no Linux são clientes de terceiros ou mount via rclone.

### A-07 — Insync (pago, por conta): preço, não-transferibilidade e escopo de três nuvens `[EV, alta]`; preço em R$/impostos `[NV]`

- Página de preços capturada: plano desktop individual a US$ 49,99 por **cloud account** (oferta exibida US$ 39,99), pagamento único, máquinas ilimitadas, 1 ano de “Insync Care” incluso e renovação opcional de US$ 19,99/ano; licenças **não transferíveis** entre e-mails; a mesma conta-e-mail em Google Drive e OneDrive conta como **duas** cloud accounts. Plano Office/Server: US$ 159,99/ano por máquina. Trial desktop de 7 dias exibido na página.
- Fonte: “Free Trial and Pricing - Insync” — insynchq.com — https://www.insynchq.com/pricing — capturado em 2026-12-12.
- O menu da mesma página lista como nuvens cobertas apenas Google Drive, OneDrive e Dropbox, e Linux (Ubuntu/Mint/RedHat) entre os sistemas — escopo de contas nomeadas, não de remotes genéricos rclone `[EV, alta, mesma URL]`.
- `[NV, média]`: termos de redistribuição/embutimento do binário num produto próprio, e preço final em BRL com impostos, não foram lidos em primária neste eixo (EULA não capturada).

### A-08 — abraunegg/onedrive (GPL-3.0, só OneDrive): gratuito, sem Files On-Demand, GUI por projetos externos `[EV, alta]`

- O README se declara cliente OneDrive “free, open-source and actively maintained” para OneDrive Personal/Business, Microsoft 365 e SharePoint, sync bidirecional por padrão; na seção “What's missing”, lista explicitamente a ausência de suporte à funcionalidade “On-Demand” do Windows (arquivo só baixado ao acessar). As GUIs são “External Enhancements”: OneDriveGUI (Python), DriveDeck (Rust) e OneDrive Sync Station (Docker/web), além de integrações de tray de terceiros — ou seja, a camada visual é mantida por projetos separados do cliente.
- Fonte: “OneDrive Client for Linux” (readme.md) — GitHub, abraunegg/onedrive — https://github.com/abraunegg/onedrive/blob/master/readme.md — capturado em 2026-12-12.
- Licença: GPLv3; o próprio README registra que forks/derivações devem manter a mesma licença `[EV, alta, mesma fonte]`.
- Estado operacional próprio: o passo de troubleshooting nº 6 manda rodar `--resync`, que “delete its local state database and fully rebuild it” — há um banco de estado local do cliente, fora do rclone `[EV, alta, mesma fonte]`.
- `[NV, média]`: o ritmo de manutenção de cada GUI externa nomeada (OneDriveGUI/DriveDeck) não foi verificado neste eixo; nenhum dos três foi executado.

### A-09 — Mountain Duck (adjacente, pago por assento): sem Linux na página de compra `[EV, alta]`; preço `[NV]`

- A página de compra é intitulada “Buy Mountain Duck 5 for **Windows** and **Mac**” e declara licença por assento (“per-seat”), válida para uma versão major específica, com upgrades futuros pagos com desconto; uma licença serve a qualquer número de máquinas do mesmo usuário.
- Fonte: “Buy Mountain Duck 5 for Windows and Mac” — mountainduck.io — https://mountainduck.io/buy — capturado em 2026-12-12.
- `[NV]`: o valor aparece em calculadora dinâmica e não foi capturado em texto nesta leitura; referências secundárias de busca variam (não usadas como fato). Como evidência contra adoção para Linux neste recorte, pesa a ausência de Linux na primária de compra, não o preço.

### A-10 — GUIs rclone existentes: web oficial no navegador e app desktop de terceiros, nenhum menu de gerenciador provado `[EV, alta]` / `[EV-mirror, alta]`

- rclone oficial: `rclone gui` sobe a Web GUI embutida (refeita e embutida na v1.74) com Dashboard, Explorer (explorar/gerenciar remotos e discos locais, baixar, iniciar transferências), Remotes, Mounts, Serves e Settings (edita `rclone.conf`); exige terminal aberto enquanto roda e gera credenciais locais automaticamente. A página não afirma ação em menu de contexto de Dolphin/Nautilus (ausência de alegação, não prova de inexistência).
- Fonte: “GUI” — rclone.org — https://rclone.org/gui/ — capturado em 2026-12-12 (fonte da página com last updated 2026-09-21).
- rclone-ui de terceiros: repositório com licença Apache-2.0 etiquetada, ~839 commits exibidos e releases recentes; o site promete Commander lado a lado, copy/move/sync/bisync, mounts, schedules/watchers e tray em segundo plano, para macOS/Windows/Linux (deb/rpm/AppImage).
- Fontes: https://github.com/rclone/rclone-ui e https://rcloneui.com/ — capturados em 2026-12-12.
- `[EV-mirror, média]`: busca em 2026-12-12 retornou na página do rcloneui.com menção a licença opcional “starting at just $7” para destravar funcionalidades; o texto não apareceu na leitura integral capturada — tratado como `[NV]` de confiança baixa para fins de custo.
- Custo de adoção nomeado `[INF, média]`: adotar/forkar essa GUI importa a cadência de releases e o contrato de RC de um projeto separado (são 2 superfícies de GUI para manter sob o princípio I abaixo), sem entregar, por si, plugin de menu em Dolphin/Nautilus.

### A-11 — Base rclone: MIT e estado operacional no próprio rclone `[EV, alta]`

- A página de licença do rclone declara software livre sob MIT, com permissão de usar, copiar, modificar, fundir, publicar, distribuir, sublicenciar e/ou vender cópias, mantidos aviso de copyright e de licença.
- Fonte: “Licence” — rclone.org — https://rclone.org/licence/ — capturado em 2026-12-12 (fonte da página com last updated 2025-07-10).
- Esse é o substrato sobre o qual tanto o recorte entregue (A-05) quanto uma eventual expansão máxima precisariam viver, por desenho do repo (A-13).

### A-12 — Construir a expansão máxima sobre o rclone: matriz de custo local já precificada `[EV-mirror, alta]`

- O documento de produto registra o estado em 2026-12-12: perna Linux de overlays implementada e provada em CI; superfícies Windows (Explorer) e macOS (Finder Sync) em 0% por venue (host Linux), Android/SAF em 0% sem venue confirmada; compatibilidade do `.so` do Dolphin em máquinas Qt/KF variadas segue `[NV]`; mount FUSE real neste host segue `[NV]` por permissão. Os itens REJECT de paridade (pin sempre-neste-dispositivo, liberar espaço por arquivo, share por pessoa/expiração, motor de sync contínuo, serviços de conta) são listados como fronteira de produto, e os DEFER (baixar cópia com chooser; versões/atividade/lixeira) só reabrem com primitiva upstream ou spike próprio.
- Fonte: `OBJETIVO.md` §9–§10 (2026-12-12) — arquivo local, lido em 2026-12-12.
- `[INF, média]`: cada item novo de “paridade máxima” multiplica a matriz já cara — por gerenciador (Nautilus/Nemo/Caja/Dolphin) × distro/sessão × contrato fork/upstream — e herda os `[NV]` de venue acima; o gate pesado de CI nomeado no mesmo documento (crate Tauri, rcd real, smoke de janela, build Dolphin em container, instalação limpa, latência) roda antes do `verify.sh`, de modo que o custo marginal de superfície nova não é só código: é evidência nova por superfície.

### A-13 — Desalinhamento com a constituição (I, VI, VII) por alternativa `[EV, alta]` quanto ao texto; `[INF, média]` quanto à aplicação

Texto normativo lido em `.specify/memory/constitution.md` (v1.3.0):

- **I — Trabalho Determinístico Primeiro**: o que pode ser feito por script, template ou código é feito assim antes de escrita manual; revisão de LLM é advisory e nunca substitui gate determinístico.
- **VI — Acoplamento por Adaptador/Interface (MUST)**: o domínio não importa nem instancia rclone, RC, SO, persistência, auth, SDK ou provedor concreto; todo acoplamento externo passa por porta em `libs/domain/src/ports/` e adaptador em `libs/infra/`.
- **VII — Estado Operacional Pertence ao rclone (MUST)**: remotes, cache VFS, uploads e jobs ficam só na configuração e na API RC do rclone; `StateStore` persiste somente `Preference`/conexão (atômico, `0o600`); nenhum banco local/SQLite/Postgres/ORM/IdP neste cliente; nenhuma apresentação lê RC/config diretamente.

Aplicações nomeadas, sem veredito:

- **Insync / abraunegg como motor**: trocam o dono do estado operacional (conta/sync do fornecedor ou banco local do cliente, A-08) por config+RC do rclone — tensão direta com VII; e acoplam o produto a um provedor concreto de sync/conta — tensão com VI `[INF, alta]`.
- **GUI rclone de terceiros (web oficial ou rclone-ui)**: não criam estado operacional novo se consumirem o RC (alinhadas a VII no papel), mas introduzem uma segunda superfície de GUI fora dos gates/fixtures determinísticos do repo — tensão com I na medida em que comportamento decisivo passa a viver fora de `verify.sh` `[INF, média]`.
- **Expansão máxima própria sobre o rclone**: cabe em VI/VII apenas enquanto mediada por portas/adaptadores e sem duplicar estado (o desenho do broker lite de A-05 é o precedente); itens sem primitiva real (pin retido, evict por arquivo — A-01/A-02) só entrariam simulando semântica na apresentação, o que contraria a regra de nunca apresentar valor antigo/inventado como vigente que fundamenta VII `[INF, média]`. Essa leitura é inferência sobre o texto constitucional, não decisão deste eixo.

## Custo de inação (explícito)

Nomeado, sem quantificação monetária nas fontes `[NV]`:

1. **Trabalho manual com risco sobre o mount**: apagar `vfs/`/`vfsMeta/` na mão e reiniciar o rclone para liberar espaço (A-01); renomear arquivo remoto + `vfs/forget` + refresh; `vmtouch -e`; tudo com o processo observando o cache por outro caminho, com erros de I/O e visão em memória dessincronizada como riscos nomeados por participantes e mantenedor (A-01, A-02).
2. **Configuração artesanal permanente**: flags de cache em ~9999h, dois mounts + `union`/`combine`, `:writeback` — “manual management” declarado pelo próprio respondente (A-03). O custo persiste enquanto não houver primitiva; `[NV]` sequer os mantenedores a prometem em roadmap lido neste eixo.
3. **Troca de contexto no gerenciador**: fora das duas ações lite já entregues (A-05), agir exige painel, CLI ou GUI web (A-04); o assess anterior classifica a dor como conveniência, não bloqueio/perda de dados, e a demanda explícita Linux por menus de ação foi **0** nos retornos inspecionados de 2026-12-11 — ou seja, o custo de inação no recorte FM é real como fricção, mas **não demonstrado como demanda** nas fontes varridas `[EV-mirror, média]`.
4. **Offline frágil por desenho do workaround**: cache tratado como retenção “para sempre” via flags extremas continua sendo cache de performance (expira por idade/tamanho, arquivo aberto não evicta) — a equivalência com “always keep on this device” é `[INF, baixa]` nas fontes, não equivalência provada.

## Evidência contra cada alternativa

- **Não expandir (inação pura)**: mantém os custos 1–4 acima; depende de o usuário aceitar flags/scripts manuais como regime permanente de cache (A-01 a A-03).
- **Cliente oficial Microsoft/Google no Linux**: não existe nas primárias de fornecedor (A-06) — a alternativa “adotar o oficial” está vazia neste recorte.
- **Insync**: custo por conta de nuvem (a mesma pessoa em 2 nuvens paga 2), licença não transferível, renovação de suporte opcional paga, escopo restrito a 3 nuvens nomeadas — não cobre remote genérico rclone; EULA/redistribuição `[NV]` (A-07).
- **abraunegg/onedrive**: gratuito/GPL-3.0, mas só OneDrive/SharePoint, sem Files On-Demand, GUI mantida por projetos externos não verificados neste eixo, e estado local próprio (banco + `--resync`) fora do rclone (A-08).
- **Mountain Duck**: pagina de compra só Windows/Mac e licença por assento/versão major — sem Linux na primária (A-09).
- **GUIs rclone prontas (web oficial / rclone-ui)**: cobrem navegar/transferir/montar no navegador ou em app próprio, com terminal aberto (web) ou superfície separada (rclone-ui); nenhuma primária lida prova menu de contexto em Dolphin/Nautilus, e a menção de licença opcional do rclone-ui ficou `[NV]` baixa (A-10).
- **Construir a expansão máxima**: herda a matriz por gerenciador/distro/sessão e os `[NV]` de venue (Windows/macOS/Android, Qt/KF variado, FUSE real neste host) já registrados (A-12), e esbarra em primitivas ausentes (evict/pin — A-01 a A-03) que nenhuma GUI sobre o RC atual pode honrar sem simulação (A-13).

## Gaps

- Nenhuma fonte lida quantifica o custo de inação em tempo (minutos por wipe/restart) ou dinheiro; o “bounty US$150” de um usuário no thread 53174 é oferta individual, não medição.
- Preço do Insync em BRL/impostos, EULA e permissões de redistribuição/embutimento: `[NV]` (A-07). Preço do Mountain Duck: `[NV]`, calculadora dinâmica (A-09). Faixas de licença opcional do rclone-ui e quais features elas destravam: `[NV]` baixa (A-10).
- Manutenção atual das GUIs externas do abraunegg (OneDriveGUI, DriveDeck, Sync Station) e seu comportamento em Dolphin/Nautilus: `[NV]`, não executadas nem lidas em primária neste eixo (A-08).
- Roadmap upstream para evict por arquivo / pin no VFS: nenhum compromisso localizado nas primárias lidas — só pedidos de usuários e “nice addition” de mantenedor em 2023 (A-02); estado em 2026-12-12 além dos threads citados: `[NV]`.
- Demanda Linux por menus de ação além do escopo varrido em 2026-12-11 (entrevistas, Discord/Reddit, telemetria de uso real do produto): não varrida neste eixo — o “0” de A-04 é escopado, não universal.
- Comportamento das alternativas pagas (Insync/Mountain Duck) sobre uma conta já montada via rclone (coexistência de dois donos de estado no mesmo filesystem): `[NV]`, nenhuma primária lida testa essa sobreposição.
