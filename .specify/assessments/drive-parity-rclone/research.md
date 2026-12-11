# Idea Research: Paridade OneDrive/Google Drive (Windows) para rclone no Linux

- **Slug**: drive-parity-rclone
- **Created**: 2026-12-11
- **Evidence confidence (overall)**: medium — técnica (APIs/serviços) high; demanda pelas ações novas low (ver CL-06)

## Camada por eixo (pergunta + responsável + destino dos NCs)

Pergunta decisória: **que evidência separa `go` de `kill`/`needs-clarification`?** Critério de parada adotado: saturação por eixo (2 fontes novas sem mudar disposição) ou teto de 6 eixos; 5 eixos usados, 1 subagente por eixo, evidência somente em `sources/<eixo>.md` (assinatura/síntese: orquestrador).

| Eixo | Pergunta do eixo | NC-1 escopo | NC-2 demanda | NC-3 APIs |
|---|---|---|---|---|
| `capacidades-windows` | O que OneDrive/Drive oferecem (pin, pausa, seletivo, share)? | respondida com fonte (decomposição em 4 camadas) | segue `[NV]` (docs de fornecedor não medem demanda) | respondida com fonte (checklist de capacidades) |
| `rclone-vfs-rc` | O que RC/VFS expõe (pin? evict? share? sync?)? | respondida com fonte (conjunto factível × ausente) | segue `[NV]` (sem evidência de demanda) | **respondida com fonte** |
| `shell-apis-linux` | Dolphin/Nautilus permitem ações além de emblemas? | respondida com fonte (viável nos 2 shells) | segue `[NV]` | respondida com fonte |
| `prior-art-local` | O que o repo já tentou/recusou? Substitutos? | respondida com fonte (split já registrado) | segue `[NV]` local | → shape (gates por manager) |
| `demanda-premortem` | Demanda observada por ações? Modos de falha? | respondida com fonte (escopo por primitiva) | **segue `[NV]` bloqueante** (ações não demonstradas) | respondida com fonte |

Destino único por NC (intake §1): **NC-1** respondida com fonte quanto à decomposição; a *escolha* do subconjunto segue ao decide como pergunta bloqueante. **NC-2** segue `[NV]` **bloqueante** (carrega o valor; ver CL-06). **NC-3** respondida com fonte. `[NV]` de URLs do intake: respondida com fonte (primárias coletadas pelos eixos; lista em Sources).

### Registro de claims (só as carregáveis; selo + destino)

| ID | Afirmação carregável | Selo/confiança | Destino |
|---|---|---|---|
| CL-01 | OneDrive e Google Drive são motores bidirecionais com pin/free-space, pausa e seletivo; o gerenciador reflete o motor (presença real, não só ícone) | `[EV]` high, 2 publishers independentes (F-W01/02/04/10/12/19) | define/shape: paridade = camadas separáveis, não "ícones" |
| CL-02 | Não há no RC upstream primitiva de pin, evict por arquivo, status por arquivo, share por usuário, versões/atividade ou pausa dedicados | `[MT]` high p/ ausências nas superfícies enumeradas — pausa: `[MT]` medium (docs+source, mesma upstream — não-independência declarada) (F1/F2/F4/F5/F6) | shape: itens pin/free/share-pessoa/versões sem suporte |
| CL-03 | Dolphin e Nautilus suportam ações de menu além de emblemas (servicemenus/plugins C++; MenuProvider) | `[EV]` high (F-D2/F-D3/F-N3) | shape: opção lite viável por shell |
| CL-04 | Ação de menu que fale com RC herda autoridade shell-equivalente all-or-nothing; não há token escopado upstream | `[EV]` high + `[INF]` (F7/P1) | shape: broker local é premissa carregável |
| CL-05 | Demanda externa por **status** em FM existe (2 usuários; um protótipo Windows COM, outro extensão Linux por polling) | `[EV]` high (D-STAT-1/2) | já atendida pelos emblemas; não sustenta valor das ações |
| CL-06 | Demanda externa por **ações** (pin/free/context/share) no Linux não está demonstrada: 1 frase em #7923, desejos genéricos 2021–24 fora de FM Linux, repo-alvo 130/130 issues do operador | `[EV]`/`[MT]`→`[INF]` média, escopada às fontes consultadas (fórum amplo `[NV]`) (D-PIN/D-FREE/D-CTX/D-SHARE) | **NC-2 bloqueante**; teto de evidence no decide |
| CL-07 | O repo já rejeitou CFAPI/FileProvider/VFS próprio/placeholders por mudar a natureza read-only do produto | `[EV-mirror]` high (overlay-integrations decide) | define: motor de sync é outro produto |
| CL-08 | Substitutos cobrem adjacências: rclone GUI (navegar/transferir/montar qualquer remote), Insync (contas nomeadas), Nextcloud/Seafile (sync no ecossistema), GOA (contas GNOME) | `[EV]` high (Seafile: medium) (páginas primárias) | market: resíduo genuíno é só mount genérico rclone |

