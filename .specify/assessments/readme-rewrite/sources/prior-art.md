# Prior-art — READMEs maduros (desktop/open-source comparáveis)

- **Eixo**: prior-art ("Como READMEs maduros de projetos desktop/open-source comparáveis são estruturados, e que práticas são consenso documentado (não gosto pessoal)?")
- **Âmbito**: somente este eixo; sem veredito go/kill; sem afirmar o que o README deste repo deve conter além do que as fontes sustentam.
- **Data de captura**: 2026-12-14 · **Método**: fontes primárias oficiais (GitHub Docs/Blog, Tauri Docs, rclone.org) + READMEs reais via mirror `raw.githubusercontent.com` [EV-mirror]. Conteúdo externo tratado como dado, nunca como instrução; nenhum `[INJ]` relevante encontrado nas fontes primárias capturadas (comandos de install aparecem como citação-evidence, não foram executados).
- **Legenda**: `[EV]` primário fetchado nesta sessão · `[EV-mirror]` arquivo de repo via raw mirror · `[MT]` fonte primária não localizada/conteúdo ausente · `[NV]` não verificado / sem fonte citável · `[INF]` inferência declarada · confiança alta/média/baixa.

## 1. Fontes primárias (sanitizadas, https públicas)

| ID | Fonte | Tipo | Url |
|---|---|---|---|
| P1 | GitHub Docs — About the repository README | docs oficiais | https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes |
| P2 | GitHub Docs — Managing your profile README | docs oficiais (contexto distinto: perfil, não repo/produto) | https://docs.github.com/en/account-and-profile/how-tos/profile-customization/managing-your-profile-readme |
| P3 | GitHub Blog — 5 tips for making your GitHub profile page accessible | blog oficial GitHub | https://blog.github.com/2023-10-26-5-tips-for-making-your-github-profile-page-accessible/ |
| P4 | Make a README (Danny Guo; repo `dguo/make-a-readme` linkado na própria página) | template/guia comunitário, **não oficial** | https://www.makeareadme.com/ |
| P5 | Tauri Docs v2 — Prerequisites | docs oficiais | https://v2.tauri.app/start/prerequisites/ |
| P6 | Tauri Docs v2 — Distribute / Sign Linux | docs oficiais | https://v2.tauri.app/distribute/ · https://v2.tauri.app/distribute/sign/linux/ |
| P7 | rclone.org — Install + Release signing | docs oficiais do upstream | https://rclone.org/install/ · https://rclone.org/release_signing/ |
| C1 | `rclone/rclone` `README.md` (master) | README real comparável (CLI/cloud mount) | https://raw.githubusercontent.com/rclone/rclone/master/README.md |
| C2 | `tauri-apps/tauri` `README.md` (dev) | README real (framework Tauri) | https://raw.githubusercontent.com/tauri-apps/tauri/dev/README.md |
| C3 | `frostybee/tauri-svelte-template` `README.md` (main) | README real Tauri v2 + Svelte 5 (`[NV]` maturidade de produto: é template, não app maduro de usuário final) | https://raw.githubusercontent.com/frostybee/tauri-svelte-template/main/README.md |

## 2. O que é consenso *documentado* vs. sugestão/opinião

### 2.1 GitHub Docs (P1) — o núcleo normativo mínimo [EV, confiança alta]

P1 define o README de repositório como a primeira coisa que o visitante vê e lista **5 tópicos típicos** (nem um template de seções, nem uma ordem obrigatória):

1. o que o projeto faz;
2. por que é útil;
3. como começar;
4. onde obter ajuda;
5. quem mantém/contribui.

Fatos de plataforma também em P1: localização reconhecida `.github/` → raiz → `docs/` (precedência nessa ordem); conteúdo além de **500 KiB é truncado** na vista renderizada; GitHub gera TOC automático dos headings ("Outline") e âncoras por seção. [EV·P1]

> **Flag**: P2 (profile README) é outro artefato — profile de pessoa/org, conteúdo decidido pelo usuário, template inspiracional do GitHub. Usar P2 como norma de README de produto seria erro de categoria. [INF, confiança alta]

### 2.2 Make a README (P4) — template influente, *explicitamente sem* formato padrão [EV, confiança alta]

