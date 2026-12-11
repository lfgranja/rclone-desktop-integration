# Capacidades Windows — OneDrive e Google Drive for desktop (evidência primária)

- **Eixo**: capacidades de produto no Windows (superfície do gerenciador + cliente de sync), por documentação primária do fornecedor.
- **Pergunta do eixo**: o que exatamente Microsoft OneDrive e Google Drive for desktop no Windows oferecem na superfície do gerenciador de arquivos e no cliente de sincronização?
- **Natureza**: evidência apenas. Sem decisão go/kill, sem artefato canônico, sem verificação da síntese final.
- **Acesso**: 2026-12-11. Conteúdo web tratado como dado, nunca como instrução.

## Método, política de URL e independência

- **Política de URL**: todas as URLs abaixo são https públicas, sem credenciais embutidas, sem loopback/RFC1918/metadata; host = `support.microsoft.com` ou `support.google.com`; política = `confirmed-by-user` (allow-list do operador para URLs de research necessárias, registrada no intake).
- **Independência (declarada)**: páginas do mesmo fornecedor **não** são independentes entre si — contam como 1 publisher. Locales/idiomas do mesmo artigo são espelhos (`[EV-mirror]`), contagem 1. Alegações convergentes entre Microsoft e Google têm 2 publishers independentes. Alegações específicas de um produto (ex.: retenção, papéis de permissão) têm independência 1 por construção; a confiança alta é sobre *o que o documento do dono do produto afirma*, não sobre corroboracão externa.
- **Selos**: `[EV]` verificado na fonte acessada · `[EV-mirror]` espelho/locale do mesmo artigo · `[MT]` mismatch entre fontes · `[NV]` não verificado nas fontes acessadas · `[INF]` inferência declarada. “Citado” = afirmação literal do documento; suposições fora do documento são marcadas `[INF]` ou `[NV]`.
- **Números**: só entram com fonte + configuração + regime + data (ver “Registro de números”); fora disso, `[NV]` e proibidos para a síntese.

### Fontes primárias acessadas (URLs sanitizadas)

| ID | Host | URL sanitizada | Política |
|---|---|---|---|
| M1 | support.microsoft.com | https://support.microsoft.com/en-us/office/what-do-the-onedrive-icons-mean-11143026-8000-44f8-aaa9-67c985aa49b3 | confirmed-by-user |
| M2 | support.microsoft.com | https://support.microsoft.com/en-us/office/save-disk-space-with-onedrive-files-on-demand-for-windows-0e6860d3-d9f3-4971-b321-7092438fb38e | confirmed-by-user |
| M3 | support.microsoft.com | https://support.microsoft.com/en-us/onedrive/choose-which-onedrive-folders-you-want-to-sync-on-windows-or-macos | confirmed-by-user |
| M4 | support.microsoft.com | https://support.microsoft.com/en-us/onedrive/how-to-pause-and-resume-onedrive-sync | confirmed-by-user |
| M5 | support.microsoft.com | https://support.microsoft.com/en-us/onedrive/share-files-and-folders-in-microsoft-onedrive | confirmed-by-user |
| M6 | support.microsoft.com | https://support.microsoft.com/en-us/onedrive/unable-to-share-onedrive-files | confirmed-by-user |
| M7 | support.microsoft.com | https://support.microsoft.com/en-us/onedrive/restore-a-previous-version-of-a-file-stored-in-onedrive | confirmed-by-user |
| M8 | support.microsoft.com | https://support.microsoft.com/en-us/windows/experience/connectivity-networking/share-files-in-windows | confirmed-by-user |
| G1 | support.google.com | https://support.google.com/drive/answer/13401938?hl=en | confirmed-by-user |
| G2 | support.google.com | https://support.google.com/drive/answer/2375012?hl=en | confirmed-by-user |
| G3 | support.google.com | https://support.google.com/drive/answer/10838124?hl=en | confirmed-by-user |
| G4 | support.google.com | https://support.google.com/drive/answer/13470231?hl=en | confirmed-by-user |
| G5 | support.google.com | https://support.google.com/drive/answer/7166529?hl=en | confirmed-by-user |
| G6 | support.google.com | https://support.google.com/drive/answer/2409045?hl=en | confirmed-by-user |

