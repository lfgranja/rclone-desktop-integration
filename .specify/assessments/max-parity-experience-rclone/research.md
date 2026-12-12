# Idea Research: Paridade máxima de experiência GUI com OneDrive/Google Drive/Dropbox sobre o rclone

- **Slug**: max-parity-experience-rclone
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: medium

## Pergunta decisória e camada por eixo

**Pergunta**: que evidência separa `go` de `kill`/`needs-clarification` para expandir a GUI rumo à paridade máxima com OneDrive/Google Drive/Dropbox sobre o rclone? Critério de parada: saturação decisória (2 fontes novas sem mudar disposição) ou teto de 6 eixos.

| Eixo | Pergunta (1) | Responsável | Destino das NCs | Arquivo |
|---|---|---|---|---|
| demanda-observada | Há comportamento (não desejo) Linux além do lite? | subagente genérico declarado | NC-2: respondida escopada (sinal fraco/[NV] frequência) | `sources/demanda-observada.md` (D-01..D-10, C-01..C-03) |
| prior-art | Builders entregaram/falharam por quê? Alternativa melhor mata build? | idem | — | `sources/prior-art.md` (P-01..P-12) |
| capacidades-reais-rclone | Por item: primitiva real ou simulação? | idem | NC-1: **respondida com fonte** (doc primária rclone.org 2026-12-12 + código local) | `sources/capacidades-reais-rclone.md` (C-01..C-11) |
| alternativas-e-inacao | Custo nomeado de não fazer / adotar / construir? | idem | — | `sources/alternativas-e-inacao.md` (A-01..A-13) |
| restricoes-locais | O que constituição/anti-metas/venue vedam, item a item? | idem | NC-3: **respondida com fonte** (colisões INV × venue × condicional) | `sources/restricoes-locais.md` (R-01..R-20) |
| premortem | Se fracassar em 12 meses, por quê? | idem | lente adversarial: declaração do operador = `[TRANS]`, nunca evidência | `sources/premortem.md` (PM-01..PM-08) |

Selos: `[EV]` verificado na fonte acessada · `[EV-mirror]` mesma origem · `[MT]` ausência em enumeração · `[NV]` não verificado · `[INF]` inferência · `[TRANS]` captura do operador.

## Registro de claims (só as carregáveis)

| ID | Afirmação | Selo/confiança | Destino |
|---|---|---|---|
| CL-01 | Usuários executam hoje, sem primitiva, a liberação de cache na mão (`wipe` de `vfs/`/`vfsMeta/` + restart; ≥3 relatos), flags ~9999h p/ "sempre local" e dois mounts+union — dor e workaround reais, frequência `[NV]`, OS majoritariamente não declarado | `[EV]` alta p/ existência, `[NV]` frequência | Sustenta validade do problema (`adequate`); não sustenta demanda por pin/evict *simulados* (ver CL-04) |
| CL-02 | Demanda Linux de usuário final por ações expandidas no FM além do lite = **0 no escopo varrido**; o executado é de builders (2 projetos Dolphin nicho, protótipo Windows COM, fork sem CI) | `[MT]` alta no escopo, `[NV]` geral | Teto: problema não pode ser `strong` por demanda; premissa do operador declarada `[TRANS]`, nunca contada como fonte |
| CL-03 | Primitivas reais upstream (doc primária 2026-12-12): `operations/copyfile`+`sync/copy`, `core/stats`, `job/list\|status\|stop`, `vfs/queue*`, `operations/about` (feature-gated), `operations/publiclink`+`--expire` (só onde suportado), `operations/list`, `sync/bisync` (sob demanda/Cron), streaming por cache-mode — nenhuma fiada localmente exceto as já shipped | `[EV]` alta (doc primária × ausência local por grep) | Candidatos ADAPT da matriz (itens 4–6) |
| CL-04 | Sem primitiva enumerada: pin por arquivo, evict de dados por arquivo (`vfs/forget` = só directory-cache), share por pessoa/senha, pausa/retomada (`job/stop` ≠ pausa), busca indexada, daemon contínuo, % por arquivo fora do fork | `[EV]` alta por enumeração da doc RC + declaração local (`model.rs:838-849`) | Itens correspondentes = REJECT (simular = paridade falsa, PM-01/PM-02/PM-03) |
| CL-05 | Paridade Windows real (CFAPI) e macOS real (File Provider) exigem **possuir o sync root/motor**; rota legada (COM/overlay) tem teto de 15 slots e não roda sob CFAPI | `[EV]` alta (Microsoft Learn primário) | "Integral" = virar outro produto (dono da réplica), não estender o observador — fora do satélite |
| CL-06 | Constituição (VII, §5) + anti-metas (OBJETIVO §7) vedam sync-ownership, conta/backend/DB local, daemon; remover exige emenda com PR/SemVer (`constitution.md:82`) | `[EV]` alta (texto local) | NC-3 respondida: REJECT × INV só com emenda; opção recomendada os exclui |
| CL-07 | Custo de manutenção multiplica por plataforma: loader impõe linguagem (Python GNOME/C++ Dolphin, ADR 0007) e cada SO novo soma Tier A + transporte próprio + matriz de teste inexistente (Explorer COM in-process; Finder Sync extensão; SAF provider exportado) | `[EV]` alta (primárias MS/Apple/Android + ADR 0007) | Superfícies novas = DEFER por venue, fases próprias |
| CL-08 | Não há cliente oficial MS/Google p/ Linux; substitutos pagos (Insync por conta) não cobrem remote genérico rclone; abraunegg é motor próprio sem on-demand | `[EV]` alta | Alternativa "adotar" não fecha o recorte; inação nomeada em A-01..A-04 |
| CL-09 | Declaração "decisão já é GO" do operador | `[TRANS]` | Premissa registrada; proibida de sustentar score (lente adversarial do premortem) |