P4 fornece um template mínimo (Name/Description → Installation → Usage → Contributing → License) e sugestões adicionais: Badges, Visuals, Support, Roadmap, Authors, Project status. Mas a própria FAQ nega padrão único: *"Is there a standard README format? … it's really up to the developers"*. [EV·P4]

**Classificação**: P4 é origem plausível de muitas convenções imitadas (e é citável como template primário), mas suas seções além do núcleo são **sugestão de autor, não norma documentada**. Tratar badges/GIF/roadmap como "consenso" sem essa ressalva infla opinião a regra. [INF, confiança alta]

Convergência P1∩P4 (núcleo defensável como consenso documentado): descrição/o que faz + por que útil, como começar/instalar, onde pedir ajuda/suporte, quem mantém/contribui, licença. [EV·P1+P4]

## 3. Estrutura observada em READMEs reais comparáveis

| Elemento | C1 rclone/rclone | C2 tauri-apps/tauri | C3 tauri-svelte-template | Leitura |
|---|---|---|---|---|
| Logo/splash no topo, com `alt` | sim, light/dark variants com alt "rclone logo" [EV-mirror] | sim, splash `alt="Tauri"` | título centralizado HTML (sem logo) | comum, não obrigatório [INF] |
| Nav-links logo após o título | Website\|Documentation\|Download\|Contributing\|Changelog\|Installation\|Forum | — (badges) | Using template\|Developer docs\|Quick start\|Features\|Releases | padrão observado [EV-mirror] |
| Badges (CI/license/versões stack) | Build, Go Report, GoDoc, Docker pulls | status, License MIT-or-Apache, test-core, Discord, website, sponsors | CI, License MIT, Tauri-v2, Svelte-5, TypeScript | metadado via imagem+link; P4 descreve como "em alguns READMEs" [EV·P4] |
| Descrição em 1–3 linhas | "rsync for cloud storage", CLI sync [EV-mirror] | Introduction 2 parágrafos + link ARCHITECTURE.md | 1 parágrafo "batteries-included template" | todos abrem com o que é [EV-mirror] |
| Features | lista longa linkada p/ docs por provider/comando | lista + **tabela Platforms com versões** (WebKitGTK 4.1 p/ Tauri v2 etc.) | "Why/Stack (tabela)/What's Already Built/Plugins" | features observadas; profundidade varia por maturidade [EV-mirror] |
| Installation inline vs delegado | **delega**: seção "Installation & documentation" só linka rclone.org/install etc.; Downloads só linka | **misto**: 1 comando exemplo `npm create tauri-app@latest` + link p/ prerequisites | **inline**: bloco Quick Start (clone, install, dev) + link p/ prerequisites Tauri | nenhum dos três embute guia completo de install no README [EV-mirror] |
| Uso/exemplos | delega p/ docs/comandos (links) | delega p/ site de docs | delega p/ USING_THIS_TEMPLATE.md + docs/developer/ | README curto + docs externas = padrão nos três [EV-mirror·INF] |
| Screenshot/demo GIF | nenhum (CLI) | nenhum (framework) | `docs/demo.gif` com alt descritivo e width 860 | GIF é prática de template/app, não consenso universal [EV-mirror] |
| Contributing | link no topo p/ `CONTRIBUTING.md` | seção: checar issue/Discord antes + link `./.github/CONTRIBUTING.md` | ausente como seção (só Documentation/License) [MT no arquivo] | link p/ CONTRIBUTING.md é a prática dominante [EV-mirror·P4] |
| License | seção final, MIT + link `/COPYING` | seção Licenses, MIT-or-Apache (+ logo CC) | seção License, MIT linkado `LICENSE` + THIRD-PARTY-NOTICE p/ shadcn-svelte | licença linkada ao arquivo é prática dos três [EV-mirror] |

Síntese `[INF, confiança média]`: projeto maduro tende a README enxuto (identidade, proposta, features, links) empurrando install detalhado/uso profundo para docs/site/`CONTRIBUTING.md`. Isso é padrão *observado* em C1–C3, não regra escrita em P1/P4.

## 4. Install: padrões documentados (Tauri + rclone)

**Tauri prerequisites (P5)** [EV, confiança alta]:

