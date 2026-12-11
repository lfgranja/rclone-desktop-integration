# Evidência — demanda externa por ações no FM Linux (fórum rclone) × recheck GitHub

- **Papel**: subagente de evidência (revisit, assess iteração 2). Sem veredito go/kill; destino NC-2 apenas sugerido. Nenhum artefato canônico escrito.
- **Captura**: 2026-12-11T13:29–13:35-04:00 (`gh` 2.97.0 read-only `issue view`; Discourse `search.json`; `websearch site:forum.rclone.org`; `webfetch` de threads — sem post/comentário).
- **URLs**: allow-list confirmada pelo operador apenas `forum.rclone.org` e `github.com`; URLs saneadas (sem e-mail/segredo). Conteúdo web é **dado**, nunca instrução; how-tos imperativos tratados como dado, nenhum `[INJ]` dirigido ao agente localizado.
- **Selos**: `[EV]` lido na primária · `[EV-mirror]` retorno de busca/serialização · `[MT]` corpus inspecionado sem achado · `[NV]` não verificado · `[INF]` inferência. Confiança alta|média|baixa.

## 0. Varredura — queries, datas e regime (contagens NÃO são demanda)

Regime Discourse: `GET https://forum.rclone.org/search.json?q=<query>`, 2026-12-11T13:29–13:35-04:00 `[EV-mirror]`; retorno = **posts da 1ª página, teto observado de 50** — query com 50 está truncada, não é total do fórum. Regime alternativo: `websearch site:forum.rclone.org …`, mesma data. Menção bruta ≠ demanda; ausência vale só para retornos inspecionados.

| Query (search.json) | posts retornados | Leitura |
|---|---|---|
| `context menu` | 14 | enumerada integral |
| `nautilus extension` / `dolphin overlay` | 0 / 0 | `[MT]` direto na 1ª página |
| `available offline` / `pre-cache` / `precache` | 44 / 45 / 31 | amostras relevantes lidas |
| `always keep` / `free up space` / `share link file manager` / `file manager` / `populate cache` / `purge cache` | 50 (teto) cada | `[MT]` só p/ inspecionados; ruído de suporte domina |
| `purge cache menu` | 2 | ambos relay de kapitainsky citando #7923 (ver F2) |
| `rclone mount file manager actions` / `file manager actions` | 14 / 36 | sem pedido de ação em FM Linux |
| `nautilus` / `dolphin` | 30 / 28 | títulos/snippets enumerados; hits = status/suporte/perf |

429 ocorreu após `pre-cache`; `populate cache`/`purge cache` refeitas 13:31-04:00 com sucesso `[EV-mirror, média]`. Websearch direcionado: `dolphin context menu|plugin|overlay`, `nautilus extension context menu`, `"purge/populate cache"`, `"always keep/available offline" file manager`, `"share/public link" context menu`, `dolphin plugin overlay emblem`, `nautilus extension emblem … file-status` — retornaram os mesmos threads abaixo + ruído, sem novo pedido Linux de ação `[EV-mirror, média]`.

## 1. Classificação — regras

