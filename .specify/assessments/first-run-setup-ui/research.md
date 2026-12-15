# Idea Research: UI de primeira execução para instalação e configuração facilitadas

- **Slug**: first-run-setup-ui
- **Created**: 2026-12-15
- **Evidence confidence (overall)**: medium — restrições locais e compatibilidade de provedores `[EV]`/high com âncoras diretas; demanda/população `[NV]` bloqueante (NC-1), que impede confiança alta no conjunto

## Pergunta decisória e critério de parada

Que evidência separa `go` de `kill`/`needs-clarification` para uma UI de primeira execução que (a) detecte/oriente a instalação do rclone, (b) faça bootstrap seguro do par rcd-autenticado-em-loopback + credencial `0600`, (c) auto-preencha a partir de config existente do usuário e (d) guie a criação de remotes nos provedores iniciais — sem violar startup fail-closed, regras de segredo e constituição?

Parada: saturação decisória dentro do teto de 6 eixos; eixo novo fundiria outro. Nenhuma rodada adicional após os 6 eixos (`sources/*.md`) porque os dois eixos portadores de NC bloquearam em `[NV]` nomeado, não em falta de busca.

## Camada por eixo (pergunta + responsável + destino das NCs + selos)

| Eixo | Pergunta do eixo | Responsável | Destino de NC | Fonte (`sources/`) |
|---|---|---|---|---|
| `demanda-observada` | Há comportamento observado de usuários travando no setup manual, ou só desejo declarado? | subagente research | **NC-1** | `demanda-observada.md` (D-01…D-16) |
| `prior-art` | O que já existe interna/externamente e por que falhou/venceu? | subagente research | — (gaps `[NV]`) | `prior-art.md` (F-I1…F-I6, F-E1…F-E9, F-X1) |
| `restricoes-locais` | O que código/docs vinculantes permitem/proíbem? | subagente research (explore, read-only) | **NC-2** | `restricoes-locais.md` (Findings 1–20) |
| `compatibilidade-nuvens` | Os 10 provedores nomeados têm backend rclone e que auth exigem? | subagente research | **NC-3** | `compatibilidade-nuvens.md` (tabela 10 linhas) |
| `alternativas-e-inacao` | O que acontece em cada alternativa, incl. não fazer? | subagente research | — (reforça NC-1 `[NV]`) | `alternativas-e-inacao.md` (F1…F17, A0…A6) |
| `premortem` | Se falhou mal, quais modos de falha (adversarial: credencial+rede+execução)? | subagente research | — (riscos nomeados) | `premortem.md` (F1…F6) |

Selos: `[EV]` verificado na fonte acessada com âncora · `[EV-mirror]` mesma origem republicada · `[NV]` não verificado/inacessível · `[INF]` inferência-síntese. Mirror nunca conta como 2ª fonte; independência declarada por claim quando relevante.

## Registro de claims (montado pelo orquestrador; só carregáveis verificados)