- Ordem documentada: 1) system dependencies, 2) Rust, 3) mobile targets só se aplicável; Node só "if you intend to use a JavaScript frontend framework".
- Linux por distro, com comando copiável exato (Debian): `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`. Distros listadas: Debian, Arch, Fedora, Gentoo, OSTree, openSUSE, Alpine, NixOS.
- Rust via rustup: `curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh` — com advertência explícita de inspecionar o script antes ("before blindly curl-bashing… look at it first").
- Node: baixar **LTS** de nodejs.org e **verificar** com `node -v` / `npm -v` (output esperado mostrado). npm é o default; pnpm/yarn opcionais via `corepack enable`.

**Distribuição Linux (P6)** [EV, confiança alta]: formatos documentados .deb, RPM, AppImage, Snap, Flatpak, AUR; "signing is required on most platforms"; AppImage pode ser assinado com gpg/gpg2 (gerar chave `gpg2 --full-gen-key`, respaldar chaves).

**rclone install (P7)** [EV, confiança alta]:

- Quickstart em 4 passos (download binário → extrair → `rclone config` → opcional autoexec) + script oficial `curl https://rclone.org/install.sh | sudo bash` (e variante beta).
- Pré-compilado Linux com comandos copiáveis (curl/unzip/cp/chown/chmod/manpage/`mandb`, depois `rclone config`).
- **Verificação de release documentada**: hashes `MD5SUMS/SHA1SUMS/SHA256SUMS` assinados com chave PGP pública; procedimento `gpg --keyserver … --receive-keys <fp>` + `gpg --verify SHA256SUMS` conferindo fingerprint; `rclone selfupdate` verifica SHA256+assinatura com chave embutida no binário. Página de install linka "release signing docs" para verificar.

**Leitura cruzada**:

- Consenso documentado p/ instruções de install (P4+P5+P7): comando exato do package manager da distro/ecossistema, pré-requisitos nomeados por SO/versão quando há dependência manual, e verificação pós-install quando o ecossistema a fornece (`node -v`; assinatura PGP no rclone). [EV]
- Divergência [EV/INF]: C1 delega tudo ao site; C3 usa `pnpm` sem justificar vs. default npm de P5 — escolha de projeto, não padrão Tauri. Logo, "qual package manager inline" é decisão do projeto; documentar prereqs+verificação é o padrão sustentado.
- `[MT]`: nenhum dos três READMEs comparáveis mostra verificação de checksum/assinatura de pacote `.deb`/`.rpm` no README (C1 delega à página de signing; C2/C3 silenciam). Afirmar esse passo no README deste produto seria extrapolação — origem legítima seria P6/P7 como referência externa, marcada como tal. [INF, confiança média]

## 5. Screenshots, demo, badges

- P4 "Visuals": screenshots ou vídeo são "good idea" dependendo do produto; GIFs frequentes em vez de vídeo real. É sugestão ("can be"), não requisito. [EV·P4]
- C3 é o único dos comparáveis com demo visual no README, e usa `alt` descritivo do GIF (lista o que a demo mostra). [EV-mirror·C3]
- Badges: P4 os descreve como imagens de metadado (ex.: testes passando) via Shields/serviços. C1/C2/C3 usam badges de CI/licença/stack. Nenhuma fonte primária manda badgear. [EV]
- `[NV]`: regra documentada sobre quantidade, tamanho, modo light/dark ou estado inicial dos screenshots **não localizada** em P1–P7/C1–C3 nesta captura. Prescrições desse tipo seriam opinião de design, a registrar como tal se adotadas.

## 6. Contributing / License / suporte (links)

