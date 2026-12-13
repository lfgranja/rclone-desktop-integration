# Research — Instaladores por plataforma / release multi-formato

- **Slug**: platform-installers
- **Evidence confidence (overall): medium** — capacidade/viabilidade repousam em primárias oficiais `[EV]` e evidência executada no repo (ciclos 148–151); demanda externa por este app é `[NV]`/`[INF]` (ver Users & Demand) e não sustenta nenhuma disposição sozinha.
- **Pergunta decisória**: que evidência separa `go` de `kill`/`needs-clarification` para gerar instaladores por plataforma (deb+rpm, exe, dmg, apk) numa release, incluindo um `.rpm` que rode em Fedora 44 (Qt 6.11) e 45 (Qt 6.12)? Critério de parada: saturação decisória por eixo (≤6 eixos) ou teto de NC do intake.

## Camada por eixo (pergunta · responsável · destino das NCs)

| Eixo (`sources/`) | Pergunta decisória | Responsável | Destino das NCs |
|---|---|---|---|
| `demanda-observada` | Existe comportamento observável (não desejo declarado) separável do desejo do operador? | subagente genérico declarado | NC-1/NC-3: demanda externa `[NV]` — não carrega o veredito estreito (ver Gaps) |
| `prior-art` | Qual é o prior art Tauri v2 de release multi-formato e o que "universal" significa por plataforma? | subagente genérico declarado | NC-3: NSIS vs MSI ambos suportados; universal macOS = 2 targets Rust (oficial usa matrix por arch) |
| `alternativas-e-inacao` | Quais alternativas reais (incl. não fazer) e seus custos separados? | subagente genérico declarado | NC-1: rollout incremental por formato é a alternativa de menor custo viável |
| `restricoes-locais` | O que as restrições verificadas deste repo permitem/proíbem? | subagente genérico declarado | NC-2: piso Qt respondido como estratégia (base mais antiga suportada; matriz F44/F45 `[EV]`) |
| `premortem` | Se a matrix for construída e decepcionar, quais modos de falha concretos, com sinal precoce e mitigação existente? | subagente genérico declarado | Riscos nomeados não-carregantes para a fatia estreita; condicionantes para exe/dmg/apk |

Selos: `[EV]` primária acessada · `[EV-mirror]` republicação da mesma origem · `[MT]` tradução automática · `[NV]` não verificado · `[INF]` inferência de síntese. Mirror/`[MT]` nunca contam como 2ª fonte.

## Users & Demand

- **Demanda externa por este app: não observada.** 142 issues, **0 de autores não-operadores**; 7 downloads somados de `.deb` em 3 releases (2 stars/0 forks) `[EV]` — `sources/demanda-observada.md` F1–F2. Nenhum pedido de terceiro por rpm/exe/dmg/apk no índice público em 2026-12-13 `[EV]` para a busca; ausência em canais não públicos `[NV]`.
- **Comportamento de ecossistema, transferência `[INF]`:** GUI rclone comparável (RcloneBrowser 1.8.0) soma AppImage 439k, `.exe` ~120k, `.dmg` 22,6k downloads `[EV]`; no rclone oficial, `.rpm` amd64 é ~0,7–1,8% do volume do `.deb` por release `[EV]` — canal real, porém residual. Demandas deste app seguem `[NV]` (sem telemetria por desenho; `download_count` não distingue operador/bot).
- **Fricção observável é de laboratório do operador:** artefato atual (plugin fedora:45) não carrega em Qt 6.11 (F44) — `[EV]` ciclo 149; sem relato externo correspondente `[NV]`.

## Prior Art

- **Targets do bundler Tauri v2:** `deb, rpm, appimage, pacman, nsis, msi, app, dmg | "all"` (default `"all"`); MSI só construível no Windows (WiX), NSIS é a alternativa `-setup.exe`; DMG encapsula o `.app` e se constrói num Mac `[EV]` — `sources/prior-art.md` F1–F3.
- **"Universal" por plataforma:** macOS `universal-apple-darwin` exige os dois targets Rust instalados, mas o pipeline oficial exemplificado usa **duas entradas de matrix por arch** `[EV]`; Linux não tem target universal — deb+rpm+AppImage saem de um mesmo build Linux, com a **base mais antiga suportada** como piso de glibc/WebKitGTK 4.1 `[EV]`; Android `tauri android build` gera APK/AAB (multi-ABI via split do Gradle) `[EV]`.
- **CI:** o padrão oficial é matrix `{platform, args}` com `fail-fast: false` e gating por outputs→artifacts `[EV]`; o `release.yml` local é job único `ubuntu-latest` com gate por presença de `.deb` `[EV]` (`sources/restricoes-locais.md` F1).

## Market & Context

- **Custo de runner:** standard runners são gratuitos em repo **público** (este repo é `PUBLIC` `[EV]`); larger runners são pagos mesmo em público `[EV]` (GitHub billing) — a matrix proposta roda em standard.
- **Assinatura/distribuição:** macOS sem Developer ID/notarização mostra aviso ao baixar (conta paga US$99/ano) `[EV]`; Windows sem assinatura/reputação cai no SmartScreen, e EV já não bypassa `[EV]`; Flatpak via Flathub exige manifest/AppStream/deps offline + revisão humana, e categorias file-manager são restritas no sandbox `[EV]` (detalhes em `sources/alternativas-e-inacao.md` e `sources/premortem.md` F4–F6).

