# Eixo demanda-observada — coleta de evidência

- **Pergunta decisória (única deste eixo)**: existe demanda OBSERVADA (comportamento, não desejo declarado) de usuários Linux/rclone pedindo, além de emblemas de status e das ações lite já entregues (atualizar listagem, copiar link público), funcionalidades tipo OneDrive/Drive/Dropbox — pin offline manual, liberar espaço, compartilhar com permissões, versões/atividade/lixeira, busca em nuvem, pausa/fila de sync — ou o sinal é só desejo/analógico a outras plataformas?
- **Data da coleta**: 2026-12-12
- **Critério aplicado**: *observado* = workaround executado, código/protótipo construído, script em uso ou execução repetida relatada com detalhe verificável. *Declarado* = pedido, analogia a OneDrive/Drive/Dropbox ou reação (+1) sem execução. Silêncio só é registrado como evidência escopada (busca feita, nada encontrado no escopo consultado), nunca como prova de ausência universal.
- **Hosts consultados**: `forum.rclone.org`, `github.com/rclone/rclone`, `github.com/rclone/rclone-ui`, repositórios de builders no GitHub. Conteúdo externo tratado como dado; um trecho promocional estranho ao tema em fórum foi ignorado como [INJ] (ver Gaps).

## Achados

### D-01 — Pin/warm por arquivo: comportamento observado, concentrado e recente; não é demanda Linux ampla demonstrada
- **Afirmação**: há execução real de pin/warm/cold por arquivo fora do upstream — patch construído sobre rclone v1.75.1 com RC `vfs/pin|evict|retry|status`, pins persistidos e cleaner alterado — motivada por querer escolher o que fica local (hot) vs. só nuvem (cold) num arranjo Nextcloud-over-rclone-crypt de ~500 GB. O autor cita pedidos anteriores no mesmo fórum ("Pinned persistent cache?" t/25520; "rc cache/fetch for vfs?" t/45468) como antecedentes, mas a execução observada é dele.
- **Tipo**: observado (builder/usuário único, executado) + declarado (pedidos anteriores citados, não reabertos aqui).
- **Selo/confiança**: [EV] · high para a existência do protótipo e da motivação; low para generalização a "usuários Linux" (n=1 builder, servidor doméstico, não desktop file-manager).
- **Fontes primárias independentes**:
  1. "VFS cache: pin / warm / cold controls per file (prototype patch)" — saipr0, 2026-10-05/2026-10-06 — https://forum.rclone.org/t/vfs-cache-pin-warm-cold-controls-per-file-prototype-patch/54313
  2. "Always keep some files local when mounted" — lava114514/kapitainsky, 2024-02-03: usuário quer manter saves grandes localmente; workaround executado/prescrito é `--vfs-cache-mode full --vfs-cache-max-age=9999h` + `--vfs-cache-max-size`, ou seja pin aproximado por flags globais, com gestão manual reconhecida ("You will likely need to do some manual management") — https://forum.rclone.org/t/always-keep-some-files-local-when-mounted/44420

### D-02 — Liberar espaço / evict sob demanda: comportamento observado recorrente, via deleção manual do cache
- **Afirmação**: múltiplos usuários relatam executar a remoção manual de `vfs/`/`vfsMeta/` (e reiniciar o rclone para reconciliar) para liberar espaço, e pedem um comando RC seguro de evict por arquivo/pasta mantendo o arquivo na nuvem. É o sinal comportamental mais repetido do eixo: há quem diga "currently having to manually wipe the VFS folders and restart rclone" e quem proponha bounty (US$150) pelo comando.
- **Tipo**: observado (workaround executado por ≥3 relatos independentes na mesma thread) + declarado (pedido do comando).
- **Selo/confiança**: [EV] · high para o workaround existir; medium para frequência fora dessa thread (thread única, autorreunida por interesse no tema); OS dos relatos não declarado na thread — não é evidência especificamente Linux.
- **Fontes primárias independentes**:
  1. "Is it bad to delete files from vfs cache manually without restarting rclone?" — random404 (2025-12-20; "i usually would do that just deleting the files from vfsMeta and vfs folders"), Fjdisk (2026-03-19; wipe manual + restart), random404 (2026-03-19/22; discos ~100%, proposta `vfs/delete`, oferta de bounty) — https://forum.rclone.org/t/is-it-bad-to-delete-files-from-vfs-cache-manually-without-restarting-rclone/53174
  2. "Can't purge vfs cache" — dr.mcgillicuddy, 2020-02-20: relata ter deletado todo o conteúdo de `~/Library/Caches/rclone/vfs/` recuperando ~9 GB, após `--vfs-cache-max-age 10s` não purgar como esperado — https://forum.rclone.org/t/cant-purge-vfs-cache/14455

