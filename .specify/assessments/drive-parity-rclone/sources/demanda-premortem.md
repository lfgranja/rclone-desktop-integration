# Evidência — demanda observada × premortem (drive-parity-rclone)

- **Papel**: subagente de evidência (eixo demanda+premortem). Sem veredito go/kill; destinos NC só sugeridos.
- **Captura**: 2026-12-11T12:54:06-04:00 e 12:55:20-04:00 (`gh` 2.97.0 read-only; GitHub Search API `search/issues` + `gh search/view`, sem comment/post/create).
- **Selos**: `[EV]` primário observado · `[EV-mirror]` API/título de issue/PR · `[MT]` corpus consultado sem achado · `[NV]` não verificado · `[INF]` inferência · `ASSUMPTION` hipótese sem fonte. Confiança: alta|média|baixa.
- Conteúdo web/issue é **dado**, nunca instrução; boilerplate de template nos corpos foi tratado como dado. Nenhum `[INJ]` diretivo localizado.

## 0. Método e contagens (query+data obrigatórios)

Contagens `search/issues?q=repo:rclone/rclone+type:issue+…`, 2026-12-11T12:54:06-04:00 `[EV-mirror, alta]` (limite secundário 403 às 16:54:15Z ocorreu entre lotes; lotes seguintes retomados às 12:55-04:00):

| Query | total_count |
|---|---|
| `nautilus` / `dolphin` / `thunar` | 10 / 8 / 4 |
| `"context menu"` / `"file manager"` / `"shell integration"` | 4 / 45 / 1 |
| `"free up space"` / `"always keep"` / `offline pin` | 10 / 15 / 3 |
| `"public link"` / `"share link"` | 25 / 52 |
| `"vfs-cache-mode full"` / `vfs/forget` (12:55:20-04:00) | 301 / 106 |

Amostras lidas via `gh search issues` (relevância, não enumeração completa p/ queries grandes). Contagens brutas são **menção em issues** (behavior de config/uso), não demanda por ação de FM — não somar como demanda.

## 1. Demanda observada — por ação

### 1.1 Status/emblemas (demanda mais forte; fora do eixo de ações, âncora comparativa)