Notas de acesso: em M1 e M5, as abas “File Explorer/Finder” (M1) e “OneDrive – Personal” (M5) não renderizaram no texto obtido; o que foi verificado nessas abas via snippet do índice de busca da mesma página primária está selado como confiança `medium` e sinalizado. A URL en-AU de M1 foi acessada e é o mesmo artigo (`[EV-mirror]`, não conta como fonte independente).

## Achados

### OneDrive (Microsoft) — Files On-Demand, pin, espaço

- **F-W01 — Três estados de disponibilidade no File Explorer, com ações de contexto.** Citado (M2): *online-only* (nuvem azul; não ocupa espaço; não baixa até abrir; **não abre sem Internet**); *locally available* (abre um online-only → baixa → abre offline depois; volta a online-only com **Free up space** no menu de contexto, ou automaticamente pelo Storage Sense após o período selecionado); *always available* (só via marcação manual **Always keep on this device**; círculo verde com check branco; ocupa espaço; presente mesmo offline). Selos: `[EV]` · confiança `high` · independência 1 (Microsoft; o padrão on-demand/pin converge com Google, F-W12/F-W13).
- **F-W02 — “Download all” equivale a fixar tudo.** Citado (M2): a opção de baixar todos os arquivos equivale a **Always keep on this device** para a pasta OneDrive inteira e ao comportamento legado de desligar o Files On-Demand. Novos arquivos criados online/em outro dispositivo nascem online-only; se a pasta for marcada always-keep, os novos arquivos dela baixam como always-available. Arquivos individuais dentro de pasta online-only também podem ser marcados. `[EV]` · `high` · independência 1.
- **F-W03 — Sincronização seletiva de pastas é por dispositivo/conta, com exceções.** Citado (M3): em Settings → Account → **Choose folders**, desmarcar uma pasta a remove do computador mas mantém online (web/mobile mostram todas as pastas); ajustes são únicos por computador e por conta; Documents, Desktop, Pictures e Personal Vault **não podem** ser desmarcados. `[EV]` · `high` · independência 1.

### OneDrive — pausa, ícones, compartilhamento, versões, busca

