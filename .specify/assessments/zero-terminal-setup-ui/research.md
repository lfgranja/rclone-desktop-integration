# Idea Research: ZERO terminal na instalação/configuração do rcloneDI

- **Slug**: zero-terminal-setup-ui
- **Created**: 2026-12-15
- **Evidence confidence (overall)**: medium — mecanismos e restrições `[EV]`/high com primárias oficiais e código lido; demanda populacional `[NV]` estrutural e viabilidade de ownership/spikes `[NV]` até prova executada

## Pergunta decisória e critério de parada

Que evidência separa `go` de `kill`/`needs-clarification` para zero-terminal total (instalar o binário, subir o daemon autenticado, gravar a credencial, preencher a partir do que o usuário já tem, configurar remotes) dentro de constituição VII, regras de segredo e startup fail-closed? Parada: saturação nos 6 eixos (nenhuma fonte nova mudaria a disposição dos itens) + manifesto de perdas nos `[NV]` nomeados.

## Camada por eixo

| Eixo | Pergunta | Responsável | Destino de NC | Fonte |
|---|---|---|---|---|
| `restricoes-locais` | O que código/constituição permitem/proíbem (elevação, bundle, autofill, escrita de credencial)? | subagente | **NC-1, NC-3** | `sources/restricoes-locais.md` |
| `premortem` | Se falhou mal, quais modos (ownership NC-2, credencial, OAuth, supply-chain)? | subagente (adversarial: credencial+rede+execução) | **NC-2** | `sources/premortem.md` |
| `oauth-guiado` | Existe caminho zero-terminal por classe de provedor no rclone hoje? | subagente | — | `sources/oauth-guiado.md` |
| `prior-art` | Modelos reais de provisão/lifecycle (sidecar, compile-in, download-if-missing)? | subagente | — | `sources/prior-art.md` |
| `demanda-observada` | Há instância observada nova de luta com terminal, além do operador? | subagente | demanda (sem NC própria) | `sources/demanda-observada.md` |
| `alternativas-e-inacao` | Quantos toques de terminal restam por alternativa (incl. shipped)? | subagente | reforça NC-1/NC-2 | `sources/alternativas-e-inacao.md` |

Selos: `[EV]` fonte acessada com âncora · `[EV-mirror]` mesma origem · `[NV]` não verificado · `[INF]` síntese. Independência declarada por claim (docs rclone = um publisher; corpus GitHub = uma plataforma).

## Registro de claims carregáveis

