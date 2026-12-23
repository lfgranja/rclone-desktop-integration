# Idea Research: nova varredura de funcionalidades do rcloneDI

- **Slug**: feature-scan-20261223
- **Created**: 2026-12-23
- **Pergunta decisória**: depois da onda 013–023, qual é a próxima funcionalidade que
  mais fecha dores reais sem violar as anti-metas?
- **Evidence confidence (overall)**: medium-high para features (fontes primárias EN);
  low para idiomas não-EN e preços.
- **Método**: 4 eixos em paralelo — 3 subagentes de pesquisa web (concorrentes, dores,
  integrações) + 1 eixo local de capacidade RC (daemon real upstream/fork). Fontes em
  `sources/`; esta síntese é do orquestrador.
- **Lentes puladas** (declaradas): *Market & Context* e *Data & Constraints* (não é
  produto novo nem envolve dados de usuário).

## Users & Demand

As dores sustentadas em 2025–2026 continuam sendo **mount travado/mentindo**, **cache
sem controle de disco**, **estado invisível de upload** e **feedback ausente**. Novidades
do período: o upstream ganhou `vfs/stats`, `vfs/queue`, `--vfs-cache-min-free-space` e
opções de mount por RC (v1.70, 2025-06; v1.75, 2026-07), e o ecossistema de GUIs cresceu
(rclone-ui, rclone-manager, Monti). Mesmo assim, PRs de perda silenciosa de dados e
relatos de mount que bloqueia o gerenciador seguem abertos em 2026.

## Prior Art

O survey de concorrentes confirma que o valor está em **qualidade de mount + observabilidade
de transferências**, não em existir um mount. Pares entregam wizard, jobs/agendador,
compare/diff, cópia server-side, tray/daemon, pin offline e sync. O rcloneDI não pode
adotar tray/daemon, pin/evict falso nem sync (anti-metas), mas pode adotar a parte de
apresentação: compare read-only, cópia entre remotes em uma ação, preview de operações.

## a) Cruzamento e fila priorizada

Ordenação declarada: `impacto × confiança × fechamento ÷ (esforço × risco)` (1–5;
esforço só desempate). Cada linha justifica.