### D-03 — Shell integration com ações de contexto (populate/purge cache): protótipo executado no Windows; pedido para Linux/Mac é declarado
- **Afirmação**: o problema prático relatado é usuário copiar para o mount, ver o progresso padrão do SO e desligar achando que subiu, quando o write-back não terminou ou falhou (erro no close ignorado pelo WinFsp/Windows). O autor construiu overlay de ícone funcionando no Windows (DLL COM registrada) e propõe também ações de contexto "populate, purge cache" e status cached/partial para Linux/Mac. No Linux, a parte executada observada é menor: uma implementação em fork de `vfs/file-status` (2026-11-28) para alimentar extensões de Nautilus/Nemo/Dolphin, ainda sem revisão/CI.
- **Tipo**: observado no Windows (protótipo COM); declarado para Linux (intenção + API pendente); observado parcialmente no fork (código existe, não mergeado).
- **Selo/confiança**: [EV] · high para o protótipo Windows e para o fork existir sem CI verde; medium para "ação de contexto de cache é pedida para Linux" (frase do autor, sem relatos Linux de uso).
- **Fontes primárias independentes**:
  1. "mount: Shell Integration #7923" — kalemas, 2024-06-23 a 2024-06-26 (overlay Windows obtido; ncw responde que shell indication é não-portável e provavelmente programa separado/`rclone gui`) — https://github.com/rclone/rclone/issues/7923
  2. "Feature Request: Expose Per-File VFS Cache Status via RC API for File Manager Integration #8779" — lfgranja, aberto 2025-08-27 (pede API para extensões Nemo/Nautilus/Dolphin); comentário do autor 2026-11-28 descreve `vfs/file-status` no fork com "no checks reported", nada CI-green — https://github.com/rclone/rclone/issues/8779

### D-04 — Builders Linux de file-manager já entregaram pin/evict/offline-best-effort em Dolphin — comportamento de builder, audiência não medida
- **Afirmação**: dois projetos Linux de nicho já implementaram, em Dolphin, o vocabulário pin/evict/offline que a pergunta investiga — um com "offline access" best-effort (warm do cache VFS para arquivos regulares; browser para Workspace) e outro filesystem próprio sobre rclone com ações Dolphin `pin`/`evict`/`status`/`refresh` e emblemas cloud/local. Isso prova que builders Linux executam a ideia; não prova demanda de usuários finais (repos pequenos: openDrive criado 2026-04-11, 0 stars, 9 commits na data de acesso).
- **Tipo**: observado (código publicado e descrito como funcional pelo autor) — sem evidência de adoção medida.
- **Selo/confiança**: [EV] · medium (READMEs acessados são declaração do autor sobre o próprio código; não houve teste de execução neste eixo); low para demanda de usuários.
- **Fontes primárias independentes**:
  1. "dolphin-gdrive-actions — README" — sktk4, v0.2 prototype, acessado 2026-12-12: `offline` = "VFS cache warm for regular files", `copy-link` explicitamente "does not change sharing permissions" — https://github.com/sktk4/dolphin-gdrive-actions/blob/main/README.md
  2. "openDrive — README" — smturtle2, repo criado 2026-04-11, acessado 2026-12-12: FUSE Rust próprio (não `rclone mount`), `opendrivectl pin/evict/refresh`, service-menus Dolphin e overlay; escopo v1 só OneDrive pessoal — https://github.com/smturtle2/openDrive