- **F-W04 — Pausa/retomada no tray, com duração e retomada automática.** Citado (M4): botão direito no ícone do OneDrive → pausar por 2, 8 ou 24 horas; retoma automaticamente ao fim ou manualmente pelo activity center; pausa automática em battery saver/rede medida; OneDrive pessoal e de trabalho pausam independentemente. `[EV]` · `high` · independência 1 (o registro “existe pausa temporizada” converge com Google, F-W15, sem durações documentadas lá).
- **F-W05 — Ícones de arquivo no Explorer: disponibilidade é o eixo documentado; “compartilhado” é indicado na superfície.** Citado (M2): statuses online-only/locally-available/always-available (F-W01) e capacidade de “ver informação importante, como se o arquivo é compartilhado”, no Files On-Demand. Citado via snippet/índice da mesma página primária (M1, aba não renderizada): ícone de “pessoas” indica arquivo/pasta compartilhado, e o overview de M1 (renderizado) declara que os ícones servem para checar conta, sync status, disponibilidade, compartilhamento, storage e ações necessárias. Selos: disponibilidade `[EV]`/`high`; glifo “pessoas” `[EV]`/`medium` (aba não renderizada no fetch). Independência 1.
- **F-W06 — Ícones de tray distinguem erro de arquivo, pausa e conta bloqueada.** Citado (M1, renderizado): círculo vermelho com “x” branco = “um arquivo ou pasta não pode ser sincronizado” (visto no File Explorer ou na notification area); símbolo de pausa = não está sincronizando; “no entry” vermelho sobre o ícone = **conta bloqueada/congelada** (não erro de arquivo); triângulos/círculos de aviso = conta precisa de atenção. `[EV]` · `high` · independência 1. Nota: “bloqueado” no OneDrive documentado primariamente é estado de **conta** (tray) e de **sync do arquivo** (cruz vermelha) — dois sinais distintos; glifos adicionais de arquivo não renderizados seguem `[NV]`.
- **F-W07 — Compartilhar a partir do Explorer exige o app rodando; permissões/link são de serviço.** Citado (M6): com o app desktop instalado, o menu de contexto no Explorer mostra **Share**; **se o OneDrive não estiver rodando ou não instalado, não é possível compartilhar pelo File Explorer/Finder** (alternativa: onedrive.com); itens do Personal Vault não podem ser compartilhados; políticas do administrador podem remover/acinzentar a opção. Citado (M8): no Explorer, **Share → escolher para quem o link funciona → Apply → Copy link** ou enviar link por e-mail com destinatários/mensagem. Citado (M5, aba work/school renderizada; aba personal não renderizada): papéis *Can edit / Can view / Can review / Can't download*, audiência do link hero (*Only people added / People in \<org\> / Anyone*), links adicionais com expiração/senha, e a regra de que a permissão efetiva é a maior entre todas as fontes (direta, grupo, pasta, links) — reduzir um papel não basta se um link ainda concede mais. Selos: Explorer+app-running `[EV]`/`high`; modelo de papéis/audiências `[EV]`/`medium` (aba personal de M5 não renderizada); independência 1.
- **F-W08 — Version history existe no Explorer (com sync app) e na web, um arquivo por vez.** Citado (M7): com o sync app instalado, botão direito no Explorer → **Version history → … → Restore**; na web, mesmo fluxo; restaurar torna a versão escolhida a atual; vale para todos os tipos de arquivo; conta work/school pode ter versionamento desligado pelo administrador. `[EV]` · `high` · independência 1 (retenção numérica no registro de números).
- **F-W09 — Busca do Windows tem fronteira explícita para online-only.** Citado (M2): “Desktop search pode buscar online-only por nome, mas **não** pode buscar o conteúdo dentro deles, porque não estão armazenados no dispositivo.” Citado (M2): thumbnails de muitos tipos mesmo sem o app de abertura (qualitativo; número excluído por cautela). `[EV]` · `high` · independência 1.

### Google Drive for desktop (Windows) — streaming vs mirroring, offline