| ID | Afirmação | Selo | Destino |
|---|---|---|---|
| CL-Z01 | Shipped (spec 009) é read-only por construção: handler pré-flight com 1 comando, sem cliente/broker; painel mostra `sudo dnf/apt install rclone` e textos de terminal, e declara "o app não instala nada nem escreve credenciais por você" | `[EV]` high | Baseline; itens 1–9 |
| CL-Z02 | Elevação embutida colide com precedente triplo no-sudo + emissor de host packages + gate ADR 0007 para qualquer comportamento externo novo; zero spawn em código de produto hoje | `[EV]` high | Itens 3, 6 |
| CL-Z03 | Embutir o binário hoje não tem configuração (`externalBin` ausente, só `overlay-payload/*`), mecanismo de atribuição MIT ausente, contrato sinalizado por env manual (default Fork) sem probe de versão — mismatch = status Unavailable total | `[EV]`/`[NV]` | Item 4 DEFER |
| CL-Z04 | Autofill lícito hoje: nomes via `/config/listremotes` (porta existente, shipped) + códigos de presença do pré-flight; parâmetros/valores não têm porta segura — `/config/get` devolve claro e está restrito a probes com config temporária; parse de `rclone.conf` na presentation viola VII como escrito | `[EV]` high | Itens 7, 8 |
| CL-Z05 | Credencial: escritor atômico `0600` existe em lib mas **não-fiado** e sem no-clobber (rename incondicional); raiz constitucional `.tokens/` diverge da raiz shipped `RCLONE_CREDENTIAL_ROOT`; env de fixes não é observável por recheck (processo ≠ terminal) | `[EV]` high | Itens 1, 12 |
| CL-Z06 | Ownership do daemon é a decisão de maior variância: filho da GUI herda órfão/porta/segredo-em-env do padrão de teste; `systemd --user` tem socket-activation documentada no rcd (singleton da porta pelo socket unit) mas o serviço sobrevive à janela por desenho; externo (status quo) limita o raio ao daemon do usuário | `[EV]`/`[EV-ext]`/`[NV]` | Item 5 (spike-gate) |
| CL-Z07 | Superfície pré-auth com comandos privilegiados é o modo que habilita os demais (qualquer script no contexto da janela invoca spawn/write/authorize) — desenho shipped separa por handler de comando único; manter a separação é condição de qualquer comando novo | `[EV]`/`[INF]` | Condições do go |
| CL-Z08 | OAuth local zero-terminal existe no rclone: wizard `config/create` assíncrono (`nonInteractive`+`continue`→`*oauth-do`) sobe webserver em `127.0.0.1:53682`, redirect devolve o código, token persiste no config do rclone — sem colar nada; browser abre pelo daemon ou via URL (`authUrl`/`oauthstatus`) | `[EV]` high | Item 9 |
| CL-Z09 | O cliente RC atual **não** dirige esse wizard (timeout 5 s síncrono, sem `opt`/continue/state); abrir browser do app exige plugin opener + capability nova (bloqueado por padrão no Tauri); porta fixa 53682 pode ser squatted/bloqueada por firewall (fallback manual documentado) | `[EV]` high | Itens 9, 10 |
| CL-Z10 | Provedores de credencial (iCloud/Proton/MEGA) são formulário-only com pré-condições: iCloud senha regular+2FA e reauth 30 dias (ADP condicional), Proton beta sem API publicada, MEGA exige pré-login no browser para gerar chaves | `[EV]` high | Item 9 (escopo por provedor) |
| CL-Z11 | Prior art shipped prova os mecanismos: download-if-missing per-user sem elevação com spawn de `rcd` e credenciais via env (Rclone Manager — canal latest **não-pinado** + SHA256 same-origin); sidecar `externalBin` do Tauri existe e é capability-gated; compile-in via biblioteca Go (rclone-ui, release-coupled); bundle+self-update (RcloneView, integridade `[NV]`). Nenhum combina binário provisionado + spawn autenticado + arquivo `0600` + pré-flight fail-closed | `[EV]`/`[INF]` | Itens 2, 4, 6 |
| CL-Z12 | Demanda observada externa = **0** em todos os canais acessados (155 issues todas do owner; 460 comentários, mesmos 3 não-owner/não-bot de sempre; fórum exact-slug 0 com controles; downloads 17 inalterados, `v0.0.10-alpha` em 0 ~9 min pós-publish); 1 instância do operador (não-independente). Volume/prevalência `[NV]` estrutural | `[EV]` corpus / `[NV]` população | Value (não-portante p/ fatia imposta) |
| CL-Z13 | Contagem honesta de toques de terminal do shipped: **≥4** (instalar app, instalar rclone, subir rcd, env+arquivo+relaunch); remotes pós-daemon = 0. Alternativas B/C/D zeram subconjuntos com custos nomeados (tamanho 107 MB/28,7 MB zip, PIN de versão, persistência de unit/segredo, elevação polkit) | `[EV]`/`[EV-mirror]` | Value vs inação |

## Users & Demand

- Corpus refrescado em 2026-12-16: 155 issues (todas do owner), 460 comentários (mesmos 3 não-owner/não-bot de sempre, nenhum sobre setup), 0 discussions, PRs exaustivos 451 (450 owner + 1 bot), fórum exact-slug 0 posts com controles não-zero, downloads 17 inalterados. — [source: demanda-observada ZD-01…ZD-12] `[EV]` escopado.
- A única instância observada é o operador (perguntou como instalar no Fedora KDE 44, recebeu o procedimento manual, impôs zero-terminal) — não-independente, mas real e agora também **porteiro estratégico** (imposição SWE declarada no intake). — [source: demanda ZD-08]
- O mecanismo de fricção é determinístico `[EV]`: ≥4 tarefas de terminal por first-run completo no shipped (alternativas A), cada uma com modos de falha documentados desde o assess anterior. Volume de quem abandona: `[NV]` (sem funil; quem desiste antes do launch não deixa rastro).

## Prior Art

- Baselines do assess anterior permanecem válidas (rclone gui embutido ≥1.74 pressupõe binário; RcloneBrowser assume config; webgui histórico com download sem assinatura foi o anti-padrão que gerou o DEFER de runtime).
- Delta desta rodada: (D1) rclone-ui **compila o rclone como biblioteca Go** (Wails, não Tauri sidecar) — zera provisão, acopla releases; (D2) mecanismo `externalBin`/sidecar do Tauri existe, capability-gated, ausente neste repo; (D3) RcloneView embute binário + self-update in-app (integridade `[NV]`); (D4/D5) Rclone Manager baixa se faltar (canal latest não-pinado, SHA256 same-origin), spawna `rcd` com credenciais **via env** e `--rc-allow-origin=*` — o análogo shipped mais próximo, com contrato de segredo distinto do nosso (arquivo `0600`); (D6) BrowserNG latest é Windows-only, original documenta co-location pelo usuário. — [source: prior-art D1–D6, D-X1]