| # | Candidato | Capacidade (rclone) | Dor / concorrente | Esforço | Score | Por quê |
|---|---|---|---:|---:|---:|---|
| 1 | **Preview obrigatório de operação destrutiva** | `operations/list`/`fsinfo` antes de `delete/purge` | Perda de dados (rclone #8405/#8922/#10527), qualquer GUI de deleção | S | 37.5 | Uma GUI que deleta tem que ser mais segura que a CLI; o preview é barato e verificável. |
| 2 | **Notificações in-app acionáveis** | estado já polido (013/016) | Feedback ausente (Round-Sync #357, forum 54283), sem tray | S | 30 | Multiplica o valor do que já existe; respeita a anti-meta de tray. |
| 3 | **WCAG 2.2 AA no painel ao vivo** | frontend | Leitor de tela real segue `[NV]` | S | 30 | Região viva `polite/atomic` para o refresh de 2 s; checagens 2.4.11/2.5.7/2.5.8; fecha o lado automatizável. |
| 4 | **Watchdog de liveness por mount + triagem** | `vfs/stats` com timeout, `mount/listmounts`, `core/pid` | Mount travado (rclone #10352/#10519, forum 53161) | M | 13.3 | Maior severidade restante; distingue "montado" de "montado e sem responder" e oferece restart seguro. |
| 5 | **Guarda de pressão de disco do cache** | `vfs/stats.diskCache`, `vfs/queue-set-expiry`, opções de mount (014) | Cache sem controle (dores #1, forum 53318/53478) | S–M | 8 | 013 mostra o número; ninguém age sobre ele. Sem evict falso. |
| 6 | **Compare/diff read-only entre dois paths** | `operations/check`, `operations/hashsum` | Botão Compare da RcloneView | M | 12 | Estruturalmente não é motor de sync: só relatório. |
| 7 | **Coluna e página de propriedades no Nautilus** | payload Python existente + colunas | Integração (Nautilus API 52.alpha) | S–M | 6.8 | Superfície natural do observatório; API instável é o risco. |
| 8 | **Export sanitizado de diagnóstico** | `config/paths`, logs do app, `operations/about` | Erros crípticos (pedido ritual no fórum) | S | 12 | Ajuda o suporte sem expor segredo. |
| 9 | **Cópia/movimentação server-side entre remotes** | `operations/copyfile`/`movefile` | Núcleo de Air Explorer/MultCloud | M | 6 | Alto valor, mas exige confirmação e gate por `fsinfo`. |
| 10 | **Busca/recents/thumbnails no SAF Android** | `querySearchDocuments` etc. | Diferencial Android | M | 3 | Distribuição Android ainda bloqueada; não é prioridade agora. |

**Fora da fila por decisão já tomada**: UI de status por arquivo no Android (defer do
operador), Explorer/Finder Sync (defer), tray/daemon (anti-meta), pin/evict (REJECT),
sync engine (anti-meta).

## b) O que o rcloneDI já cobre (não repetir)

Mount como volume, emblemas e menu de contexto, broker de ações, gestão de remotes,
transferências ativas + histórico + reset + desmontar tudo, VFS health por mount,
opções de mount, unmount seguro, persistência de mounts, formulário dinâmico de remote,
descoberta de capacidades, navegador de remote com operações, ferramentas de arquivo
read-only e revogação de link, bwlimit em runtime, setup/OAuth guiado, provider SAF
Android com escrita, tema e design system.

## c) Evidence Against the Idea

- **Anti-metas** (`OBJETIVO.md` §7): nada de motor de sync, banco operacional local,
  backend/login/telemetria, pin/evict falso, tray/daemon com o app fechado. Os candidatos
  1–8 foram filtrados por isso.
- **RC = acesso de shell**: `operations/purge`, `core/command`, `config/dump` exigem
  confirmação explícita e nunca podem exibir segredo.
- **`vfs/forget` não é evict**: só invalida o cache de diretórios; "liberar espaço" segue
  REJECT. A guarda de cache deve agir por opções de mount/expiry, não por evict falso.
- **Nautilus API instável** (52.alpha) e `[NV]` de disponibilidade nas distros.

## d) Gaps & Open Questions

- `[NEEDS CLARIFICATION: o SWE prioriza segurança de operações (preview) ou observabilidade de mount (watchdog) no próximo incremento?]`
- `[NV]`: `vfs/stats` de um mount travado responde? (o watchdog depende disso; teste ao vivo necessário)
- `[NV]`: Nemo/Caja têm a mesma superfície de colunas que o Nautilus?
- `[NV]`: preços dos concorrentes.
- Cobertura de idiomas: EN completa; PT parcial (snippets); DE/ES/FR/JA/ZH tentados sem sinal adicional.

## URL Trust Policy

Todas as fontes foram acessadas por subagentes nesta sessão (2026-12-23) sob pedido amplo
do operador, em URLs públicas `https`, sem credencial embutida e fora de loopback/espaço
privado → allowlist por classe. Hosts principais: `rclone.org`, `forum.rclone.org`,
`github.com`, `raw.githubusercontent.com`, `reddit.com`, `stackexchange.com`,
`rcloneview.com`, `rcloneui.com`, `mountainduck.io`, `cyberduck.io`, `expandrive.com`,
`airexplorer.net`, `raidrive.com`, `multcloud.com`, `goodsync.com`, `syncthing.net`,
`docs.gtk.org`/`gnome.pages.gitlab.gnome.org`, `api.kde.org`, `blogs.kde.org`,
`developer.android.com`, `developer.mozilla.org`, `w3.org`, `freedesktop.org`,
`flatpak.github.io`, `wiki.archlinux.org`, `support.microsoft.com`. Nenhum redirect foi
seguido por conta própria.

## Fontes

- `sources/rc-capability-gap.md` (eixo local: 97 métodos upstream, 98 no fork, 38 usados)
- `sources/competitors.md` (12+ produtos; 19 URLs)
- `sources/pain-points.md` (dores 2025–2026; 54 URLs)
- `sources/integrations.md` (GNOME/KDE/Android/a11y; 42 URLs)