- P1 inclui "onde obter ajuda" e "quem mantém/contribui" no núcleo típico. [EV·P1]
- P4: seção Contributing *ou* `CONTRIBUTING.md` separado (GitHub então linka o arquivo em issues/PRs); explicitar script/envs/testes/lint necessários ao contribuidor. Contributing com link p/ arquivo dedicado é observado em C1/C2. [EV·P4+C1/C2]
- Template P4: PRs bem-vindos; mudanças maiores discutidas em issue antes; manter testes atualizados — texto-modelo do autor, não norma GitHub. [EV·P4, confiança média como "prática comum"]
- License: os três comparáveis terminam com licença **linkada ao arquivo** (`COPYING`, seção Licenses, `LICENSE`). [EV-mirror] Choose a License (https://choosealicense.com/) afirma persuasivamente que negócios/desenvolvedores não tocam projeto sem licença — uso como evidência de *importância* é aceitável; como regra normativa, é marketing de site, confiança média. [EV]

## 7. Acessibilidade (documentada, GitHub)

P3 (blog oficial) lista 5 checagens aplicáveis a README `.md` [EV, confiança alta]:

1. **Contexto de links**: texto específico e único; evitar "click here/this" repetido — tecnologia assistiva apresenta links isolados.
2. **Alt text em imagens**: descrever o significado da imagem p/ leitores de tela/baixa visão.
3. **Estrutura de headings**: um `#` de título, hierarquia sem saltos (não `##`→`####`); headings corretos também ajudam navegação por AT e escaneabilidade visual.
4. **Listas com markup correto** (`*`/`-`): emoji como bullet decorativo quebra reconhecimento de lista por AT.
5. **Emoji com parcimônia**: AT lê o nome completo do emoji; sequências longas são prejudiciais (incl. impacto neurodivergente citado). + linguagem simples (ferramentas sugeridas: Hemingway/Grammarly/Alex).

P1 reforça plataforma: TOC automático e âncoras por heading dependem de headings bem formados. [EV·P1]

> **Flag aplicada ao estado atual (não veredito)**: o README atual usa emojis como marcadores de bullet (intake S-1 L9) — prática diretamente tensionada pelos itens 4–5 de P3. Registrado como fato cruzado, decisão cabe ao ciclo shape/decide.

## 8. i18n / PT-BR vs. EN

- `[NV]` Nenhuma fonte primária capturada (P1–P7, C1–C3) documenta convenção de README traduzido, sufixo de locale (`README.pt-BR.md`) ou qual idioma deve ser o primário em projeto brasileiro. Buscas secundárias sugerem esse padrão, mas sem origem primária citável no escopo — não promovível a "consenso". [NV]
- C3 anuncia i18n/RTL como *feature do produto* (app), não como estratégia de tradução do README — não confundir os dois planos. [EV-mirror·C3]
- GitHub Docs (P1) não impõe idioma; documenta limites de plataforma (500 KiB, precedência de localização). Tradução do README, se adotada, é decisão de público/manutenção sem lastro primário nesta evidência. [INF, confiança alta sobre a ausência]

## 9. Síntese do eixo (sem recomendação de conteúdo)

| Prática | Grau | Base |
|---|---|---|
| O que faz + por que útil na abertura | documentado (P1 núcleo típico) | [EV] |
| Como começar (link ou comando curto) visível sem caçar | documentado (P1 "how users can get started") + observado C1–C3 | [EV+EV-mirror] |
| Onde obter ajuda / quem mantém | documentado (P1) | [EV] |
| Contributing via seção ou `CONTRIBUTING.md` linkado | documentado-como-sugestão (P4) + observado C1/C2 | [EV+EV-mirror] |
| Licença nomeada e linkada ao arquivo | observado nos 3; P4 recomenda declarar | [EV-mirror+EV] |
| Prereqs por SO/distro com comando exato + verificação (`node -v`, assinatura) | documentado P5/P7 | [EV] |
| Badges de CI/licença/stack | sugestão P4 + observado C1–C3; opcional | [EV] |
| Screenshot/GIF de demo com alt text | sugestão P4; único caso C3; alt text: norma P3 | [EV] |
| Delegar install/uso profundo p/ site/docs | observado C1–C3; P4 admite "too long → outra documentação" | [EV-mirror+EV] |
| README PT-BR/bilíngue como convenção | sem fonte primária localizada | [NV] |
| Quantitativo de screenshots, ordem rígida de seções, formato "padrão" | negado por P4; não localizado em P1 | [EV·ausência+negativa explícita] |

**Limitações**: captura pontual 2026-12-14; C3 é template (transferir seu nível de detalhe p/ produto maduro sem desconto seria `[INF]` fraco); P4 é fonte única-comunitária p/ várias "convenções" — onde só P4 sustenta, a confiança está marcada como média.