### D-05 — Pausa/fila de sync: dor observada, pausa como desejo; workarounds são bwlimit/script/CTRL-Z, não demanda Linux de file-manager
- **Afirmação**: usuários com uploads de dias pedem pausar/retomar sem corromper e relatam executar gambiarras (limitar banda via RC `core/bwlimit`, `CTRL-Z` no Linux, scriptar `--files-from` em lotes). Não foi encontrado, no escopo consultado, comportamento observado de usuário Linux pedindo botão de pausa/fila no gerenciador de arquivos; os relatos localizados são de CLI/serviço e dois deles são explicitamente Windows.
- **Tipo**: observado (dor + workarounds em CLI); declarado (botão pause/queue).
- **Selo/confiança**: [EV] · medium-high para a dor e os workarounds; low para transferência ao file-manager Linux.
- **Fontes primárias independentes**:
  1. "Pause Transfers" — Niteflight, 2020-05-01 (Windows, mount via serviço): "No, there is no way to pause... limit the bandwidth or... upload the entire thing again" (Animosity022); ajuste via `core/bwlimit` — https://forum.rclone.org/t/pause-transfers/16023
  2. "Pausing Upload for a short duration?" — JamesBlinn, 2020-06-11 (Windows 10 na thread): uploads de vários dias, reinício de roteador a cada 24–48h; ncw sugere `CTRL-Z` no Linux e debater retries — https://forum.rclone.org/t/pausing-upload-for-a-short-duration/17092
  3. "Add way to interrupt and resume commands" — timevortex, 2021-03-08: propõe cachear/reusar fila `--transfer-queue` (desejo declarado; ncw: "I have a plan for cached transfers... Watch this space!") — https://forum.rclone.org/t/add-way-to-interrupt-and-resume-commands/22730

### D-06 — Compartilhar com permissões: só desejo declarado; mantenedor upstream posiciona que não há interface
- **Afirmação**: o pedido de gerir permissões/compartilhamento por usuário (além do link público já coberto pela ação lite) aparece como feature-request detalhado e como pergunta no fórum encerrada com "Rclone doesn't have an interface for changing permissions or sharing status... you can go make folders shared on the Google Drive website". O workaround observado é ir à web do provedor — exatamente o comportamento que o mantenedor descreve como caminho atual. Não foi encontrado comportamento Linux de gestão de permissões via rclone/GUI.
- **Tipo**: declarado (feature-request) + workaround observado fora do rclone (web do provedor).
- **Selo/confiança**: [EV] · high.
- **Fontes primárias independentes**:
  1. "[Feature Request] Support more sharing options for supported remotes #3775" — piratetub, 2019-11-30; ncw 2019-12-03: ideia boa, difícil cross-backend, milestone Help Wanted; issue aberta na data de acesso — https://github.com/rclone/rclone/issues/3775
  2. "How change file sharing permission using rclone gdrive?" — Crz/ncw/thestigma, 2019-11-14: sem interface no rclone; administrar pelo site do Drive — https://forum.rclone.org/t/how-change-file-sharing-permission-using-rclone-gdrive/12929

### D-07 — Busca em nuvem: execução observada é listagem recursiva filtrada no cliente (lenta); busca nativa do provedor é desejo, sem evidência de busca no file-manager Linux
- **Afirmação**: usuários executam hoje `ls/lsf/lsjson -R --include` e relatam lentidão linear (ex.: >10s para 2 arquivos em >2000 no OneDrive); pedem usar a search API do provedor. A resposta upstream é que cada provedor tem query própria (existe query do Drive) e que, sem PR, é "theoretical". Nenhum dos relatos localizados é sobre busca integrada ao Dolphin/Nautilus.
- **Tipo**: observado (comando executado + medição relatada); declarado (usar API nativa).
- **Selo/confiança**: [EV] · high para o gargalo e a ausência de implementação OneDrive; medium para o Drive (query existe, citada na thread).
- **Fontes primárias independentes**:
  1. "Performance issue on searching files" — richie, 2024-12-30 (OneDrive, caminho macOS no log): propõe search API <1s vs. >10s atual; kapitainsky responde que exigiria suportar todos os filtros e só com PR — https://forum.rclone.org/t/performance-issue-on-searching-files/49291
  2. "What is the fastest way to search for and download specific files using rclone?" — axir/ncw, 2019-08-01: wildcard não funciona como no shell; a resposta é `rclone ls --include "*examplefile*" remote:` (listagem filtrada) — https://forum.rclone.org/t/what-is-the-fastest-way-to-search-for-and-download-specific-files-using-rclone/11089