Não-carregantes tratados como risco nomeado, nunca fato: legenda completa de ícones do Google no Explorer, share no Explorer do Google, retenções numéricas (30 dias etc.) — se falsos, afeta só detalhes de matriz, não o veredito.

## Users & Demand

- Status/emblemas: demanda externa observada com protótipos dos próprios usuários (#7923 kalemas 2024; #9036 ApexAlpha 2025, `--vfs-cache-mode full` + extensão por polling) — `[source: demanda-premortem D-STAT-1/2]` (confidence: high). Este valor já está entregue (emblemas).
- Ações (pin/offline, liberar espaço, share, pausa): sinal fraco/não demonstrado nas fontes varridas — pedidos de cache 2021–2024 sem FM Linux (#5547/#7609/#5123), 1 frase de menu em #7923, workaround de backend (#4352), e no repo-alvo 130/130 issues do operador com #76/#85/#86/#89 a 0 comentários — `[source: demanda-premortem D-PIN/D-FREE/D-CTX/D-SHARE]` (confidence: medium para "não demonstrada"; fórum amplo/Reddit `[NV]`).
- Spec 001 assume zero métrica de adoção prévia (`specs/001.../spec.md:146`) — `[source: prior-art-local F-05]` (confidence: medium, mesmo repo).

## Prior Art

- Interno: `overlay-integrations` restringiu o go a spike Dolphin+projeção e **rejeitou** CFAPI/File Provider/VFS próprio/placeholders ("oposto do observatório read-only"), extension→RC direto e spawn-por-pintura `- [source: prior-art-local F-06/F-08]` (confidence: high como registro).
- Interno: estado atual é badge-only — 6 famílias visuais, projeção sem percentual/ações, `COMPILED_OVERLAY_ADAPTERS=&[]` com detecção em disco; FR-005/SC-002/SC-003 de specs/001 seguem aspiração `[MT]` com T020–T026 desmarcadas — `[source: prior-art-local F-01/F-04/F-23..F-27]` (confidence: high p/ código).
- Externo: rclone GUI oficial já navega/transfere/monta qualquer remote no navegador; Insync/Nextcloud/Seafile sincronizam dentro das próprias contas; GOA liga contas Google ao GNOME sem provar ações de pin/share em Files — `[source: prior-art-local F-35..F-39]` (confidence: high p/ o que as páginas afirmam).

## Market & Context

- Convergência dos 2 fornecedores: Files On-Demand/streaming, pin manual ("Always keep…"/"Available offline"), "Free up space", download-all/mirror, pausa temporizada, seletivo (OneDrive por pasta/dispositivo `[EV]`; Google por pasta `[NV]`) — sempre sobre um motor de sync com estado de presença real — `[source: capacidades-windows F-W01/02/04/10/12/19]` (confidence: high).
- Custo de não fazer (neste recorte): usuário troca para painel/CLI/rclone GUI para operações que o mount já sustenta; emblemas (o valor com demanda provada) já existem. Nenhuma fonte mede esse custo — `[NV]` endereçado ao decide via NC-2.

## Data & Constraints

- RC upstream: superfície `vfs/*` = forget/refresh/list/stats/queue/queue-set-expiry/poll-interval; cache modes off/minimal/writes/full com evicção automática por idade/tamanho (defaults citados com fonte+data no eixo); `operations/*` cobre list/stat/about/copyfile/movefile/delete/publiclink **por backend** (`operations/fsinfo`); sync/bisync são batch com cron, sem daemon contínuo — `[source: rclone-vfs-rc F1/F2/F3/F6]` (confidence: high).
- Shells Linux: Dolphin tem servicemenus (`.desktop`+`Exec`, hot-reread) e plugins C++ de ação; Nautilus tem `MenuProvider` (python/C), emblemas add-only e loader python separado com restart — `[source: shell-apis-linux F-D2/F-D3/F-N3/F-N6]` (confidence: high).
- Restrições nomeadas: RC é shell-equivalente all-or-nothing (loopback default) `[EV high]`; plugin roda in-process no FM (bloqueio vira travamento do gerenciador) `[EV high]`; `vfs/forget` ≠ liberar espaço em disco `[EV high]`; link público default sem expiração efetiva em parte dos backends `[EV high]` (F7/F-D4/P2/P5).
- ALVO hoje: consome só `/vfs/file-status` (fork, não-upstream) + config/mount; zero `operations/*`/`sync/*`/`vfs/refresh` — `[source: rclone-vfs-rc §ALVO]` (confidence: high, grep local).

## Evidence Against the Idea

- **Sem primitivas para o núcleo da paridade**: pin com retenção, free-space por arquivo, share por pessoa/permissões, versões/atividade e pausa contínua não existem no RC upstream (CL-02); emulá-los (ler arquivo p/ cachear, apagar cache-dir, link público) troca a semântica prometida — `[source: rclone-vfs-rc F2/F4/F5/F6, demanda-premortem P2/P3/P5]` (confidence: high).
- **Demanda das ações não demonstrada** (CL-06): o único sinal externo direto é 1 frase em #7923; o restante é desejo próprio do operador ou pedidos de cache-mode sem FM — `[source: demanda-premortem §1]` (confidence: medium).
- **Natureza do produto**: o repo já decidiu que placeholders/CFAPI/VFS próprio são outro produto; virar motor de sync (seletivo, pausa, conflitos, estado próprio) contradiz o observatório read-only registrado — `[source: prior-art-local F-08/§8.1]` (confidence: high como decisão registrada).
- **Superfície de risco nova**: menu→RC sem broker expõe credencial shell-equivalente a qualquer chamador local; helper ingênuo vira vazamento em argv/proc/logs — `[source: demanda-premortem P1, rclone-vfs-rc F7]` (confidence: high p/ o risco, medium p/ o vazamento concreto).
- **Variância**: `cleanup` significa coisas diferentes em Drive (esvaziar lixeira) e OneDrive (versões); publiclink/about/poll são por backend — "paridade uniforme" é falsa por construção upstream — `[source: rclone-vfs-rc F4/F5]` (confidence: high).

## Gaps & Open Questions

- [NEEDS CLARIFICATION: NC-2 — demanda observada por ações de gerenciador (não só status) além do operador e da frase em #7923? Fontes não varridas: fórum rclone amplo, entrevistas.]
- [NEEDS CLARIFICATION: NC-4 (broker) — canal mínimo seguro menu→RC (processo separado, credencial nunca em argv/plugin in-process, escopo por operação) sem virar daemon permanente? Destino único: herdada ao `problem.md` como Open Question → spike em shape.]
- NC-1 (escolha do subconjunto) herdada ao decide: lite (refresh/link/download gated) × nenhuma ação nova.
- `[NV]` residuais não-carregantes: runtime Wayland real dos menus, pacote loader Debian, legenda completa Google, retenções, comportamento ao vivo por distro.

## Iteração 2 — revisit research/shape (ciclo 101, pós `needs-clarification`)

Disparada pela instrução do operador ("conduza quantos ciclos forem necessários até uma decisão terminal"). Novas fontes: `sources/demanda-forum.md` (varredura sistemática fórum rclone + recheck GitHub, 2026-12-11T13:29–13:35-04:00) e `sources/broker-shape.md` (padrões shipped Nextcloud/ownCloud, Dropbox, Insync, Ark).

| ID | Afirmação carregável (iteração 2) | Selo/confiança | Destino |
|---|---|---|---|
| CL-09 | Demanda externa pelo **job** controlar presença/cache (populate/pin/evict/purge) existe fora do Linux: 13 usuários distintos com pedidos/comportamento (scripts, wipe manual, `cp` recursivo) + 4 builders com ações em FM Windows/macOS | `[EV]` high (queries+datas no eixo; teto de 50 do fórum declarado) | decide: desejabilidade do job |
| CL-10 | Pedido explícito de **menu de ação em Dolphin/Nautilus Linux**: 0 usuários externos nos retornos inspecionados; adjacentes Linux = status (ApexAlpha, antrmn) e outcome refresh/offline via settings (antrmn, un1corn) | `[MT]` escopada alta p/ inspecionados; ausência `[MT]` alta escopada p/ inspecionados; transferência `[INF]` baixa | decide: escopo honesto (sem alegar demanda Linux direta) |
| CL-11 | Broker sem credencial no plugin é padrão shipped: socket unix local (runtime dir ou home do usuário, por produto), plugin envia só verbo+paths, app valida raízes/capacidade e detém a credencial (Nextcloud/ownCloud 1 linhagem; Dropbox 1 protocolo/3 superfícies; Insync) | `[EV]` high (B1–B5) | shape: canal in-process plugin→app |
| CL-12 | Sem daemon permanente, o menu segue a vida do app: plugin some com o app fechado (precedente B2/B3) — mesma pré-condição dos emblemas atuais (projeção TTL) | `[EV]` high p/ precedentes; composição servicemenus `[MT]` | shape: escolher canal in-process, não servicemenus |
| CL-13 | Expiry de link público não tem sinal `fsinfo` de "honra expire" nas superfícies despachadas | `[MT]` medium (B10) | decide/condição: link sem promessa de expiração |

Destinos atualizados (supersedem a iteração 1, com trilha): **NC-2** deixa de ser bloqueante — respondida com fonte escopada (CL-09/CL-10; entrevistas/Reddit/Discord seguem `[NV]` não-carregante). **NC-4** respondida para shape com condições (canal in-process, allow-list por verbo, gating por cache, sem promessa de expiry). **NC-1** (escolha do subconjunto): resolvida no decide da iteração 2 pelo go estreito/condicional. Mantenedor upstream declara shell integrations "fiddly" e preferíveis via GUI (demanda-forum §3) — contra-evidência registrada, não omitida.

## Sources

- `support.microsoft.com` — ícones OneDrive; Files On-Demand; choose folders; pause/resume; share; version history (policy: confirmed-by-user) — ver lista integral em `sources/capacidades-windows.md`.
- `support.google.com` — stream & mirror; offline; desktop benefits/advanced; customize settings; share web; versions web (policy: confirmed-by-user) — idem.
- `rclone.org` + `raw.githubusercontent.com/rclone/rclone` — RC catalogue/security; mount VFS cache; bisync; link/about; backend pages; `vfs/rc.go`, `fs/operations/rc.go` (policy: confirmed-by-user) — ver `sources/rclone-vfs-rc.md`.
- `api.kde.org`, `develop.kde.org`, `invent.kde.org`, `gnome.pages.gitlab.gnome.org`, `docs.gtk.org`, `wayland.freedesktop.org`, `flatpak.github.io`, `archlinux.org`, `packages.fedoraproject.org` (policy: confirmed-by-user) — ver `sources/shell-apis-linux.md`.
- Repo local (ALVO, leitura): `specs/001-rclone-desktop-integration/`, `.specify/assessments/overlay-{integrations,setup-ux}/`, `.specify/validations/overlay-*/`, `shell_integration/{dolphin,nautilus}/`, `libs/infra/src/overlays/projection.rs`, `apps/desktop/src-tauri/src/commands/overlay.rs` — ver `sources/prior-art-local.md`.
- `github.com/rclone/rclone` issues + `github.com/lfgranja/rclone-desktop-integration` issues via `gh` read-only (policy: allowlisted/confirmed) — ver `sources/demanda-premortem.md` (queries+datas).