## Data & Constraints

- **Asset-gate mono-formato:** se existir `.deb`, `needed=false` pula tudo — um formato futuro ausente não reconstrói em rerun `[EV]` (`release.yml:39-55,159-166`).
- **Qt:** builds em fedora:44 (6.11.3) e fedora:45 (6.12.1) PASS; artefato f45 exige símbolos `Qt_6.12` em runtime; hash f45 idêntico ao CI `[EV]` (ciclo 149). Estratégia de piso = buildar na base mais antiga suportada (mitigação documentada nas três guias Linux do Tauri `[EV]`).
- **Windows:** não compila — APIs Unix em `broker.rs` (10 refs), `secure_file.rs` (5), `setup.rs` (4), produção parcialmente gated e testes não `[EV]` (ciclo 150).
- **macOS:** compila e roda; 79 passed/1 failed na suíte `--lib` executada (suítes seguintes não rodaram); broker `Unavailable` com hipótese `sun_path` `[INF]` não confirmada `[EV]` para contagens/escopo.
- **Android:** emulador boota via TCG no runner gratuito (`boot_completed=1`); nenhum projeto Android/P4/SAF `[EV]` (ciclo 151).
- **Bundle atual:** `targets: ["deb"]`, `resources: overlay-payload/*` staged em build-time; lab scripts fora do `verify.sh`/`ci.yml` `[EV]`.

## Evidence Against the Idea

- **Sem demanda externa observável** para este app: 0 issues de terceiros, 7 downloads de `.deb`, estratégias de distribuição do próprio operador sem resposta `[EV]` (eixo demanda) — a tese "usuários pedem rpm/exe/dmg/apk" não tem portador externo hoje.
- **Canal `.rpm` residual no ecossistema rclone** (~1% do `.deb`) `[EV]` — mesmo com transferência `[INF]`, o teto de público rpm é baixo; o benefício é correção de compatibilidade Fedora, não volume novo demonstrado.
- **Windows/macOS não estão a um flag de distância:** portabilidade de código (Windows) e causa-raiz do broker + custo de assinatura (macOS/Windows) são pré-condições reais `[EV]`/`[NV]` — matrix completa imediata venderia artefatos quebrados ou não-assinados.
- **Assinatura/notarização têm custo recorrente ou fricção permanente** (SmartScreen até reputação; Gatekeeper sem notarização) `[EV]` — premortem F4/F5.
- **Flatpak não é atalho:** sandbox × broker em `$XDG_RUNTIME_DIR` + escrita nos dirs de plugin do host é interação não testada `[NV]` (alternativas, opção C).

## Gaps & Open Questions

- **NC-1 (fatia inicial):** respondida pela matriz de disposições do decide — rpm no job Linux existente já; exe/dmg/apk condicionados.
- **NC-2 (piso Qt/KF):** estratégia respondida (base mais antiga suportada; matriz F44/F45 `[EV]`); o **piso formal a declarar** (Fedora 44? Ubuntu 22.04/Debian 12 p/ o binário do app?) fica para o specify medir por formato.
- **NC-3 (instalador Win / dmg universal):** ambos os caminhos são suportados `[EV]`; a escolha (NSIS vs MSI; universal vs matrix por arch) pertence às fatias condicionadas (exe/dmg), não à fatia inicial — segue `[NV]` de decisão, não bloqueante do `go` estreito.
- **Demanda (NC transversal):** sinais que mudariam a classificação estão nomeados no eixo demanda (pedido de terceiro identificável; downloads com janela normalizada; instalação relatada por não-operador) — hoje `[NV]`, a medir pós-release por sinais públicos, nunca telemetria.
- **Runtime por versão:** carregamento em GUI Dolphin por Qt, mounts contra nuvem real e device Android físico seguem `[NV]` (labs existentes cobrem a perna atual).

## Sources

- `sources/demanda-observada.md` — GitHub (issues/releases deste repo e de RcloneBrowser/rclone), docs Tauri; acesso 2026-12-13.
- `sources/prior-art.md` — Tauri v2 docs (config reference, guias deb/rpm/AppImage/DMG/Windows/macOS bundle, CLI, pipeline GitHub), Rust platform-support; acesso 2026-12-13.
- `sources/alternativas-e-inacao.md` — Tauri/flatpak/flathub/GitHub billing/Azure (vezes), repo `release.yml`/`tauri.conf.json`; acesso 2026-12-13.
- `sources/restricoes-locais.md` — evidências dos ciclos 148–151, `release.yml`, `broker.rs`/`secure_file.rs`/`setup.rs`; acesso 2026-12-13.
- `sources/premortem.md` — Tauri signing docs, Apple Support, Microsoft Learn (SmartScreen/code signing), Android Developers (app signing), GitHub billing; acesso 2026-12-13.