| ID | Afirmação | Selo/confiança | Quem verificou | Destino |
|---|---|---|---|---|
| CL-01 | Startup falha antes do Builder sem `RCLONE_CREDENTIAL_ROOT` válido; nenhuma UI é alcançável nesse estado (chicken-egg). | `[EV]` high | restricoes 1,4; prior-art F-I4; premortem F6; alternativas F1 | Carregável nos itens 1,4,9 da matriz |
| CL-02 | Constituição VII proíbe presentation ler `rclone.conf` direto; único read-back sancionado (`/config/listremotes`) devolve só nomes; `/config/get` devolve parâmetros em claro (restrito a probes com config temporária). | `[EV]` high | restricoes 9,10 | Carregável nos itens 5,6 |
| CL-03 | Elevação embutida (pacote via GUI/download-and-run) contraria 3 precedentes no-sudo + "never installs host packages"; seria desvio ADR 0007, não adição de UI. | `[EV]` high | restricoes 18,19; prior-art F-I1; premortem F1 | Carregável no item 3 |
| CL-04 | Remote CRUD já existe via `/config/*` com parâmetros opacos; criação atual é free-text `key=value`; não há maquinaria OAuth/authorize/provider-list no produto. | `[EV]` high (local); upstream `[NV]` | restricoes 5-8; prior-art F-I3 | Carregável nos itens 6,7 |
| CL-05 | 8/10 provedores têm backend nativo (Drive, OneDrive, Dropbox, iCloud `iclouddrive`, pCloud, Proton beta, Box, MEGA); IDrive (backup) e Sync.com não têm. Ausências: índice oficial + árvore `backend/` + fórum — **mesmo projeto, independência inter-projetos não demonstrada**. | `[EV]` high ausência-no-rclone; `[NV]` contornos (WebDAV/e2) | compatibilidade (tabela; independência declarada) | Carregável no item 8; responde NC-3 |
| CL-06 | Provedores OAuth (Drive/OneDrive/Dropbox/pCloud/Box) nunca são criáveis RC-only do zero: exigem browser (`rclone config`/`authorize` + token). Credencial (iCloud/Proton/MEGA) é headless com qualificadores fortes (2FA/token 30d, beta sem API, pré-login no browser). | `[EV]` high | compatibilidade 1-4,7,10,11 | Carregável nos itens 7,8 |
| CL-07 | Google `client_id` compartilhado do rclone "will stop working during 2026" — fluxo 1-clique sem client próprio tem prazo. | `[EV]` high | compatibilidade (Drive) | Carregável no item 7 |
| CL-08 | Instâncias independentes de usuário externo travando no setup manual nos canais acessados (GitHub 147 issues/436 comentários/0 discussions + docs locais, 2026-12-15): **0**. Operador-autorelato: 1 (não-independente). Volume/prevalência na população: `[NV]` **bloqueante**; exposição atual minúscula (17 downloads cumulativos, 2 stars — contagens `[EV]`, regime datado no eixo). | `[EV]` corpus; `[NV]` população | demanda D-01…D-16 | Carregável NC-1; teto de evidência no decide |
| CL-09 | Nenhum prior art consultado combina instalar/orientar rclone + subir rcd autenticado + credencial `0600` casada + criação guiada. Cada ferramenta cobre subconjunto estrito. | `[INF]` medium (ausência no conjunto consultado) | prior-art F-X1 | Item 6/contexto; não sustenta `strong` |
| CL-10 | Superfícies de risco F1–F6 (elevação, segredo, spawn, OAuth-token, parse de conf, janela pré-auth) são 100% novas: zero spawn/elevação/leitor de `rclone.conf` em código de produto hoje (grep `[EV]`). | `[EV]` high | premortem; restricoes 12,18 | Carregável na postura de risco |
| CL-11 | Custo da inação em suporte/abandono: nenhum número com fonte encontrado; só modos de falha documentados (sem env ⇒ sai; newline vira senha; permissão ⇒ recusa; daemon≠arquivo ⇒ auth falha). | `[NV]` volume; `[EV]` modos | alternativas F5,F7 | Carregável em Value vs inaction (mecanismo `[EV]`, volume `[NV]`) |
| CL-12 | **Rodada 2 — fórum**: busca legível no fórum rclone (`search.json`, 200 JSON `error=null`) retorna **vazio** para slug/autor/`VFS Observatory`; controles não-zero (`rclone-ui`=4 posts, `Proton Drive`=50) provam que o endpoint discrimina; rota HTML reproduz o shell de 189 B da rodada 1 (descartada como evidência). | `[EV]` high (zero-legível, escopo anônimo/indexado) | demanda-forum-web-r2 A1–A15 | Fecha a perna-fórum da NC-1; não mede população |
| CL-13 | **Rodada 2 — GitHub refresh/global**: snapshot Δ0 (147 issues owner, 437 comentários = +1 do owner, downloads 17, stars 2); buscas globais (issues/PRs/repos top-30 + `rclone/rclone` 21+14) resolvem em autorreferência do owner ou falsos-positivos por token (string exata ausente) — **0 novos** casos externos. | `[EV]` high (regime datado); `[NV]` população | demanda-github-r2 R2-01…R2-13 | Corrobora CL-08 no mesmo dia com rede mais larga |