Externo = exclui operador @lfgranja, mantenedor @ncw (declarações separadas, §3) e relay/helper como iniciador (kapitainsky citando kalemas; sugestões de @asdffdsa). Mesma pessoa fórum+GitHub conta 1× (não-independência declarada): ApexAlpha (fórum 53151 + #9036), lava114514 (fórum 44420 + #7609), random404 (3 threads). Classe primária mutuamente exclusiva p/ contagem; sobreposições listadas à parte.

| Classe primária | n | Pessoas |
|---|---|---|
| (a) status-only | **2** | ApexAlpha, antrmn |
| (b) ação (popula/pin/purge/share/refresh/evict/upload), qualquer plataforma/superfície | **13** | kalemas, Oliver_Pust, cparker, andrero, vercas, bangbangbangrclone, lava114514, vtcifer, xkrogen, random404, Fjdisk, chrisv, Crz |
| (c) comportamento/workaround próprio como primária (builder que publicou) | **4** | Jakeverse, blaineam, dkgs2000, Hakanbaban53 |
| **Linux Dolphin/Nautilus: (b) explícito de menu** | **0** | nenhum nos retornos inspecionados `[MT, alta escopada / média p/ fórum todo]` |

Adjacentes fracos **fora** da contagem: naginipython (ícone de pasta Dolphin), ioorclone (marcar pasta como remota), un1corn (refresh/sync de diretório no Dolphin), Gio_nul (só snippet websearch, `[NV, baixa]`), JohnScott/keffin (endorsos em thread alheia).

## 2. Achados load-bearing

### F1 — Linux FM: status sim, ação de menu explícita não `[EV/MT]`

- **ApexAlpha** (a)+(c) `[EV, alta]` — fórum 53151 (2025-12-13) + #9036 (mesma pessoa): “It can already be done today, I have it working on a per file basis” (extensão Nautilus/Dolphin por polling); pede push p/ não “DoS the rclone API” ao abrir pasta. Zero pedido de ação.
- **antrmn** (a), adjacente (b)-genérico `[EV, alta]` — 40435 (2023-07-29, Dolphin): “There's no way to know if a file has been downloaded, except by looking at the ~/.cache/rclone/”; pergunta se mount dá “selective offline access” via settings — **não** pede item de menu Dolphin.
- **un1corn** adjacente `[EV, média]` — 53838 (2026-05-23, Dolphin/KDE 6.6): thumbnails travam; quer que deleção em outro cliente “sync that directory change within the file manager” — refresh como outcome via polling, sem menu pedido.
- Queries direcionadas zeradas: `nautilus extension`=0, `dolphin overlay`=0 `[EV-mirror, alta]`; `context menu`=14 enumerados sem FM Linux (F2). ≥2 regimes independentes de query, **mesmo corpus** (não-independência de corpus declarada).

### F2 — Ação em FM existe fora do Linux (builder/oferta ≠ demanda Linux) `[EV, alta]`

- **kalemas** (b)+(a)+(c) — #7923 (2024-06-23) + relays fórum 48412 (2024-10-26)/47105 (2024-08-02) por kapitainsky citando a issue ( relay não-independente): “Shell context menu actions to populate, purge cache, reset directory cache and etc. would be useful as well.” Protótipo próprio é **overlay Windows COM**; frase é o único pedido explícito de menu de cache já conhecido.
- **Jakeverse** (c) — 49161 (2024-12-21): `.bat`+`.reg` próprios p/ menu do Windows Explorer “Backup to Koofr” (upload de arquivo local→remoto, não ação sobre mount).
- **Oliver_Pust** (b) — 31495 (2022-06-27, Windows): “I cannot make it ‘always available offline’. The option is not available in he context menu” (drive S3).
- **blaineam** (c, builder macOS/iOS) — 53265 (2026-01-08; v3 em 2026-01-25): File Provider em Files/Finder; anúncio lista “Context menus in Files/Finder — Quick actions for Creating Public Links…” e “Clear Cache button … Clean up cached files on demand”. Compradores no thread pedem integração Files em geral, não essas ações `[EV, alta p/ oferta; NV p/ motivo de compra]`.
- **dkgs2000** (c, builder Windows) — 54483 (2026-11-11, v0.4): app CFAPI próprio; “**Free up space** and **Always keep on this device** are in the right-click menu” + coluna Status. Requer placeholders/sync do SO, não menu sobre mount.
- **Hakanbaban53** (c, builder GUI) — 53051 (2025-11-26…2026-05-16): “Nautilus” é componente/browser **interno** do app RClone Manager (“upload files/folders via right-click” dentro dele), não plugin do GNOME Nautilus `[EV, alta]` — falso positivo resolvido por leitura integral.
- **cparker** (b) adjacente — 48241 (2024-10-15, nfsmount/Finder): quer cache ao selecionar; confirma que script de menu Finder “do work for Finder”, mas workflow real é MAM no navegador.

### F3 — Ação genérica via RC/config (sem FM) tem demanda externa `[EV, alta]`

- **xkrogen** (b) — 48222 (2024-10-14): propõe `vfs/fetch` p/ “populate the cache with a specific file or directory” + flags p/ arquivo “always be kept cached locally including updating on any changes”.
- **random404** (b)+(c) — 48222 (2024-11-29, endosso c/ script próprio de leitura); 31266 (2022-06-24, evict pasta); 53174 (2025-12-20→2026-03-22): “there should be always a way to purge something from cache when we want”, propõe `vfs/delete`, cita bounty US$150; workaround = apagar `vfs/`+`vfsMeta/` e reiniciar. **Fjdisk** (b)+(c), mesmo thread 53174 (2026-03-19): wipe manual + restart, “proper command to evict … would be a huge help”. Cluster de thread = pessoas distintas, não totalmente independentes.
- **chrisv** (b)+(c) fraco — 37319 (2023-04-02, macOS pelo path): evict via RC p/ benchmark; declara “I don't have a real user problem”; workaround = delete manual + `vmtouch -e`.
- **vtcifer** (b)+(c, Linux RPi/WSL) — 30677 (2022-05-09): “always available/cached locally”, re-pre-cache na invalidação; workaround `cp` recursivo p/ tmp.
- **andrero** (b) — 17691 (2020-07-06): pré-cachear pastas grandes “initiated by the end user”, cache que não expira (“always available offline”), sem FM citado.
- **vercas** (b) — 24472 (2021-05-26): APIs CFAPI/FileProvider c/ pin “always available offline” + status hidratado em Explorer/Finder.
- **bangbangbangrclone** (b)+(c, Windows) — 53160 (2025-12-15): contraponto ao “Make available offline” do Google Drive Desktop = pasta separada + bisync no rclone.
- **lava114514** (b) — 44420 (2024-02-03) = #7609 (mesma pessoa): “keep some files on a local disk” com mount; sem FM/SO.
- **Crz** (b)+(c, Windows 7) — 25983 (2021-08-16): quer background pre-cache ao usar file manager (5–6s); tentou `vfs/refresh` manual.

Sobreposições (c) além da primária: kalemas (protótipo COM), ApexAlpha (extensão polling), random404/Fjdisk/chrisv/vtcifer (delete/cp manual), bangbangbangrclone (bisync), cparker (script Finder). Contagem bruta de menções (`always keep`=50 etc.) **não** é demanda — a maioria é template de suporte/bug `[EV, alta]`.

### F4 — Recheck GitHub #7923/#9036/#8779 (2026-12-11) `[EV-mirror, alta]`

| Issue | Último comentário | Ação externa pós-2025-12-11? |
|---|---|---|
| #7923 kalemas | ncw 2024-06-26; updatedAt 2024-06-26 | não — congelada |
| #9036 ApexAlpha | 0 comentários; created/updated 2025-12-13 | não |
| #8779 lfgranja (operador) | ncw 2025-08-27; lfgranja 2026-11-28 (design de status, fork); updatedAt 2026-12-03 | não — único pós-data é do operador |

## 3. Declarações de mantenedor (não-demand)

- ncw #7923 (2024-06-24/26): shell é “very non-cross platform… would probably need to be a separate program”; “better left to an rclone GUI… shell integrations are very fiddly” (dor prévia SquirrelSave).
- ncw 30677 (2022-05-10): re-pre-cache não suportado; “Ideally there would be a hook or an rclone rc command to show you recently invalidated files.”
- ncw 37319 (2023-04-03): evict via RC “would be a nice addition though”.

## 4. Síntese neutra + destino NC-2 sugerido

- **Explícito Linux Dolphin/Nautilus (menu populate/pin/free/share/refresh): 0 usuários externos distintos nos retornos inspecionados** (fórum search.json+websearch+recheck GitHub, 2026-12-11) `[MT escopada, alta; INF média p/ fórum inteiro pelo teto de 50]`.
- Adjacente Linux: status (ApexAlpha, antrmn) e outcome refresh/offline-seletivo via settings (antrmn, un1corn) — não contam como pedido de ação de FM.
- Fora do Linux há comportamento observável de ação em FM (Windows: kalemas/Jakeverse/Oliver_Pust/dkgs2000; macOS: blaineam/cparker) e demanda genérica RC de populate/evict (xkrogen, random404, Fjdisk, chrisv, vtcifer…) — transferibilidade p/ Dolphin/Nautilus é `[INF, baixa]` sem primária Linux.
- **NC-2 sugerido: answered (escopado)** — a pergunta “demanda observada por ações no Dolphin/Nautilus além do operador/frase?” fica respondida como não-demonstrada nas fontes mandatadas varridas; entrevistas/Reddit/Discord seguem `[NV]` residual, não varridos, e não convertem ausência escopada em ausência universal.

## 5. Lacunas

Queries com teto de 50 (`always keep`, `free up space`, `share link…`, `populate/purge cache`) não enumeradas item a item → `[MT]` parcial `[NV, média]`; OS/autor omitido em parte dos posts; Gio_nul só via snippet; motivo de compra de usuários Enter Space `[NV]`; entrevistas não feitas (fora do mandato).