## Market & Context

- Alternativas reais de caminho (contagem de toques em `alternativas-e-inacao`): A shipped (≥4 toques, superfície zero), B sidecar embutido (0 se credencial+spawn existirem; pacote ~107 MB descompactado/28,7 MB zip de outra família, versão congelada por release do app), C daemon via `systemd --user` gravado pela GUI (0 p/ daemon/credencial; binário continua 1+ toque), D elevação GUI p/ instalar (0 terminal, mas diálogo polkit/loja; precedente REJECT), E adotar GUI existente (não resolve daemon+credencial *deste* app; `rclone gui` mantém 1 terminal aberto).
- Custo da inação: fricção determinística por first-run (CL-Z13), sem número de abandono observável `[NV]`. Nenhuma fonte nova de volume foi localizada em nenhum eixo.

## Data & Constraints

- Constituição VII (sem leitura de config/RC pela presentation; operacional só no rclone) + segredo `0o600`/`.tokens` divergente da raiz shipped + ADR 0008 (store não-fiado) — CL-Z04/CL-Z05.
- ADR 0007: qualquer comportamento externo novo (elevação, download, binário embutido) exige emenda com necessidade datada + gatilho de revisão — precedente no-sudo é de escopo per-user (extensões), não transfere suficiência para binário de sistema (CL-Z02; `restricoes` §1.2).
- Contrato fork/upstream por env manual sem probe de versão: binário embutido/divergente pode zerar o status (fail-closed `Unavailable`) — CL-Z03; qual shape um binário upstream emite hoje é `[NV]`.
- OAuth: peças RC do wizard existem (`config/create` com `opt`, `oauthstatus/stop`), o cliente atual é síncrono com timeout de 5 s e não as dirige; opener do Tauri é plugin novo com capability nova; redirect fixo em `:53682` (squatting/firewall); token persiste no `rclone.conf` com refresh do daemon — CL-Z08/CL-Z09.
- Premortem ordenado: F6 superfície pré-auth privilegiada > F2 credencial (divergência/overwrite) > F3 ownership (3 modelos, raios distintos) > F4 OAuth (phishing/squatting/trânsito) > F1 binário (supply-chain/skew) > F5 elevação condicional a NC-1 entrar no escopo. Cada item não-verificável carrega cláusula “se falso, cai X” na fonte.

## Evidence Against the Idea

- **Demanda externa = 0** em todos os canais, com exposição minúscula (17 downloads): o zero não prova satisfação nem dor — prova só ausência de canal populado. A imposição do operador é o que carrega a fatia, não volume projetado.
- **Elevação embutida** e **download não-pinado** têm precedentes REJECT explícitos neste repo (overlay decide; anti-padrão do webgui histórico) — zero-terminal via esses caminhos nasce contraindicado.
- **Binário embutido** congela versão (cadência upstream ~trimestral), infla o pacote ~29× antes de compressão, não tem mecanismo de atribuição MIT no bundle e pode quebrar o contrato (fork default vs shape upstream `[NV]`).
- **Auto-fill de parâmetros/valores** não tem caminho lícito hoje: sem porta segura, `/config/get` com warning de claro restrito a temp config, e parse de arquivo viola VII como escrito.
- **Spawn de daemon** é a única peça sem precedente shipped no produto (só teste ignorado): órfão após crash, disputa de porta com daemon manual do usuário, segredo em `/proc/<pid>/environ` no padrão do teste, e split-brain de `--config`.
- **OAuth via wizard** exige plumbing assíncrono novo (timeout de 5 s é incompatível com o passo bloqueante), permissão nova de abertura de browser e tratamento de porta ocupada/firewall — é a perna mais cara do pedido.

## Gaps & Open Questions