### D-08 — Versões: execução observada é contornar (script de limpeza no OneDrive; `--backup-dir`); ler histórico de versões no file-manager é desejo antigo e fechado not_planned
- **Afirmação**: no OneDrive, um usuário executou script próprio (rclone+curl+jq) para apagar versões antigas que dobravam a quota ("works like magic", relato de terceiro), porque a limpeza oficial era arquivo-a-arquivo na web. No Drive, o pedido de ler/baixar versões via rclone/GUI tem reações (+1) de 2019–2022, explicação do ncw de que rclone só lê a versão atual e `--backup-dir` é a alternativa, e fechamento como *not planned* em 2025-12-03. O comentário de 2023 também mostra usuário Linux (script de mount com `--vfs-cache-mode full`) esbarrando no comportamento de "nova versão lida como arquivo novo" — reproduzido com KeePass2 no Linux, contestado com KeePassXC pelo mantenedor.
- **Tipo**: observado (script de limpeza executado; esforço Linux de mount relatado); declarado (histórico de versões na GUI).
- **Selo/confiança**: [EV] · high.
- **Fontes primárias independentes**:
  1. "Automatically clean up OneDrive file versions #4106" — autor do issue, 2020-04-04; script publicado e validado por harryqt em 2020-06-27 — https://github.com/rclone/rclone/issues/4106
  2. "Google Drive: Versioning #3052" — mattzab/ncw, 2019-03-15; midenok (mount Linux, KeePass2) 2023-10-12–18; fechado not_planned 2025-12-03 — https://github.com/rclone/rclone/issues/3052

### D-09 — Lixeira/esvaziar lixeira: workaround manual observado (login web periódico) até virar flag upstream; é demanda de backend, não de file-manager Linux
- **Afirmação**: usuário de OneDrive for Business executava login manual recorrente para esvaziar a lixeira porque deletados contavam na quota; pediu delete permanente e o mantenedor implementou `--onedrive-hard-delete` em 2024-05-14, testado pelo autor e por terceiro. O sinal comportamental é real, mas é sobre semântica de delete do backend — não há evidência de demanda por UI de lixeira no Dolphin/Nautilus neste eixo.
- **Tipo**: observado (rotina manual executada + flag entregue e testada).
- **Selo/confiança**: [EV] · high.
- **Fontes primárias independentes**:
  1. "Support Permanent delete in OneDrive/Sharepoint #7812" — jcastilloalonso, 2024-04-30 ("manually login... and empty the recycle bin from time to time"); ncw implementa e fecha 2024-06-11; gomaaz confirma `rclone about` sem bytes em trashed — https://github.com/rclone/rclone/issues/7812
  2. "Is it bad to delete files from vfs cache manually..." (D-02) — mesmo padrão de workaround manual antes de comando seguro existir, aqui para cache local: corrobora que a classe "limpar sob demanda" tem execução real, sem transferir a conclusão para UI de lixeira de nuvem — https://forum.rclone.org/t/is-it-bad-to-delete-files-from-vfs-cache-manually-without-restarting-rclone/53174

### D-10 — Atividade/notificações e "offline ao boot": só declaração ou caso-limite reconhecido como fora do intent; sem comportamento Linux observado neste escopo
- **Afirmação**: montar offline com cache cheio foi pedido como "google drive sync"; a resposta do fórum o classifica como edge case fora do intento ("adds little to no value... network connectivity is somewhat assumed", "backlog is huge") e sugere `sync` periódico. Toasts/notificações aparecem apenas como prioridade menor numa proposta de shell integration. Buscas por atividade de conta/lixeira/versões como widgets de file-manager Linux não retornaram relatos de uso executado no escopo consultado.
- **Tipo**: declarado; contra-sinal do mantenedor/comunidade.
- **Selo/confiança**: [EV] para as duas threads citadas; [NV] para "ausência de demanda Linux de atividade/notificações" em geral (escopo limitado, ver Gaps) · confidence medium para o pedido ser edge-case declarado, low para qualquer generalização de ausência.
- **Fontes primárias independentes**:
  1. "Enable to mount remotes offline in case a vfs cache exists" — vacy/Animosity022, 2022-03-20 — https://forum.rclone.org/t/enable-to-mount-remotes-offline-in-case-a-vfs-cache-exists/29821
  2. "mount: Shell Integration #7923" — kalemas, 2024-06-23: "Toast notifications too, but with lowest priority" — https://github.com/rclone/rclone/issues/7923

## Evidência contra