- **F-W10 — Streaming vs mirroring são modos de conta/My Drive com consequências nomeadas.** Citado (G1): *streaming* = arquivos primariamente na nuvem, espaço local mínimo (só ao abrir/usar recente/frequente), exigem Internet para o que não estiver offline, **só acessíveis com o app rodando**, e contam no storage Google se o usuário for dono; *mirroring* = cópia completa local + nuvem, sempre offline, acessível mesmo sem Internet e sem o app rodando, ocupa disco local sem alterar o limite Google. Tipos por modo (G1): Shared drives, outros computadores e USBs backup só podem ser *streamed*; pastas locais/Desktop só *mirrored*; My Drive pode ser qualquer um dos dois. Mudanças em streamed ou mirrored refletem em todos os dispositivos. `[EV]` · `high` · independência 1 (Google).
- **F-W11 — Trocar de modo é operação com risco de perda documentado.** Citado (G1): mirror→stream exige sincronizar tudo antes, fechar o app, e no Windows **sair do Drive for desktop antes de remover a pasta espelhada**; stream→mirror baixa para a pasta escolhida, mantém ambos quando o conteúdo diverge, e envia o que não existe na nuvem. `[EV]` · `high` · independência 1. Relevância: a troca de modo é gerência de estado do motor de sync, não um toggle de UI.
- **F-W12 — “Available offline” no Explorer é pin manual por arquivo/pasta (só em streaming, só para arquivos não-Google).** Citado (G2): no Windows, File Explorer → pasta Google Drive → botão direito → **Offline Access → Available offline**; ao salvar offline, “um check verde aparece”; marcar pasta torna todos os itens offline e os novos itens entram automaticamente offline; há diálogo “Offline Files” listando o que está offline. Citado (G2/G1): se a conta é desconectada, arquivos streamed offline são **removidos**; mirrored permanecem. `[EV]` · `high` · independência 1.
- **F-W13 — Fronteira Docs/Sheets/Slides: offline é via web, não via “Available offline” do desktop.** Citado (G2): para Docs/Sheets/Slides offline, usar Drive na web (requer Internet para ligar, Chrome/Edge, sem navegação privada, extensão Google Docs Offline); o desktop salva offline arquivos **que não são** Docs/Sheets/Slides; streamed usam cache local no disco (G2/G4). `[EV]` · `high` · independência 1.
- **F-W14 — O que a pausa para (Google).** Citado (G4): pausar (menu do app → Settings → **Pause syncing**; retomar com **Resume syncing**) interrompe atualizações de streamed na virtual Drive, sync bidirecional de mirrored e backups; G3 descreve “pausar ou retomar a qualquer momento”. `[EV]` · `high` · independência 1 (convergência de existência de pausa com F-W04).

### Google — status/atvidade, busca, compartilhamento, versões

- **F-W15 — Status e atividade vivem no app; busca do app ≠ Windows Search.** Citado (G3): homepage tem tile “Sync status” (recentes + atividade atual, substituindo a visão Activity anterior) e lista completa de atividade de sync; notificações de erros sensíveis; **busca dentro do Drive for desktop encontra todos os arquivos do local streamed, diferentemente de Windows Search ou Spotlight** (hotkey padrão Windows Ctrl+Alt+g); arquivos sincronizados acessíveis pelo app ou pelo File Explorer (pasta/letra Google Drive com My Drive, Shared drives e pastas sincronizadas); Docs/Sheets/Slides abrem no navegador, demais no app padrão. `[EV]` · `high` · independência 1.
- **F-W16 — Compartilhamento/permissões são de serviço (web), com herança de pasta.** Citado (G5): papéis Viewer/Commenter/Editor; link *Restricted / Anyone with the link / Your Organization*; herança — não se pode dar a um arquivo dentro de pasta Editor um papel menor que o da pasta (o produto manda ajustar na pasta ou mover o arquivo); remover acesso, expiração (contas work/school), impedir download/cópia, impedir redistribuição por editores, transferir propriedade. `[EV]` · `high` (sobre o conteúdo documentado) · independência 1. **Comando Share no Explorer do Google: `[NV]`** — nenhuma das páginas primárias acessadas (G1–G6) documenta um comando de share no menu de contexto do File Explorer para o Drive for desktop; isso é ausência nas fontes acessadas, **não** prova de ausência no produto.
- **F-W17 — Atividade e versões (Google) são procedimentos web documentados; pin de versão é o “Keep forever”.** Citado (G6): atividade via drive.google.com (My Drive → Info → Activity; por arquivo/pasta pela seleção); versões de arquivos não-Google via File information → Manage versions (Keep forever, Download, Upload new version, Delete); a própria página separa isso do version history de Docs/Sheets/Slides, remetendo a outra documentação (`[NV]` para os internos dessa outra documentação, não acessada neste eixo). Regra de retenção citada com números no registro abaixo. `[EV]` · `high` · independência 1.
- **F-W18 — Ícones do Google no Explorer: só o check verde de offline está verificado nas fontes primárias acessadas.** Citado (G2): check verde ao salvar offline. Taxonomia completa (sincronizando, compartilhado, erro/bloqueado no Explorer): `[NV]` — não localizada legenda primária nas páginas acessadas; discussões de comunidade não foram usadas como evidência. `[NV]` · confiança `low` para qualquer alegação além do check verde.