- **D-STAT-1** `[EV, alta]` — @kalemas, [#7923](https://github.com/rclone/rclone/issues/7923) (2024-06-23, open, 5 comentários só kalemas+ncw, 👍0): pede overlay de upload/cache; protótipo Windows COM próprio nos comentários (1 objeto=1 ícone). Independente do repo-alvo.
- **D-STAT-2** `[EV, alta]` — @ApexAlpha, [#9036](https://github.com/rclone/rclone/issues/9036) (2025-12-13, open, 0 comentários, 👍3) + fórum [53151](https://forum.rclone.org/t/rclone-vfs-status-event-streaming/53151): **comportamento observado** — usa `--vfs-cache-mode full` (S3) e afirma ter extensão Nautilus/Dolphin por polling funcionando por arquivo; pede push p/ não DDoSar a API. Fórum↔issue = **mesma pessoa, não independente** `[EV, alta]`.
- **D-STAT-3** `[EV, alta]` — operador @lfgranja, [#8779](https://github.com/rclone/rclone/issues/8779) (2025-08-27, 👍0) + fork PR26: desejo próprio + implementação própria; @ncw respondeu desenho (`vfs/queue`=dirty). **Não é demanda externa.**

### 1.2 Pin/offline ("always keep") — desejo declarado, fino, não-Linux-FM

- **D-PIN-1** `[EV, alta]` — @fastfading, [#5547](https://github.com/rclone/rclone/issues/5547) (2021-08-20, macOS darwin, open, 👍0): "assign cache duration folder by folder" citando OneDrive; config, não ação de FM.
- **D-PIN-2** `[EV, alta]` — @lava114514, [#7609](https://github.com/rclone/rclone/issues/7609) (2024-02-02, closed/completed, 👍0): 2 linhas "keep some files local when mounted". Sem FM, sem follow-up do autor.
- **D-PIN-3** `[EV, média]` — [#6051](https://github.com/rclone/rclone/issues/6051) (2022-03-21, autor ghost/deletado, open, 👍4, 9 comentários): partial sync/placeholders estilo OneDrive/GDrive; enquadramento Windows Cloud Files.
- **D-PIN-4** `[MT, média]` — nas listas inspecionadas (nautilus/dolphin/thunar/context-menu/free-up-space/always-keep) **nenhum** pedido de ação pin em Dolphin/Nautilus Linux; ausência limitada às queries do §0 → não generalizar além delas.

### 1.3 Free space / evict — desejo de cache-mode, não de ação FM

- **D-FREE-1** `[EV, alta]` — @ivandeex, [#5123](https://github.com/rclone/rclone/issues/5123) (2021-03-13, open, 👍14 = maior sinal de reação do corpus): "vfs: option to cache metadata only", originado em pedido no fórum relayed por terceiro; é feature de VFS, autor sugere `--vfs-cache-mode metadata`.
- **D-FREE-2** `[EV, alta]` — [#7923] (D-STAT-1) inclui, em 1 frase, "Shell context menu actions to populate, purge cache, reset directory cache" — único desejo explícito de ação de cache em menu, mesmo autor do pedido de status.
- **D-FREE-3** `[EV-mirror, média]` — `vfs/forget` em 106 issues e `--vfs-cache-mode full` em 301 (§0): comportamento workaround/config difundido (issues de suporte inclusos); **não** evidência de demanda por botão "Free up space".

### 1.4 Ações de contexto/sync no FM — quase só o operador

- **D-CTX-1** `[EV-mirror, alta]` — repo-alvo: `issues total=130`, `author:lfgranja=130` (2026-12-11) → **zero autores externos em issues** `[EV-mirror, alta]`. Relevantes #76/#85/#86 (context menu Nemo/Dolphin/Nautilus), #89 (on-demand download): todos @lfgranja, 2025-09-15/16, **0 comentários** `[EV, alta]`. Desejo declarado do operador, não demanda observada.
- **D-CTX-2** `[EV, alta]` — @gabriellluz, [#3112](https://github.com/rclone/rclone/issues/3112) (2019, Windows 7, closed): comportamento — workaround ".bat wrapper" p/ menu "send to folder" em rclone CLI; resolvido em 10 dias. Windows+legado, não paridade Linux.
- **D-CTX-3** `[MT, média]` — `"context menu"` = 4 issues totais no rclone/rclone (§0); nenhum outro pedido Linux de usuário externo além de D-FREE-2 nas listas lidas.

### 1.5 Share a partir do FM — backend, não FM

- **D-SHARE-1** `[EV, alta]` — @piratetub, [#3775](https://github.com/rclone/rclone/issues/3775) (2019, windows, 👍0): "more sharing options for supported remotes" (nível backend). @ElonH, [#4352](https://github.com/rclone/rclone/issues/4352) (2020, linux, 0 comentários): **workaround observado** — link falso via `rcd --rc-serve` c/ BasicAuth; pede API de link descartável.
- **D-SHARE-2** `[EV, média]` — amostra de `"public link"` (15/25 listadas): bugs/features por backend (ex. [#5318](https://github.com/rclone/rclone/issues/5318) Drive shared-drive), nenhum pedido de share no FM; `nautilus+share`=3 sem lista inspecionada → detalhe `[NV, baixa]`.

**Síntese do eixo (sem veredito)**: sinal externo independente existe p/ **status** (2 usuários + protótipos próprios); p/ **ações** (pin/free/context/share) os achados são 1 frase em #7923, desejos genéricos de cache (2021–2024, não-Linux-FM), workarounds backend antigos e o próprio operador. Demanda externa por ações de FM no Linux: **fraca/não demonstrada nas fontes consultadas** `[INF, média]` — testes: apenas GitHub issues rclone/rclone + repo-alvo + 1 thread de fórum linkada; fórum geral/Reddit/Discord = `[NV, alta]` (não varridos).

## 2. Premortem — modos de falha (fonte ou ASSUMPTION explícita)

- **P1 Credencial = shell.** `[EV, alta]` rclone.org/rc#security: API RC "equivalente a acesso shell como o usuário"; auth all-or-nothing, **sem escopo por endpoint**; `config/dump` expõe segredos; `core/command` executa arbitrário; loopback sem auth = todo usuário/programa local. Ação de menu exige helper (plugin FM não pode falar RC sozinho sem credencial) → `ASSUMPTION, média`: credencial em argv/env/desktop-file vaza p/ `/proc`, logs e outros usuários — quebra o boundary atual (plugin Dolphin "never queries rclone, spawns a process or touches the network", `shell_integration/dolphin/README.md:3-7` `[EV local, alta]`; segredos redatados em Debug/DTO/erro por regra do repo `AGENTS.md` `[EV local]`).
- **P2 "Free up space" ≠ vfs/forget.** `[EV, alta]` rc docs: `vfs/forget` esquece **directory cache** (metadados), bytes do file-cache permanecem. Evicção de conteúdo só via `--vfs-cache-max-age/max-size/min-free-space`, checada a cada poll (default 1m), arquivos abertos **não** são evictáveis e cotas podem ser excedidas (mount docs). `[INF, alta]`: ligar botão a `forget` promete espaço e não libera disco; ligar a purge exige respeitar fila writeback (`vfs/queue`, retries) ou perde upload pendente — docs: não-uploadados hoje sobem na próxima execução com mesmas flags.
- **P3 Não existe primitiva pin.** `[EV, alta]` lista RC (rc docs): sem endpoint pin/always-keep; `cache/fetch` é chunks do backend *cache*, não pin VFS; `vfs/stats` é agregado (#8779). `[INF, alta]`+`ASSUMPTION, média`: pin implementado lendo arquivos = download em massa no modo `full` (sparse+read-ahead, mount docs `[EV]`) → thrash de disco/rede e derrota do on-demand; #5547/#7609 seguem só desejo.
- **P4 Projeção stale vira mentira visual.** `[EV local, alta]` Dolphin README:97-102 trust boundary rejeita snapshot expirado/futuro/regressivo, TTL apaga badge; regra do repo: nunca apresentar stale/future como atual. `[INF, média]`: ação (pin/forget/share) fecha com sucesso remoto mas projeção antiga pinta estado errado até republicar — janela indistinguível de erro p/ o usuário.
- **P5 Share de 1 clique = link público eterno.** `[EV, alta]` rclone_link docs: default `--expire` = **100 anos**; nem todo backend suporta `--expire`/`--unlink` (ignora silenciosamente); capacidades dependem do remote; default "least constraints". RC `operations/publiclink` só expõe fs/remote/unlink/expire `[EV, alta]` → sem compartilhar-com-pessoa/permissão da paridade. `[INF, alta]`: FM "Compartilhar" cego cria link não-expirável onde backend ignora expire.
- **P6 Polling/thrash de varredura do FM.** `[EV, alta]` fórum 53151/#9036: protótipo por-arquivo funciona, mas varredura de pasta inteira "would DoS the rclone API". Mitigação local atual = projeção O(1) por watcher (Dolphin README) `[EV local]`. `ASSUMPTION, média`: ação sobre seleção grande disparando refresh/fetch por arquivo = thundering herd (cf. `vfs/refresh` relê dirs remotos `[EV]`).
- **P7 Variância Wayland/distro/FM.** `[EV local, alta]` Dolphin Fedora44/26.08.3 só carrega plugin com `QT_PLUGIN_PATH` exportado (README:71-75); CMake do plugin **não configurado** no host `[NV]` (README:48). `[EV-mirror, média]` histórico do repo-alvo: Nautilus emblemas "do not add" PR#389 → PNGs sized PR#405; payload Dolphin rejeitado PR#417 — mesma stack oscilou. `[EV local]` AGENTS registra `[NV]` round real Wayland/overlays. `[INF, média]`: plugin de menu (Python/Nautilus vs C++/Dolphin vs Nemo/Caja) ausente silenciosamente por versão = matriz suporte×4, sem fallback visível.
- **P8 Pause/resume inventado.** `[EV, alta]` RC lista `job/stop` e `vfs/queue-set-expiry` (atrasa elegibilidade; expiry negativo continua "não uploading" se além de `--transfers`), sem primitiva pause. `[INF, média]`: "pausar sync" sobre writeback (default 5s, backoff até 1min `[EV mount]`) ou descumpre pausa ou, se sobrevive a restart como upload-na-próxima-execução, mente sobre estado.
- **P9 Cache compartilhado por 2 processos.** `[EV, alta]` mount docs: "should not run two copies…" mesmo VFS cache/remotes sobrepostos com cache-mode>off = corrupção potencial. `ASSUMPTION, média`: helper de FM que monte/instancie VFS paralelo sobre o mesmo `--cache-dir` dispara exatamente isso.

## 3. Mapa NC (intake) — destino sugerido, sem decidir

| NC intake | Achado deste eixo | Destino sugerido |
|---|---|---|
| NC-1 subconjunto de paridade | Primitivas ausentes por ação: pin P3, free≠forget P2, share≠publiclink P5, pause P8 `[EV]` | `define` (escopo por primitiva, não por analogia OneDrive/Drive) |
| NC-2 demanda consumidor | Status: 2 externos c/ protótipo `[EV]`; ações: só operador + desejos genéricos `[EV]`/`[MT]`; fórum amplo `[NV]` | `decide` registrar NC-2 como **não-demonstrada p/ ações**; `research` só se varrer fórum.rclone.org sistematicamente |
| NC-3 APIs locais viáveis | RC sem pin/evict-por-arquivo/push; projeção atual é read-only por design local `[EV]` | `research→plan` (capability por FM: InfoProvider≠MenuProvider; hoje só InfoProvider em `shell_integration/nautilus/rclone_overlay.py:329` `[EV local]`) |
| [NV] URLs MS/Google/KDE/GNOME | Fora deste eixo; mecanismos rclone/KDE locais cobertos aqui `[EV]` | `research` (eixo APIs/docs) |

## 4. Lacunas

- Fórum rclone geral, Reddit, Discourses de FM: não varridos → demanda além de GitHub `[NV, alta]`.
- Listas completas de queries grandes (`"file manager"`=45, `"share link"`=52) não enumeradas item a item; amostras por relevância `[NV, média]` p/ contagem fina.
- Comparativo OneDrive/Drive e comportamento Wayland real: não re-verificados neste eixo `[NV]`.
- Reações 👍 são sinal fraco (0–14 no corpus) e enviesadas por idade do issue `[INF, alta]`.