- **NC-1** (inclui instalar o binário?): destino `restricoes-locais` — restrições por caminho respondidas com fonte (elevação = precedente REJECT + gate ADR; bundle = sem config/licença + skew; download per-user = sem precedente no repo, gatilho de decisão). A escolha de escopo foi **respondida pelo operador nesta retomada** (imposição: instalação dentro do zero-terminal); restam `[NV]` de aceitação por caminho eleito no spread.
- **NC-2** (ownership): destino `premortem` — modelos e raios respondidos com fontes (`systemd --user` com socket-activation documentada `[EV-ext]`; filho da GUI com falhas herdadas do padrão de teste; externo = status quo). A escolha final é **condição-gate do go** (spike executado antes de codificar): crash sem órfão, porta ocupada por daemon manual, parada ao fechar, singleton recusado com erro nomeado.
- **NC-3** (autofill): destino `restricoes-locais` — fronteira respondida com fonte (nomes+presença já shipped; parâmetros sem porta segura). Aceitação do names+presence como “auxiliando a preencher” permanece `[NV]` de produto — coberta pela preferência declarada do operador (“de preferência auxiliando”), não por evidência de usuário.
- `[NV]` Espike-pendentes: dualidade de raiz da credencial (`.tokens/` vs raiz shipped) e no-clobber; segredo do daemon sem env/argv (ex.: `--rc-htpasswd` com rotação/permissões não verificadas); lock/singleton nativo do binário; escopos OAuth por provedor; comportamento de dois binários sobre um `rclone.conf`.
- `[NV]` Demanda populacional (volume/prevalência) — estrutural, não-carregante para a fatia imposta.

## Disposição provisória por item (formato do decide)

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Gerar credencial RC `0600` no-clobber só no Rust | ADAPT | M | M | M | A | Escritor atômico existe em lib; falta no-clobber + raiz única decidida (CL-Z05) |
| 2. Binário por download pinado+verificado per-user (sem elevação) | ADAPT | M | M | M | A | Mecanismo shipped análogo (D4/D5) com pin+checksum próprios, sem canal latest (CL-Z11) |
| 3. Elevação GUI (pkexec/polkit/loja) p/ instalar rclone de distro | DEFER | M | B | M | M | Gatilho: download pinado rejeitado/indisponível ou emenda ADR 0007 própria (CL-Z02) |
| 4. Binário embutido (sidecar `externalBin`) | DEFER | B | M | B | M | Gatilho: demanda offline/air-gap ou orçamento de tamanho aprovado + skew de contrato resolvido (CL-Z03) |
| 5. Ownership do daemon decidido por spike-gate (systemd --user preferido p/ teste) | ADAPT | M | B | M | A | Modelos com evidência pronta; escolha exige prova executada de órfão/porta/parada (CL-Z06) |
| 6. Filho da GUI com segredo via env | REJECT | B | B | B | B | `risco/governança` — segredo visível em `/proc/<pid>/environ` + órfão no crash, padrão só de teste (CL-Z06) |
| 7. Autofill nomes+presença via RC/pré-flight | ADOPT | A | A | M | A | Já shipped ponta a ponta nos dois modos (CL-Z04) |
| 8. Autofill de parâmetros/valores (dump ou parse de `rclone.conf`) | REJECT | B | M | M | B | `risco/governança` — VII como escrita; `/config/get` claro restrito a temp (CL-Z04) |
| 9. Wizard OAuth assíncrono via RC (browser 53682 sem colar) | ADAPT | M | M | M | A | Peças existem no rclone (CL-Z08); exige plumbing novo no cliente (timeout/opt) (CL-Z09) |
| 10. Colar token como caminho primário de OAuth | AVOID | M | M | B | B | Treina phishing; fallback só quando 53682 bloqueado, com aviso (CL-Z09) |
| 11. Wizard obrigatório bloqueante até tudo pronto | AVOID | M | M | B | B | Precedente AVOID interno; diagnóstico já é a superfície, não portão |
| 12. Segredo em `localStorage`/store novo | REJECT | B | A | B | B | ADR 0006/0008 não cobrem credencial/estado operacional |

## Sources

- `sources/restricoes-locais.md` (código/docs locais com `arquivo:linha` no head `753a3d3` da sessão anterior)
- `sources/premortem.md` (código local + docs oficiais rclone rcd/authorize/remote_setup/install acessadas na sessão anterior)
- `sources/oauth-guiado.md` (docs oficiais por backend + RC + código-fonte público do rclone)
- `sources/prior-art.md` (delta D1–D6 sobre o baseline do assess anterior; GitHub API/docs de cada produto)
- `sources/demanda-observada.md` (GitHub via `gh` + fórum `search.json`, acessado 2026-12-16 na sessão anterior)
- `sources/alternativas-e-inacao.md` (repo local + docs públicas indexadas; baseline A0–A6 do assess anterior)
- Assess anterior: `.specify/assessments/first-run-setup-ui/` (research/decision rodada 2 — Option A shipped, itens 3/4/5/7/11 com disposições herdadas e reavaliadas aqui)