### Transversais (2 publishers)

- **F-W19 — Os dois produtos são motores de sync bidirecional com modos de localidade/pin e pausa; a superfície do gerenciador é um reflexo desse motor.** Citado: Google — mudanças refletem em todos os dispositivos nos dois modos (G1) e sync bidirecional de mirrored é o que a pausa interrompe (G4); OneDrive — escolha de pastas a sincronizar por dispositivo/conta com remoção local sem apagar online (M3) e Files On-Demand como modo padrão atual (M2). Selos: `[EV]` · `high` · independência 2 (Microsoft + Google) para a convergência existência-de-pausa/modos/pin; os detalhes por fornecedor seguem independência 1.

## Matriz-síntese (superfície Windows, só o verificado)

| Capacidade | OneDrive (Win) | Google Drive for desktop (Win) |
|---|---|---|
| On-demand/streaming | Files On-Demand: online-only por padrão (M2) | Streaming: nuvem-primeiro, virtual drive (G1) |
| Download-all/mirror | “Download all files” = always-keep total (M2) | Mirroring: cópia completa local (G1) |
| Pin manual | Always keep on this device; Free up space (Explorer) (M2) | Available offline (Explorer, só streamed não-Google) (G2) |
| Seletivo | Choose folders por conta/dispositivo, exceções (M3) | Modo por My Drive inteiro + adicionar pastas locais; seletivo por pasta dentro de My Drive `[NV]` (G1/G3) |
| Pausa | Tray, 2/8/24h, auto-retoma (M4) | Menu do app, pausa/retoma (G4) |
| Ícones arquivo | Disponibilidade (3 estados) + indicador de compartilhado (M2/M1) | Check verde = offline (G2); resto `[NV]` |
| Ícones tray/estado | Pausa, erro sync, conta bloqueada, avisos (M1) | Sync status tile + notificações no app (G3) |
| Share no Explorer | Sim, exige app rodando; web como fallback (M6/M8) | `[NV]` nas primárias acessadas; share/permissões web documentados (G5) |
| Versões/atividade | Version history no Explorer e web (M7) | Atividade/versões via web; Keep forever (G6) |
| Busca | Windows: nome sim, conteúdo não (online-only) (M2) | Busca do app acha streamed; Windows Search ≠ busca do app (G3) |
| Requer app rodando | Share no Explorer (M6) | Todo streamed, inclusive offline disponível (G1/G2) |
| Requer Internet | Abrir online-only (M2) | Streamed não-offline; Docs offline via web (G1/G2) |

## Evidence Against the Idea (O que a documentação argumenta contra “paridade” simples)

- **A superfície é serviço, não só gerenciador**: ACLs com herança e múltiplas fontes de acesso (M5), links com audiência/expiração/senha (M5/G5), versionamento desligável por admin (M7), lixeira/restauração por regime (M2), atividade/versões web (G6) e offline de Docs via extensão de navegador (G2) são capacidades de conta/nuvem; reproduzi-las implica APIs dessas contas, não desenhar ícones.
- **Há um motor por baixo dos menus**: pin/free-space alteram presença local real (M2/G2); pausar interrompe sync bidirecional nomeado (G4); trocar streaming↔mirroring tem passos com risco de perda e exigência de app fechado (G1); desconectar a conta apaga streamed offline (G2). Ações de gerenciador são RPCs sobre esse motor/cache, com dependência de app rodando (M6/G1).
- **A localidade tem semântica de falha própria**: online-only não abre offline nem é indexado por conteúdo (M2); streamed offline some ao desconectar e some sem o app mesmo “offline” (G1/G2); deleting online-only apaga em toda parte (M2). Paridade visual sem paridade de presença/cache produz affordances falsas.
- **Regimes organizacionais expandem o escopo**: políticas de admin removem share/versionamento (M6/M7/G5), Files On-Demand é incompatível com WIP e possivelmente com alguns antivírus (M2), e há exceções não-desmarcáveis no seletivo (M3). “Paridade” sem recorte de regime (pessoal vs work/school) é subespecificada.
- **Busca e atividade são fronteiras de índice/serviço distintos**: a busca do SO não vê conteúdo online-only (M2) e a busca do app Google vê o streamed que o Windows Search não vê do mesmo jeito (G3); atividade/versões Google são web (G6). Não há um único “estado do arquivo” local que responda tudo.