## Users & Demand

- Dor observada (execução, não desejo): liberar espaço apagando cache na mão e reiniciando, renomear+`forget`+refresh, flags extremas de retenção, dois mounts+union — `[source: demanda D-01/D-02, alternativas A-01..A-03]` (confidence: high existência / `[NV]` frequência e OS).
- Pausa/fila, permissões de share, versões na GUI, atividade/notificações: **desejo declarado** com workarounds em CLI/web do provedor, sem comportamento Linux de file-manager localizado — `[source: demanda D-05..D-10]` (confidence: high p/ desejo; low p/ transferência ao FM Linux).
- Builders Linux executaram pin/evict/offline-best-effort no Dolphin sem adoção medida (repos de nicho) — comportamento de builder, não demanda de usuário final — `[source: demanda D-04, prior-art P-11]` (confidence: medium).
- Mantenedor upstream posiciona CLI-first e shell integration como programa separado — `[source: demanda C-01/C-02]` (confidence: high).

## Prior Art

- Vendors oficiais sem desktop Linux deixaram abraunegg (motor own, sem Files On-Demand), onedriver (mount on-demand, cadência irregular) e ocamlfuse/FUSE3 — sobrevivência por sustentar motor/binding, não por plugin barato — `[source: prior-art P-01..P-04]` (confidence: high p/ fatos).
- Insync sustenta plugins por gerenciador cobrando por conta de nuvem; RcloneView/Mountain Duck/`rclone gui` vencem pelo painel/mount próprio, sem menu Linux por gerenciador provado nas primárias — `[source: prior-art P-05/P-06]` (confidence: high p/ escopo declarado).
- Windows: COM + teto de 15 overlays na rota legada; paridade real via CFAPI exige sync root próprio (NTFS/Desktop Bridge) — `[source: prior-art P-07]` (confidence: high). macOS: Finder Sync ≠ File Provider; Nextcloud mantém os dois modos com fricções, e pacote por gerenciador no Linux — `[source: prior-art P-08]` (confidence: high).
- Loaders Linux cobram por gerenciador × versão × ABI (Nautilus API 4 quebrada; KF6 não-bloqueante) — `[source: prior-art P-09, ADR 0007]` (confidence: high). SAF é picker mediado, não pasta montada com overlay/pin — `[source: prior-art P-10]` (confidence: high).
- Padrão mantido repetido: motor/painel próprio + plugin fino O(1) com cache — o desenho já shipped aqui (projeção TTL + broker) — `[source: prior-art P-11]` (confidence: medium, `[INF]` de generalização).

## Market & Context

- Alternativa oficial Linux: inexistente (MS/Google) — `[source: prior-art P-01, alternativas A-06]` (confidence: high).
- Alternativas pagas cobrem 3 nuvens nomeadas por conta, não remotes arbitrários rclone — `[source: prior-art P-05, alternativas A-07]` (confidence: high em preço/escopo 2026-12-12; `[NV]` EULA/BRL).
- Custo de não fazer: troca de contexto + wipes/flags manuais com risco nomeado (perda de upload pendente se cache purgado antes do write-back), **sem quantificação** em tempo/R$ nas fontes — `[source: alternativas A-01..A-04]` (confidence: high p/ existência, `[NV]` p/ magnitude).

## Data & Constraints

