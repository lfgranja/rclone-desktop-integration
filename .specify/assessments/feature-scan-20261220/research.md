# Idea Research: varredura de funcionalidades para o rcloneDI

- **Slug**: feature-scan-20261220
- **Created**: 2026-12-20
- **Pergunta decisória**: que funcionalidades valem a pena no rcloneDI, cruzando capacidade do rclone, expectativa de concorrentes e dor real de usuários?
- **Evidence confidence (overall)**: medium
- **Método**: 3 eixos paralelos (subagentes) com fontes citadas; este documento é a síntese do orquestrador. Fontes em `sources/`. Lentes não aplicáveis a uma varredura de features (declaradas como puladas): *Market & Context* (não é um produto novo) e *Data & Constraints* (nada de dados de usuário envolvido).

## Users & Demand

As dores mais frequentes e sustentadas (`sources/user-pain-points.md`) gravitam em torno de **estado invisível ou mentiroso do mount** (#1 cache sem controle, #2 unmount com uploads pendentes, #3 mount preso, #4 estado mentiroso, #7 GUI sem progresso) e da **ausência de UI para o que a CLI esconde** (#6 backlog, #8 persistência de mounts). Android/SAF (#11) e integração com gerenciador (#12) são lacunas em que o rcloneDI já tem diferencial estrutural.

## Prior Art

Concorrentes (`sources/competitor-features.md`) dão alto valor a: navegador multi-nuvem, mount nativo, menu de contexto, fila de transferências com histórico/retry, cópia server-side, agendamento, sync bidirecional, arquivos online-only, integração nativa (ícones/tray/autostart) e credenciais/read-only. Drive nativo (Drive/OneDrive/Dropbox) é a régua de "online-only" e de busca.

## a) Cruzamento e fila priorizada

Ordenação declarada por: dor (frequência) × impacto da capacidade × presença nos concorrentes ÷ esforço. Sem soma ponderada - cada linha justifica.

| # | Candidato | Capacidade (rclone) | Dor / concorrente | Esforço | Por quê |
|---|---|---|---|---|---|
| 1 | **Saúde do cache VFS + disco por mount** | `vfs/stats`, `core/du` (#13, #19) | Dor #1/#3 alta; nenhum concorrente resolve | baixo | Fecha a dor mais repetida exibindo o que o rclone já devolve; consumidor = painel por mount. Depende do #3: `vfs/stats.diskCache` e `vfs/queue*` só têm dados com `--vfs-cache-mode > off`. |
| 2 | **Unmount seguro com fila de uploads** | `vfs/queue`, gate no `mount/unmount` (#14) | Dor #2 alta (perda de dados) | médio | Evita perda de dados: bloquear/avisar enquanto houver uploads; é o risco de maior impacto. |
| 3 | **Opções de montagem no diálogo** | `mount/mount` com `vfsOpt`/`mountOpt` (#17) | Dor #1/#2/#15 | médio | Hoje o mount usa defaults (`vfs-cache-mode=off`); expor cache-mode/max-size/write-back/read-only é o ajuste de maior alavancagem. |
| 4 | **Histórico de transferências + jobs + desmontar tudo** | `core/transferred`, `core/stats-reset`, `job/list`, `mount/unmountall` (#21, #22, #18) | Dor #7 alta; concorrente #10 alto | baixo | O painel hoje só mostra "agora"; histórico e reset são baratos. |
| 5 | **Persistência de mounts + auto-start** | configuração do app + systemd do próprio daemon (já supervisionado) | Dor #8 alta | médio | Usuários editam unit systemd porque a GUI não persiste mounts. |
| 6 | **Formulário dinâmico de remoto** | `config/providers` (+ `options/info`) (#24) | Dor #10 média; concorrente #17 alto | médio | Maior ganho de usabilidade no setup de remotes, sem mudar a API de criação. |
| 7 | **Navegador e operações de remote (CRUD/sync como job)** | `operations/list|stat|mkdir|movefile|delete`, `sync/copy` `_async` (#1, #2, #12, #3) | Concorrente #11 alto; dor #5/#14 | médio-alto | Transforma o app de observador em executor; exige confirmação destrutiva e gate por `operations/fsinfo`. Respeita as anti-metas (rclone executa, o app aciona via RC). |
| 8 | **Ferramentas de arquivo** | `operations/check|hashsum|size|copyurl|cleanup` e revogar link (#6, #7, #8, #5, #9, #11) | Concorrente #14; dor #5 | baixo | Cada uma é um botão + relatório reaproveitando jobs. |
| 9 | **Descoberta de capacidades** | `rc/list`, `operations/fsinfo` (#25) | Habilitante | baixo | Esconde o que o daemon/fork não tem em vez de falhar; é pré-requisito do #7 — se o #7 for escolhido, faça o #9 primeiro. |
| 10 | **Limitador de banda** | `core/bwlimit` (#20) | Impacto médio | baixo | Um input + leitura. |

## b) O que o rcloneDI já cobre (não repetir)

Mount como volume, emblemas e menu de contexto, broker de ações, gestão de remotes, transferências ativas, provider SAF Android com escrita, setup/OAuth guiado, topicamento de segurança (loopback, segredos, `[EV]/[NV]`).

## c) Evidence Against the Idea

- **Anti-metas**: o projeto rejeita virar motor de sync/conflitos (`OBJETIVO.md` §7 item 1 em `:53` e §4 "Fora" em `:28`). O candidato #7 deve ficar em "acionar rclone por RC e mostrar o resultado", nunca em motor próprio.
- **RC API = acesso de shell ao usuário do rclone**: `operations/purge|delete`, `backend/command` e `core/command` exigem confirmação explícita e gate por `operations/fsinfo` (#2, #10).
- **Fork**: a disponibilidade de cada método no fork pinado é `[NV]` até teste ao vivo; os itens 1, 3, 4 e 6 dependem de métodos estáveis há muito tempo.
- **Esforço real**: online-only (#18) e busca indexada (#16) são altos (o VFS do rclone é parcial); não entram agora.

## d) Gaps & Open Questions

- `[NEEDS CLARIFICATION: qual apetite/prazo do SWE para o próximo ciclo?]`
- `[NEEDS CLARIFICATION: escrita/execução de operações no remote é desejada, ou o app fica só de observação?]` (os concorrentes dão valor alto; as anti-metas permitem acionar via RC, não implementar sync)
- `[NV]`: métodos disponíveis no fork pinado (`rc/list` ao vivo).
- `[NV]`: idiomas DE/FR/JA/ZH/RU não confirmados na pesquisa.

## URL Trust Policy

Todas as fontes foram acessadas por subagentes em 2026-12-20 sob o pedido amplo do operador (confirmação registrada). Hosts: `rclone.org`, `raw.githubusercontent.com`, `forum.rclone.org`, `github.com`, `reddit.com`, `docs.cyberduck.io`, `mountainduck.io`, `expandrive.com`, `airexplorer.net`, `raidrive.com`, `multcloud.com`, `goodsync.com`, `support.google.com`, `support.microsoft.com`, `help.dropbox.com`, `rcloneview.com`, `ultra-explorer.app`. Todas são URLs públicas `https`, sem credencial embutida e fora de loopback/espaço privado → **allowlist por classe** (nenhuma recusada); nenhum redirect foi seguido por conta própria.

## Fontes

- `sources/rclone-capabilities.md` (25 capacidades; docs oficiais do rclone)
- `sources/competitor-features.md` (20 funcionalidades; 12 produtos)
- `sources/user-pain-points.md` (15 dores; fóruns, GitHub, Reddit, Stack Overflow)