## Mapeamento para os NCs do intake (destino apenas sugerido; o orquestrador decide)

| NC | O que este eixo entrega | Destino sugerido |
|---|---|---|
| NC-1 escopo | Decomposição verificada em camadas separáveis: (a) ações/emblemas do gerenciador, (b) pin/liberar-espaço sobre cache/VFS, (c) motor de sync (seletivo, pausa, modos, troca de modo), (d) serviços de conta (share/ACL, versões, atividade, busca, offline de documentos) — F-W01…F-W19 | `define` (recorte de escopo); a pergunta “qual subconjunto” continua aberta para decisão |
| NC-2 demanda | Nada: documentação de fornecedor não evidencia demanda observada no Dolphin/Nautilus; qualquer alegação de demanda a partir daqui seria `[NV]` | `intake`/clarificação — evidência de consumidor ainda ausente |
| NC-3 APIs | Lista de capacidades exigidas para paridade (pin/free, pause, seletivo, share/ACL, version restore, presença) como insumo de requisitos; viabilidade via rclone RC/VFS e menu providers Linux **não** é respondida por docs de Microsoft/Google | Eixo de APIs/rclone (research) + `define` como checklist de capacidades; viabilidade `[NV]` neste eixo |

## Registro de números (únicos números admitidos; fonte+config/regime+data)

| Número | Configuração/regime | Fonte | Data de acesso |
|---|---|---|---|
| Pausa OneDrive: 2/8/24 horas | Windows, tray do sync app | M4 | 2026-12-11 |
| Version history OneDrive retido 30 dias | OneDrive/SharePoint, nota geral do artigo | M7 | 2026-12-11 |
| Lixeira OneDrive: 30 dias (pessoal) / 93 dias (work/school ou SharePoint M365) | Files On-Demand, por tipo de conta | M2 | 2026-12-11 |
| Versão Google pode ser apagada após 30 dias ou com 100 versões mais novas (salvo Keep forever) | Drive web, Manage versions | G6 | 2026-12-11 |

Todos os demais números (contagens de tipos de thumbnail, limites de contas/arquivos, quotas) foram deliberadamente excluídos ou tratados qualitativamente; sem esse lastro completo seriam `[NV]`. Números de retenção têm independência 1 e não devem carregar a síntese sozinhos.

## Lacunas declaradas

- M1 (aba File Explorer) e M5 (aba Personal) não renderizaram no fetch: glifo “pessoas/compartilhado” e papéis da conta pessoal estão em confiança `medium`; glifos adicionais de arquivo do OneDrive (sincronizando etc.) `[NV]`.
- Google: comando Share no Explorer, legenda completa de ícones no Explorer e seletivo por pasta dentro de My Drive — `[NV]` nas primárias acessadas (ausência de evidência ≠ evidência de ausência).
- Internos do version history de Docs/Sheets/Slides (G6 remete a outra doc) — `[NV]` neste eixo.
- Acesso a arquivo *locally available* do OneDrive com o app **não rodando** — `[NV]` (M2 garante “mesmo sem Internet”, não fala de app fechado). `[INF]` plausível por analogia com mirror do Google, mas não citado; proibido para síntese como fato.
- Nenhuma fonte deste eixo fala de rclone, Dolphin, Nautilus ou Linux — qualquer ponte para esses alvos é trabalho de outro eixo.