Refutações que propagam: CL-05 refuta "lista inicial = 10 nativos" (item 8 vira REJECT como enunciado); CL-02 refuta auto-fill por parse direto (item 5); CL-01+CL-10 refutam "só adicionar um painel" (toda opção real inclui reestrutura de startup ou launcher externo).

## Users & Demand

- Corpus GitHub acessado em 2026-12-15 via `gh`/API: 147 issues (44 fechadas/103 abertas), **todas** do owner; 436 comentários (391 owner, 42 bots, **3** não-owner/não-bot, nenhum sobre setup); 0 discussions; labels `question`/`help wanted` = 0. Scan por `credential|first-run|newline|RCLONE_CREDENTIAL_ROOT|getting started|como instalo` = 0 nos títulos/corpos. — [source: demanda D-01,D-02,D-06,D-08] `[EV]` high, cited. Duas famílias (GitHub × docs locais) com **não-independência de autoria** declarada.
- "Onboarding/setup" aparece em backlog do owner de set/2025 (#58/#61/#62/#67/#83: onboarding de contribuidores/desenvolvedores, wizards pós-instalação como wishlist) — desejo declarado pré-alpha, não relato de falha. — [source: demanda D-03,D-04] `[EV]` existência; classificação `[INF]`.
- Única instância concreta: o próprio operador perguntou "Como eu instalo no Fedora KDE 44?" e se deparou com o procedimento manual — 1 autorrelato não-independente (proponente = perguntante); identidade de usuário-externo `[NV]`. — [source: demanda D-10; intake] `[EV]` registro.
- Evidência cronometrada SC-005 (mediana 56,5s, n=8, container CI) **não mede humanos**: o probe cria credencial e sobe o `rcd` por script — exclui o trabalho de terminal por construção. Não prova nem refuta dificuldade humana. — [source: demanda D-14] `[EV]` desenho do probe.
- Fórum rclone sobre este produto: retorno JS-shell de 189 bytes em 2026-12-15 ⇒ conteúdo `[NV]`, **não** zero provado. — [source: demanda D-15] `[NV]` low.
- Exposição: 17 downloads cumulativos de assets, 2 stars, linha 0.0.x datada de 2026-12-05…14 — sob esse regime, zero relatos externos é a observação esperada mesmo se o setup derrotar a maioria dos que tentam; e quem falha antes do primeiro launch não deixa rastro (sem telemetria/funil). — [source: demanda D-09, Evidence Against] contagens `[EV]`; leitura `[INF]`.
- Quem o status quo serve `[EV]`+`[INF]`: usuário confortável no terminal que já roda `rclone rcd`, tem `rclone.conf`, exporta env e lança do mesmo shell. Modos de falha documentados `[EV]`: lançar sem env (inclusive por ícone desktop, frequência `[NV]`), newline final em credencial criada em editor, arquivo legível por grupo/outros, divergência daemon×arquivo. — [source: alternativas F4,F5,F6]

## Prior Art

- **Interno — vocabulário já decidido**: `overlay-setup-ux` (go, 2026-12-07) adotou lista inline de primeiro run dispensável + Settings permanente, detecção multi-sinal da máquina, payload embarcado, instalação per-user sem sudo; **AVOID** para wizard obrigatório, **DEFER** para download-em-runtime sem manifesto assinado, **REJECT** para sudo/download não-assinado. Escopo lá: integrações opcionais de shell — transferência para bootstrap obrigatório é `[INF]`, não assentada. — [source: prior-art F-I1; demanda D-13] `[EV]` high (decide+shape = 1 decisão, não 2 primárias).
- **Interno — já embarcado**: `OverlaySetup` (painel inline, "Pular" em `localStorage` ADR 0006, per-integration install/remove) prova o padrão detect-list-toggle-skip; RemoteManager (specs 005/006) já cria/atualiza/remove/monta remotes via RC **depois** que o daemon está de pé, em formulário free-text sem catálogo/OAuth/auto-fill. — [source: prior-art F-I2,F-I3; restricoes 5,6] `[EV]` high.
- **Interno — instaladores**: `platform-installers` entregou `.deb`+`.rpm` deste app (go estreito) e registrou demanda externa como não observada (142 issues, 0 autores não-operador à época) — instalar *este* app ≠ provisionar o *rclone*. — [source: prior-art F-I5] `[EV]`.
- **Externo**: instalação upstream exige sudo/script/binário manual (`rclone.org/install`); `rclone gui` ≥1.74 embutido sobe RC+web GUI `localhost` com credenciais auto-geradas (URL com user/pass — postura distinta da deste repo) mas pressupõe o binário; criação canônica segue `rclone config` interativo. — [source: prior-art F-E1,F-E2,F-E3] `[EV]` (mesmo publisher — não-independente entre si).
- **Externo — GUIs de terceiros**: RcloneBrowser 1.8.0 (upstream estagnado) venceu assumindo config existente (downloads de release registrados no mirror interno: AppImage 439.104 — transferência `[INF]`); RcloneBrowserNG ainda exige build da fonte; RcloneView embute lifecycle de rclone + import de config atrás de PLUS com restart obrigatório; `rclone-ui` oficial existe mas provisioning de first-run = `[NV]` nas fontes consultadas; Rclone Manager afirma baixar rclone se faltar (integridade `[NV]`, fonte única); "Mounty" é colisão de nome (NTFS macOS). — [source: prior-art F-E4…F-E9; alternativas F13…F16] `[EV]`/`[NV]` por item.
- Síntese limitada: nenhum prior art consultado combina os 4 elementos (instalar/orientar + rcd autenticado + credencial `0600` casada + criação guiada) — `[INF]` medium sobre o conjunto consultado, nunca prova de ausência global.

## Market & Context

- Alternativa que os usuários têm hoje: procedimento upstream completo e mantido (`rclone config`, `config create --non-interactive` "for use by applications…", script de instalação, `rclone gui` bundled) — cobre remotes/OAuth no terminal/browser, mas **não** o par daemon+credencial deste app, que continua manual. — [source: alternativas F8,F9,F10] `[EV-mirror]` high.
- Custo de não fazer (neste assess): permanecem os modos de falha F5 documentados a cada first-run manual; nenhum custo quantificado em suporte/abandono existe na evidência — quem desiste antes do launch é invisível nos canais acessados. — [source: alternativas F5,F7; demanda Evidence Against] modos `[EV]`, volume `[NV]`.
- Contexto temporal que corta os dois lados: exposição do produto tem dias de linha alpha pública (17 downloads) — a ausência de demanda observada é fraca como refutação e a presença de desejo do operador+#61/#67 é fraca como confirmação. Nenhum ranking/mercado dos "top 10" da fonte foi verificado (claims `[NV]` do intake, não-carregáveis).

## Data & Constraints

- **Startup**: `main.rs:38-47` exige `RCLONE_CREDENTIAL_ROOT` + material `usuario:senha` sem trim antes do `tauri::Builder` (`main.rs:107-134`); loopback-only reforçado no adapter (`http_client.rs:176-180`). Qualquer UI de setup exige reestrutura para estado pré-flight separado ou launcher externo `[INF]` derivado do fluxo. — [source: restricoes 1-4] `[EV]` high.
- **Segredo/constituição**: VII — operacional só em rclone config/RC/cache; presentation não lê config direto; segredos `0o600` via `CredentialRef`, compare constante, `Debug` só chaves, erros fixos sem segredo; RC ≡ shell. Writer `0o600` atômico existe em lib (`secure_file.rs`) mas **não-fiado** no app para credenciais (ADR 0008). `localStorage` só admite dismiss de overlay (ADR 0006) — não credencial/estado operacional. — [source: restricoes 9-13,18] `[EV]` high.
- **Design System**: tokens `--ds-*` only, sem preflight, Svelte 5 runes obrigatório; `cn()`/shadcn-svelte **não-fiados** (dívida ADR 0007-4) — código vence prosa da constituição. — [source: restricoes 14-16] `[EV]` high.
- **Formatos**: só `.deb`+`.rpm` x86_64/amd64 publicados, gate por formato; outras distros/arqs = build da fonte. — [source: restricoes 17] `[EV]` high.
- **Compatibilidade (resumo; tabela completa em sources/compatibilidade-nuvens.md)**: 8/10 com backend nativo hoje; OAuth-browser obrigatório p/ 5 (tokens via `authorize`, redirect local `127.0.0.1:53682` no padrão rclone); credencial sem OAuth p/ iCloud (senha regular+2FA, token 30d, ADP condicional), Proton (beta Tier 4, sem API publicada) e MEGA (pré-login browser obrigatório); qualificadores: Google `client_id` compartilhado aposenta em 2026, Box app própria/JWT, pCloud hostname EU. — [source: compatibilidade findings 1-11] `[EV]` high p/ existência/fluxo; certificado de ausência com não-independência declarada.
- **Premortem (ranking por raio)**: F1 elevação/download-and-run como root · F2 duplicação/vazamento da senha RC (WebView/store/telemetria são superfícies novas) · F3 `rcd` órfão/porta/senha em `/proc/<pid>/environ` · F4 token OAuth na UI imitando phishing + escopos não verificados · F5 parser de `rclone.conf` fora da postura PathValidator (obscured ≠ seguro) · F6 janela pré-auth enfraquecendo o fail-closed que habilita F1–F3. Cada modo carrega cláusula "se falso, cai X". — [source: premortem F1…F6] `[EV]` âncoras atuais; desenho futuro `[NV]`/`[INF]`.

## Evidence Against the Idea

- **Demanda externa observada = 0** nos canais acessados, com exposição minúscula/recente — o zero não prova satisfação (sem funil, quem falha some) nem prova dor (sem população). NC-1 bloqueante por desenho do corpus, não por busca insuficiente. — [source: demanda D-16, Evidence Against]
- **A forma literal esbarra em norma vinculante**: auto-fill por parse direto viola VII (CL-02); elevação/download viola precedente no-sudo/anti-download (CL-03); wizard dentro do app atual é inalcançável sem reestrutura de startup (CL-01) que, mal desenhada, é o F6.
- **OAuth não é RC-only do zero** (CL-06): prometer "configure suas nuvens dentro do app, sem browser" é falso para os 5 provedores OAuth; + CL-07 (Google client_id 2026) adiciona escopo que a lista da fonte não via.
- **A lista "10 compatíveis" é factualmente errada como enunciada** (CL-05): IDrive e Sync.com sem backend nativo hoje; incluí-los de verdade = escrever backend (fora de appetite) ou provar contorno `[NV]`.
- **O pós-daemon já está coberto duas vezes**: RemoteManager deste app + `rclone gui`/`config` upstream (F-E2, alternativas A3/A4). O resíduo genuíno é estreito: detecção + bootstrap do par daemon/credencial — e é exatamente a parte mais arriscada (F2/F3/F6).
- **Prior art vizinha bem-sucedida sem setup nenhum** (RcloneBrowser assumindo config) sugere que parte da população-alvo já tem rclone configurado — para esses, o valor marginal do wizard é só reuso de nomes via RC, que já existe. Transferência `[INF]`, população `[NV]`.

## Gaps & Open Questions

- **NC-1** (demanda/volume): destino `demanda-observada` — respondida no corpus acessado (0 externos; 1 operador) e volume populacional segue **`[NV]`** (rodada 2: perna-fórum fechada como zero-legível CL-12 e refresh/global Δ0 CL-13; população continua não medida por falta de exposição/funil, não por falta de busca). Para mover: sinal externo independente novo, leg humana do SC-005, ou funil mínimo downloads→installs→launch. Nenhum número de demanda pode entrar em síntese/veredito — e, para a fatia estreita do decide, o volume é declarado **não-portante** (benefício determinístico por usuário, precedente `platform-installers` F-I5), permanecendo portante só para os itens DEFER/bootstrap.
- **NC-2** (alvo de plataforma/elevação): destino `restricoes-locais` — **respondida nas restrições** `[EV]` high: deb+rpm com orientação externa é a única opção já consistente; elevação embutida é proibida por precedente (exigiria ADR 0007). Metade-demanda ("qual família os usuários reais atingem primeiro") segue `[NV]` sob NC-1.
- **NC-3** (lista dos 10): destino `compatibilidade-nuvens` — **respondida** `[EV]`: 8/10 nativos hoje (iCloud incluído via `iclouddrive`), IDrive/Sync.com fora; qualificadores por provedor na tabela do eixo. Lista inicial honesta = 8 com ressalvas, não 10.
- `[NV]` Upstream: viabilidade de dirigir `config/oauthstatus`/`authorize` via RC a partir do app; ownership do daemon (filho vs `systemd --user` vs nunca spawnar) e semântica de órfão; escopos OAuth por provedor; estado atual dos contornos IDriveSync/WebDAV e IDrive-e2/S3; comportamento GUI real de qualquer estado pré-flight (registro `[NV]` de longa data do repo).
- `[NV]` Custo de construção de qualquer fatia (nenhum spike lido; A1 não prototipado) — appetite no shape será budget, não estimate.

## Rodada 2 — revisit research da NC-1 (2026-12-15, disparo do operador)

Rodadas executadas a pedido do operador ("quantas forem necessárias para decidir"), sem repetir a rodada 1:

- `sources/demanda-forum-web-r2.md`: fórum rclone via Discourse `search.json` legível (não a rota HTML/shell). Alvo exato/autor/`VFS Observatory` = **0 posts** `[EV]` com `error=null`; controles `rclone-ui` (4) e `Proton Drive` (50) provam discriminação do endpoint; variante espaçada retorna 22 posts genéricos sem as strings exatas do produto. Websearch pelo nome exato só achou a própria release no GitHub e GUIs alheias. **Perna-fórum da NC-1 fechada como zero-legível** (escopo: conteúdo anônimo/indexado).
- `sources/demanda-github-r2.md`: refresh com regime datado — issues 147 Δ0 (todos do owner), comentários 437 (+1 do owner; não-owner/não-bot seguem 3, nenhum de setup), downloads 17 Δ0, stars 2 Δ0; buscas globais issues/PRs/repos (top-30) + escopo `rclone/rclone` (21+14) classificadas: autorreferências do owner (incl. `rclone/rclone` #8779, 2025-08-27) ou falsos-positivos por token com a string exata **ausente** em todos os corpos conferidos. **0 novos** casos externos.

Destino revisado da NC-1: corpus acessível completo nos três canais (GitHub próprio + global, fórum indexado, docs locais) = 0 instâncias externas independentes `[EV]` escopado; **volume/prevalência populacional permanece `[NV]` estrutural** (exposição de 17 downloads em dias de alpha, sem funil — mais rodadas de busca não fabricam população). A portância muda por fatia, não por desejo: para o wizard completo/bootstrap (itens 4/7/11) o volume segue portante e vira gatilho de DEFER; para a fatia mínima de diagnóstico (item 1/2), o benefício é determinístico por usuário (launch sem pré-condições hoje morre sem diagnóstico `[EV]` CL-01; o operador-usuário é instância real D-10 `[EV]`) e o precedente interno `platform-installers` (F-I5 `[EV]`) sustenta que demanda externa `[NV]` não carrega fatia estreita cujo benefício é correção observada, não volume projetado. As disposições provisórias abaixo permanecem como registro da rodada 1; o veredito revisado vive no `decision.md` rodada 2.

## Disposição provisória por item (formato do decide; veredito é do decide, não desta síntese)

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Detecção read-only + checklist inline dispensável (binário/daemon/env/credencial) | ADAPT | M | M | B | A | Padrão já decidido no overlay-setup-ux; exige pré-flight separado (CL-01) e demanda é `[NV]` (CL-08) |
| 2. Orientar instalação do rclone (comando exato externo, deb+rpm) | ADAPT | A | A | B | A | Postura vigente e única consistente com precedente no-sudo (CL-03) |
| 3. Instalar com elevação embutida (dnf/apt/pkexec/download-and-run) | REJECT | B | B | M | B | F1: root a partir do clique menos cauteloso; 3 precedentes contrários (CL-03) |
| 4. Bootstrap gerando credencial `0600` + spawn/supervisão do `rcd` pelo app | DEFER | B | B | M | B | F2/F3/F6 sem modelo de ownership; escritor existe em lib mas não-fiado (ADR 0008) |
| 5. Auto-fill por parse direto de `rclone.conf` na UI | REJECT | B | M | M | B | Viola constituição VII como escrita (CL-02); F5 |
| 6. Reuso do existente via RC (nomes de remotes + RemoteManager atual) | ADOPT | A | A | M | A | Já embarcado (005/006); cobre quem já tem config (CL-04) |
| 7. Criação guiada com OAuth via `authorize`/browser por provedor | DEFER | M | B | M | M | Nunca RC-only do zero (CL-06); Google client_id 2026 (CL-07); upstream `[NV]` |
| 8. Catálogo inicial = os 10 nomeados como "compatíveis" | REJECT | B | B | B | M | 8/10 nativos hoje; IDrive/Sync.com sem backend (CL-05) — enunciado, não a lista corrigida de 8 |
| 9. Wizard obrigatório bloqueante de first-run | AVOID | M | M | B | B | Precedente AVOID interno (transferência `[INF]` p/ bootstrap obrigatório) |
| 10. Persistir estado do setup em `localStorage`/store escondido novo | REJECT | B | A | B | B | ADR 0006/0008: exceções não cobrem credencial/operacional |
| 11. Download do binário rclone em runtime pela UI | DEFER | B | B | B | B | Precedente DEFER sem manifesto assinado; integridade externa `[NV]` |

## Sources

- `sources/demanda-observada.md` (GitHub `github.com` via `gh` API 2026-12-15, policy: confirmed-by-operator; fórum `forum.rclone.org` idem, conteúdo `[NV]`; arquivos locais do repo)
- `sources/prior-art.md` (arquivos locais; `rclone.org`, `github.com`, `rcloneview.com`, `rcloneui.com`, `mounty.app` — confirmed-by-operator)
- `sources/restricoes-locais.md` (código/docs locais com `arquivo:linha`; sem fetch externo — upstream `[NV]` declarado)
- `sources/compatibilidade-nuvens.md` (`rclone.org` docs por backend + `forum.rclone.org` + `api.github.com` árvore de backends — confirmed-by-operator; independência das ausências declarada no eixo)
- `sources/alternativas-e-inacao.md` (arquivos locais + `rclone.org` commands/install/gui e GUIs de terceiros indexados 2026-12-15 — confirmed-by-operator)
- `sources/premortem.md` (código local + docs oficiais rclone install/authorize/rcd/drive acessados 2026-12-15 — confirmed-by-operator)
- `.specify/assessments/first-run-setup-ui/intake.md` (voz `fonte`: lista Zapier/PCMag/Tom's Guide/01net — ranking/free-tiers `[NV]`, não-carregáveis, não re-verificados)
- `sources/demanda-forum-web-r2.md` (rodada 2: `forum.rclone.org/search.json` legível + controles + websearch, 2026-12-15 — confirmed-by-operator)
- `sources/demanda-github-r2.md` (rodada 2: refresh `gh` + buscas globais/escopo `rclone/rclone`, 2026-12-15 — confirmed-by-operator)