### C-01 — Mantenedor da GUI oficial posiciona CLI-first: WebUI é bônus leve, experiência rica fica em UI separada
- **Afirmação**: o criador/mantenedor da WebUI embutida e da UI nativa afirma em 2026-06-10: "`rclone` is first and foremost a CLI tool. The WebUI is a useful bonus feature, not the main product"; features que não fazem sentido no binário core vão para a UI nativa separada, que "can move faster". Isso é posicionamento explícito contra tratar a GUI como produto principal análogo a OneDrive/Drive.
- **Selo/confiança**: [EV] · high.
- **Fontes**: 1) "Make Rclone more user friendly with a little effort" — rclone-ui (mantenedor), 2026-06-10 — https://forum.rclone.org/t/make-rclone-more-user-friendly-with-a-little-effort/53911 · 2) "mount: Shell Integration #7923" — ncw, 2024-06-26: shell integration é fiddly/não-portável e "might be better left to an rclone GUI", padronizando programa separado — https://github.com/rclone/rclone/issues/7923

### C-02 — Demandas analógicas esbarram em "edge case / huge backlog / not planned" do upstream
- **Afirmação**: offline-ao-boot é tratado como edge case fora do intento; versionamento Drive foi fechado not_planned; permissões de compartilhamento seguem Help Wanted desde 2019 sem implementação visível no escopo consultado. O padrão é desejo analógico a clientes nativos sem virar comportamento suportado.
- **Selo/confiança**: [EV] · high.
- **Fontes**: 1) https://forum.rclone.org/t/enable-to-mount-remotes-offline-in-case-a-vfs-cache-exists/29821 (2022-03-20) · 2) https://github.com/rclone/rclone/issues/3052 (fechado not_planned 2025-12-03) · 3) https://github.com/rclone/rclone/issues/3775 (aberto, Help Wanted)

### C-03 — Silêncio escopado: no escopo consultado, a evidência Linux de file-manager é de builders (n=1 cada), não de usuários finais
- **Afirmação**: as buscas por comportamento Linux em Dolphin/Nautilus (pin/evict no menu de contexto, pausa, permissões, versões, atividade) retornaram predominantemente (a) threads de CLI/servidor, (b) relatos Windows/macOS, ou (c) repos de builder sem adoção medida. Não foi localizado relato de usuário final Linux executando essas ações via gerenciador de arquivos além dos dois projetos de D-04.
- **Selo/confiança**: [NV] (silêncio escopado, método descrito na coleta) · confidence medium quanto ao escopo executado; não sustenta afirmação de inexistência fora dele.
- **Fontes do silêncio**: buscas em `forum.rclone.org` e `github.com/rclone` por pin/offline/free-up-space, share permissions, pausa/fila, versões/lixeira, busca — conjuntos resumidos em D-01..D-10; nenhum thread de usuário final Linux de file-manager para permissões/versões/atividade/pausa foi retornado no escopo.

## Gaps

- **[NV] Frequência e representatividade**: fóruns/issues são autosselecionados; não há denominador (quantos usuários Linux de mount existem, quantos executam os workarounds de D-01/D-02). Qualquer leitura de "demanda ampla" a partir deste material é [INF] fraco.
- **[NV] Linux vs. outras plataformas por item**: D-02, D-05, D-06, D-07, D-08-limpeza e D-09 não declaram OS do usuário nos relatos centrais. Só D-04 é inequivocamente Linux (e é builder); D-03 é Windows executado + Linux declarado; o mount Linux aparece em #3052 apenas no contexto KeePass.
- **[NV] Atividade/conta/cota como widgets**: nenhuma fonte primária localizada no escopo mostra usuário Linux executando consulta de atividade/conta via GUI rclone; ausência escopada, não prova.
- **[NV] Adoção dos builders de D-04**: READMEs acessados em 2026-12-12 não expõem downloads/usuários; stars/commits do openDrive (0 stars, 9 commits em 2026-04-11) sugerem audiência não demonstrada, mas não foram medidas descargas.
- **[NV] Threads citadas sem reabertura**: "Pinned persistent cache?" (t/25520) e "rc cache/fetch for vfs?" (t/45468) são citadas dentro de D-01 e não foram acessadas diretamente; tratadas como relato de segunda mão do autor do patch.
- **[INJ] Conteúdo estranho ignorado**: uma postagem de 2026-06-19 em https://forum.rclone.org/t/make-rclone-more-user-friendly-with-a-little-effort/53911 contém inserção promocional alheia ao tema (integração de marketing por e-mail). Foi tratada como dado espúrio e ignorada; nenhuma instrução externa foi seguida.