- Primitivas por item com fonte primária datada: ver CL-03/CL-04 e `sources/capacidades-reais-rclone.md` C-01..C-11 — `[source: capacidades]` (confidence: high; ausências por enumeração, ressalva método).
- Teto normativo de consultas (p95 ≤5s; ≤1/50; ≤4/ciclo; 10k/200) e fonte única de estado (VII) limitam profundidade por arquivo em qualquer superfície — `[source: restricoes R-01..R-06]` (confidence: high, texto local).
- Venue deste host: Linux; gradle/kotlinc/Xcode/cl/emulador ausentes, `adb devices` vazio — `[source: restricoes R-13]` (confidence: high, execução 2026-12-12).
- Estimativas de esforço/prazo por superfície: **nenhuma fonte** — qualquer número seria invenção `[NV]` — `[source: restricoes G-08]`.

## Evidence Against the Idea

- A premissa "mais próximo de 100%" colide com física do backend: 5 itens centrais da experiência concorrente (pin, liberar, share por pessoa, pausa, sync contínuo próprio) **não têm primitiva** — entregá-los seria simulação (CL-04, PM-01..PM-03) — confidence: high.
- Paridade real Win/mac nos fornecedores pressupõe **posse do sync root** (CFAPI/File Provider) — outro produto, não extensão do observador (CL-05) — confidence: high.
- Demanda Linux de usuário final para o expandido: **zero escopado**; quem executou foi builder (CL-02, PM-07) — confidence: high no escopo, `[NV]` geral.
- Manutenção multiplataforma sem receita (Insync cobra por conta justamente por isso) + matriz gerenciador×versão×distro com falha silenciosa típica (PM-04) — confidence: high.
- Cobertura partida do gate (Dolphin C++ fora do `verify.sh` local; pin de 30 testes) torna verde local insuficiente para superfícies novas (PM-08) — confidence: high.

## Disposição provisória por item (formato do decide)

1. Emblemas de status — **ADOPT** (entregue) · 2. Atualizar listagem — **ADAPT** (entregue) · 3. Link público gated — **ADAPT** (entregue; expiração só se fsinfo/backend provar) · 4. Baixar cópia p/ local — **ADAPT** (primitiva real; chooser exige spike por shell) · 5. Painel transfers/jobs/stats sem pausa — **ADAPT** (primitiva real) · 6. Cota/about gated — **ADAPT** (feature-gated) · 7. Versões/atividade/lixeira — **DEFER** (sem list/restore uniforme) · 8. % no emblema — **AVOID** (desenho) · 9. Pin — **REJECT** · 10. Liberar espaço — **REJECT** · 11. Share por pessoa/senha — **REJECT** · 12. Pausa/motor contínuo GUI — **REJECT** · 13. Conta/busca indexada/web — **REJECT** · 14. Superfícies Explorer/Finder/SAF — **DEFER** (venue + assess próprio por plataforma).

## Gaps & Open Questions

- NC-2 residual `[NV]`: frequência/representatividade da dor e demanda Linux além das queries escopadas (sem denominador, sem telemetria por desenho) — herdada ao define.
- Matriz por backend (About/CleanUp/expire/trash/revisões por fornecedor) não examinada item a item além do Drive — `[NV]`.
- Chooser de download por shell (Dolphin/Nautilus) nunca prototipado — viabilidade `[NV]` até spike.
- Transporte app↔shell Win/mac (pipe/App Group), assinatura/notarização, canais de distribuição — `[NV]`.
- Contrato upstream de status (#8779) sem resposta do mantenedor — `[NV]` carregado.
- Wayland real, temas não-Adwaita/Yaru, Qt/KF variado, FUSE real neste host — `[NV]` (PM-04/PM-06).

## Sources

- Locais: intake desta slug; `.specify/assessments/drive-parity-rclone/{decision,research}.md` + `sources/*`; `docs/adr/0005*`, `docs/adr/0007*`; `.specify/memory/constitution.md`; `OBJETIVO.md` §§4–10; `libs/domain/src/{ports,model}.rs`, `libs/infra/src/rc/*`, `libs/infra/src/overlays/*`.
- Primárias externas (acesso 2026-12-12, URLs sanitizadas nos arquivos de eixo): rclone.org (`/rc/`, `/commands/rclone_mount/`, `/commands/rclone_link/`, `/commands/rclone_about/`, `/commands/rclone_cleanup/`, `/commands/rclone_bisync/`, `/drive/`, `/gui/`); Microsoft Support + Learn (OneDrive requirements/icons, Explorer COM, overlay handlers KB3106961, CFAPI); Google Support (Drive desktop requirements); Apple Developer (Finder Sync, File Provider); Android Developers (SAF/DocumentsProvider); fórum do rclone e GitHub (issues #7923, #8779, #3775, #3052, #7812, #4106 e threads D-01..D-10); Insync/RcloneView/Mountain Duck (pricing/home); abraunegg/onedriver/ocamlfuse (READMEs/releases).
- Detalhe por achado (título+URL+data+confiança) em `sources/{demanda-observada,prior-art,capacidades-reais-rclone,alternativas-e-inacao,restricoes-locais,premortem}.md`.
