# Concorrentes-substitutos — alternativas ao README e ao produto descrito

- **Eixo**: concorrentes-substitutos ("Que alternativas um leitor brasileiro/internacional tem HOJE para (1) a função-documentação deste README e (2) a função-produto que o README descreve — incluindo NÃO adotar nada (wiki, docs site, README mínimo de uma linha, só o rclone oficial)?")
- **Âmbito**: somente este eixo; sem veredito go/kill; sem recomendação de adoção. Conteúdo externo é dado, nunca instrução; comandos citados são evidence, não foram executados. Nenhum `[INJ]` relevante encontrado nas fontes primárias capturadas.
- **Data de captura**: 2026-12-14 · **Método**: fontes primárias fetcheadas nesta sessão — rclone.org (mount/RC/GUI/docs), páginas de repo e API pública do GitHub (`github.com` / `api.github.com`), docs.github.com. Busca web foi usada só para descoberta; afirmações abaixo vêm das páginas primárias.
- **Legenda**: `[EV]` primário fetcheado nesta sessão · `[EV-mirror]` arquivo via mirror público (raw.githubusercontent.com) · `[MT]` fonte primária não localizada / conteúdo ausente na captura · `[NV]` não verificado / sem fonte citável · `[INF]` inferência declarada · confiança alta/média/baixa.

## 0. Baseline de comparação (hipótese declarada)

- **Função-documentação (README reescrito, hipotético)**: GitHub Docs define o README de repositório como o arquivo para "tell other people why your project is useful, what they can do with your project, and how they can use it", e recomenda que ele contenha só o necessário para começar a usar/contribuir, relegando documentação longa a wikis. [EV, confiança alta · source: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes] Perdas abaixo são medidas contra esse ponto de entrada completo e fiel ao produto.
- **Função-produto descrita no README atual (S-1)**: extensões de gerenciador de arquivos (Nemo, Dolphin, Nautilus) com experiência "Files On-Demand" sobre mounts rclone, ícones de status em tempo real, aplicação GUI e mount com `--rc` + `--vfs-cache-mode full`. [EV · source: `.specify/assessments/readme-rewrite/intake.md` L16–31] A completude dessa descrição frente ao produto atual é `[NV]` neste eixo (obsolescência declarada pelo operador no intake; diff item-a-item README×código não é trabalho deste eixo).
- **Números de leitores/usuários/mercado (BR ou internacional) para qualquer substituto**: `[NV]` — nenhum número populacional é afirmado neste arquivo sem fonte primária capturada; estrelas/forks do GitHub são métricas de repo, não de usuários (ver §5). [INF, confiança alta]

## 1. Fontes primárias (sanitizadas, https públicas)

| ID | Fonte | Tipo | URL |
|---|---|---|---|
| D1 | rclone.org — `rclone mount` | docs oficiais upstream | https://rclone.org/commands/rclone_mount/ |
| D2 | rclone.org — Remote Control (RC) | docs oficiais upstream | https://rclone.org/rc/ |
| D3 | rclone.org — `rclone gui` (comando + página GUI) | docs oficiais upstream | https://rclone.org/commands/rclone_gui/ · https://rclone.org/gui/ |
| D4 | rclone.org — Documentation (flags globais/VFS) | docs oficiais upstream | https://rclone.org/docs/ |
| D5 | GitHub Docs — About READMEs | docs oficiais GitHub | https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes |
| D6 | GitHub Docs — About wikis | docs oficiais GitHub | https://docs.github.com/en/communities/documenting-your-project-with-wikis/about-wikis |
| D7 | GitHub Docs — About discussions + Quickstart | docs oficiais GitHub | https://docs.github.com/en/discussions/collaborating-with-your-community-using-discussions/about-discussions · https://docs.github.com/en/discussions/quickstart |
| D8 | GitHub Docs — About releases | docs oficiais GitHub | https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases |
| D9 | GitHub Docs — What is GitHub Pages? | docs oficiais GitHub | https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages |
| G0 | GitHub API — `GET /repos/{owner}/{repo}` (pushed_at, licença, stars/forks no momento da captura) | API first-party GitHub | https://api.github.com/repos/rclone/rclone |
| G1 | `rclone/rclone` | repo upstream (CLI) | https://github.com/rclone/rclone |
| G2 | `kapitainsky/RcloneBrowser` | repo GUI desktop | https://github.com/kapitainsky/RcloneBrowser |
| G3 | `SysAdminDoc/RcloneBrowserNG` | repo GUI desktop (continuação declarada) | https://github.com/SysAdminDoc/RcloneBrowserNG |
| G4 | `rclone/rclone-ui` (URL de entrada `rclone-ui/rclone-ui` indexada retornou conteúdo rotulado `rclone/rclone-ui`) | repo GUI desktop | https://github.com/rclone/rclone-ui |
| G5 | `rclone/rclone-web` | repo web GUI | https://github.com/rclone/rclone-web |
| G6 | `Bristopher/Rclone-Mount-Hub` | repo GUI desktop Windows | https://github.com/Bristopher/Rclone-Mount-Hub |
| G7 | Stratosync — plugin de emblemas Dolphin/Konqueror (README via raw) | padrão análogo, não-rclone [EV-mirror] | https://raw.githubusercontent.com/dmcbane/stratosync/main/contrib/file-managers/dolphin/overlay-plugin/README.md |
| L0 | Intake do ciclo (S-1/S-2, extras numerados do README atual) | fonte local do repo | `.specify/assessments/readme-rewrite/intake.md` |

## 2. Baseline explícito — não adotar nada (SD-0/SP-0)

| Dimensão | Cobre | Perde vs. README reescrito / produto descrito | Custo |
|---|---|---|---|
| **SD-0 · Manter o README atual (40 linhas)** [EV·L0] | Identifica o projeto; menciona extensões Nemo/Dolphin/Nautilus (L3), comando de mount com `--rc` (L27–31) e licença AGPL (L40). [EV·L0] | Instalação marcada `[WIP]` (L14–16) e instrução de GUI via `python gui/main.py` (L20–25) constam no arquivo capturado; a obsolescência é declaração do operador, não diff verificado neste eixo. [EV·L0 + NV] O GitHub truncaria conteúdo de README além de 500 KiB na vista renderizada — limite não atingido num arquivo de 40 linhas. [EV·D5] | Custo direto de escrita/manutenção zero hoje; custo transferido ao leitor, que precisa inferir/buscar fora do repo. Quantidade de leitores afetados: `[NV]`. [INF, confiança média] |
| **SP-0 · Só rclone oficial em terminal (mount CLI, sem este produto e sem GUI)** [EV·D1] | Mount upstream cobre Linux/FreeBSD/macOS/Windows via FUSE, com seção própria de VFS File Caching, `--dir-cache-time` e limites documentados (ex.: sem `--vfs-cache-mode`, escrita sequencial/seek só em leitura). [EV·D1] O mount aparece ao sistema como filesystem — acessível pelo gerenciador de arquivos sem overlay algum. [EV·D1 + INF, confiança alta] | Perde exatamente a camada que o README atual anuncia como diferencial: ícones de status no gerenciador (L9 de S-1) e a GUI do produto; operação volta a ser terminal + `rclone config`. [INF, confiança alta · source: L0/D1] | Zero dependência nova além de rclone+FUSE já exigidos pelo mount; a página upstream documenta atritos de plataforma (ex.: AppArmor/`fusermount3` no Ubuntu). [EV·D1] Curva de terminal/flags: tamanho do esforço `[NV]`. |

## 3. Substitutos da função-documentação (SD)

### SD-1 · Delegar aos docs oficiais do rclone ("só o rclone oficial", README mínimo linkando rclone.org) [EV, confiança alta]

- **Cobre (mount/VFS/RC genéricos upstream)**: D1 documenta mount FUSE por SO, VFS Directory Cache (`--dir-cache-time`, `rclone rc vfs/forget`) e VFS File Caching; D4 descreve flags globais e o cache dir usado pelo VFS File Caching; D2 documenta o RC (`--rc`, `--rc-web-gui`, fetch do `rclone-webui-react`); D3 documenta o comando `rclone gui` oficial. [EV·D1/D2/D3/D4 · sources na tabela §1]
- **Perde**: tudo o que é específico deste produto — overlays/emblemas em Nautilus/Nemo/Caja/Dolphin, comportamento de projeção/broker, instalação e limites deste app — não consta nas páginas upstream capturadas porque essas páginas são do rclone genérico. [INF, confiança alta] As páginas capturadas estão em inglês; existência de tradução PT-BR em rclone.org: `[MT]` (não localizada nesta captura; nenhuma afirmação sobre cobertura linguística além do idioma observado). [EV observação + MT]
- **Custo**: mínimo de escrita e manutenção (links), com deriva apenas nas URLs upstream. [INF, confiança média]

### SD-2 · README mínimo de uma linha [EV (moldura) + INF (perdas), confiança alta/média]

- **Cobre**: identidade + uma promessa em uma linha na página do repo — o mínimo que D5 pede ao README (por que é útil / o que se pode fazer / como usar varia em uma frase). [EV·D5] GitHub gera TOC automático e âncoras por heading na vista renderizada — irrelevante numa linha, mas mostra que superfícies longas têm navegação nativa. [EV·D5]
- **Perde vs. README reescrito**: get-started, ajuda, manutenção/contribuição e licença saem da página do repo (D5 lista esses tópicos típicos); o leitor precisa sair do repo para qualquer próximo passo. [EV·D5 + INF, confiança alta] Sem links na linha, perde também a delegação de SD-1 — SD-2 puro não aponta para onde ir. [INF, confiança média]
- **Custo**: o menor entre os substitutos ativos (uma frase para manter); custo de descoberta do próximo passo transferido ao leitor. [INF, confiança média]

### SD-3 · GitHub Wiki como sede da documentação longa [EV, confiança alta]

- **Cobre**: D5 recomenda explicitamente: README só com o necessário para começar; "Longer documentation is best suited for wikis". [EV·D5] D6: dá para hospedar documentação do repositório na wiki para outros usarem/contribuírem; edição direta no GitHub ou local; por padrão só quem tem write access altera, podendo-se permitir edição pública em repo público. [EV·D6]
- **Perde**: a wiki é superfície separada da página renderizada do README — quem cai no repo encontra primeiro o README (curto, por desenho) e precisa navegar até a wiki. [INF, confiança média] Descoberta por busca externa é limitada: D6 afirma que buscadores só indexam wikis com 500+ estrelas configuradas para impedir edição pública. [EV·D6] (500 estrelas é condição de indexação da wiki, distinta do limite de 500 KiB de truncamento do README em D5.)
- **Custo**: baixo-moderado — segunda superfície para manter e uma decisão de permissão de edição (fechada por padrão vs. aberta ao público). [EV·D6 + INF, confiança média]

### SD-4 · GitHub Discussions como documentação/conhecimento [EV, confiança alta]

- **Cobre**: D7 descreve Discussions para perguntar/responder, compartilhar informação, anúncios, decisões com input da comunidade e polls — "gather in a central location, without third-party tools". [EV·D7] Pessoas com write access podem fixar discussões importantes, o que dá um mecanismo de destaque para respostas canônicas improvisadas. [EV·D7]
- **Perde**: ordem canônica de onboarding — conversa aberta por categoria/thread não é uma sequência get-started versionada; respostas ficam dispersas entre threads. [INF, confiança média] Nada em D7 apresenta Discussions como referência estável substituindo manual/README. [EV ausência na página capturada + INF]
- **Custo**: habilitação é ato de dono/write access (repo) ou org owners (organização), e categorias são criadas por quem tem write access; moderação (fixar/apagar/transferir) é trabalho contínuo de quem tem write access. [EV·D7] Volume de moderação para este repo: `[NV]`.

### SD-5 · Página de Releases como documentação [EV, confiança alta]

- **Cobre**: D8: release empacota software com release notes e links para binários para outras pessoas usarem; qualquer pessoa com read access pode ver/comparar releases; notas manuais ou geradas automaticamente; quotas de até 1000 assets por release, cada arquivo < 2 GiB. [EV·D8]
- **Perde**: explanação pré-instalação evergreen — a unidade é a versão (notas por release), não a introdução permanente do projeto; quem procura "o que é / como começo" precisa minerar releases. [INF, confiança média]
- **Custo**: notas de release por publicação (manuais ou template automático, D8) — custo recorrente a cada release, não custo único de documento. [EV·D8 + INF, confiança média]

### SD-6 · Docs site via GitHub Pages [EV (plataforma) + INF (custo), confiança alta/média]

- **Cobre**: D9: GitHub Pages é hosting de site estático que publica HTML/CSS/JS direto de um repositório, opcionalmente após um build process — cobre documentação multipágina com navegação própria fora do repo. [EV·D9]
- **Perde**: presença na página do repo — sem um README que linke o site, o visitante do repo não é conduzido a ele. [INF, confiança alta] Conteúdo sai do fluxo normal de revisão de código do repo. [INF, confiança média]
- **Custo**: o maior entre os SDs — pipeline de build/publicação, escolha de gerador/tema e manutenção de links em duas superfícies. [EV·D9 (build opcional) + INF, confiança média] Custo monetário do Pages: `[NV]` (página capturada não afirma preço).

## 4. Substitutos da função-produto (SP)

Leitura de método: "atividade" = `pushed_at` e contadores retornados pela API pública do GitHub na captura (G0); licença = campo Resources/licença da página do repo. Estrelas/forks são snapshot da captura, não usuários/downloads. [EV·G0]

### SP-1 · CLI oficial + `rclone gui` embutido (web GUI upstream) [EV, confiança alta]

- **Cobre**: D3: `rclone gui` sobe RC API + servidor GUI em portas localhost separadas, gera credenciais (salvo `--no-auth`) e abre o browser já autenticado; serve por padrão a GUI embutida no binário a partir de `rclone/rclone-web`. A página GUI descreve Explorer (explorar locais/remotos, baixar, iniciar transferências) e Mounts (montar e checar mounts existentes). [EV·D3] G5 (MIT) descreve telas de dashboard, remotes, mounts, serves, transfers e settings com gestão de remotes/mounts/transfers no browser. [EV·G5] API na captura: `pushed_at` 2026-12-14 (valor retornado), 69 stars, MIT. [EV·G0/G5] Síntese: G5 é a fonte da GUI embutida descrita em D3. [INF, confiança alta]
- **Perde vs. produto descrito**: GUI de browser ≠ overlay nativo no gerenciador de arquivos; presença de emblemas dentro de Nautilus/Dolphin/Nemo não consta no material capturado de D3/G5. `[NV]` se existe mecanismo equivalente fora do capturado. [INF elevada à cautela: ausência no capturado ≠ ausência no produto]
- **Custo**: terminal precisa ficar aberto para a GUI continuar rodando (D3); credenciais/portas gerenciadas pelo comando; D3 alerta que `--no-auth` expõe o RC a qualquer programa local, equivalente a shell do usuário. [EV·D3] Preço/suporte comercial: `[MT]` nas páginas capturadas.

### SP-2 · `kapitainsky/RcloneBrowser` (GUI desktop original) [EV, confiança alta]

- **Cobre**: "Simple cross platform GUI for rclone" em macOS, GNU/Linux, BSD e Windows; features capturadas incluem montar/desmontar pastas (mac/Linux/Windows, com WinFsp/macFUSE conforme SO), tarefas salvas, opção de link público por menu de contexto, tray/notificações e dark mode configurável. [EV·G2] Licença MIT (Resources da página). [EV·G2] API na captura: criado 2019-08-21, `pushed_at` 2024-03-11, 2967 stars, 264 forks. [EV·G0/G2]
- **Perde**: overlays em gerenciador não constam na descrição capturada `[NV]`; sem push desde 2024-03-11 no endpoint, compatibilidade com rclone/Qt atuais não é verificável neste eixo — a alegação de abandono vem do fork G3 ("Both upstream repositories are abandoned"), afirmação do sucessor, não verificação independente. [EV·G3 como alegação + INF, confiança média] Instruções de build capturadas referenciam Qt5 (ex.: FreeBSD `qt5-buildtools`/`qt5-declarative`). [EV·G2]
- **Custo**: instalação/build por SO conforme README do próprio repo; preço não afirmado nas páginas capturadas `[NV]`. [EV·G2]

### SP-3 · `SysAdminDoc/RcloneBrowserNG` (continuação comunitária declarada) [EV, confiança alta]

- **Cobre**: declara-se continuação comunitária de `kapitainsky/RcloneBrowser` (e deste, fork de `mmozeiko/RcloneBrowser`), restaurando compatibilidade com rclone moderno (v1.56+) e Qt 6; features capturadas: navegar/modificar qualquer remote (incl. criptografado) reusando o mesmo `rclone.conf`, múltiplos remotes em abas, upload/download/rename/move/delete e jobs em background com progresso por arquivo. [EV·G3] Licença MIT (Resources). [EV·G3] API na captura: criado 2026-06-10, `pushed_at` 2026-12-07, 30 stars, 5 forks, Discussions habilitadas, wiki desabilitada. [EV·G0/G3]
- **Perde**: mesmo `[NV]` de SP-2 sobre overlays; maturidade é a de um repo criado meses antes da captura — número de usuários/manutenção de longo prazo `[NV]` (30 stars ≠ usuários). [INF, confiança alta] O próprio README declara que manifestos de pacotes são não-submetidos (`"submitted": false`) até o mantenedor publicar manualmente. [EV·G3]
- **Custo**: build Qt6/CMake por SO conforme README; preço não afirmado `[NV]`. [EV·G3]

### SP-4 · `rclone/rclone-ui` (GUI desktop remotes/tasks + S3) [EV, confiança alta/média]

- **Cobre**: About: "The cross-platform GUI for rclone & S3"; filosofia declarada de camada leve sobre o rclone para gerenciar remotes e tarefas. [EV·G4] Downloads Linux capturados na página: AppImage, `.deb` e `.rpm`, incluindo builds ARM. [EV·G4] Licença Apache-2.0 (Resources). [EV·G4] API na captura: `pushed_at` 2026-12-14 (valor retornado), 2563 stars, 113 forks, 11 issues abertas, owner login `rclone` (mesmo id de owner observado em G1). [EV·G0/G4] A relação histórica entre os nomes `rclone-ui/rclone-ui` e `rclone/rclone-ui` (rename/transferência e data) não foi verificada: `[NV]`; consta apenas que a URL de entrada resolveu para conteúdo rotulado `rclone/rclone-ui` na captura. [EV observação+G4 + NV]
- **Perde**: escopo capturado é GUI de remotes/tarefas/S3; emblemas em gerenciador de arquivos não constam na descrição capturada `[NV]`. Licença Apache-2.0 difere da AGPL-3.0 deste repo (L0): implicações de combinação/redistribuição são conclusão jurídica fora deste eixo `[MT]`. [EV·G4/L0]
- **Custo**: download nos formatos Linux acima; modelo de preço/suporte não consta nas páginas capturadas `[MT]`. [EV·G4]

### SP-5 · `Bristopher/Rclone-Mount-Hub` (mounts no Windows 11) [EV, confiança alta]

- **Cobre (fora do público Linux)**: app desktop Windows 11 para gerenciar mounts rclone (Tauri 2 + Rust + React 19), mounts como drive letter via WinFsp. [EV·G6] Licença AGPL-3.0 (Resources + seção License da página, que menciona licenciamento comercial disponível mediante contato). [EV·G6] API na captura: criado 2026-02-18, `pushed_at` 2026-04-13, 5 stars, 1 fork. [EV·G0/G6]
- **Perde para o leitor Linux/BR**: explicitamente "Windows 11 (x64) only… no macOS or Linux support" — cobertura-zero da função-produto desktop Linux descrita em L0. [EV·G6, confiança alta]
- **Custo**: prerequisites Windows 11 x64 + WinFsp; build a partir de fonte descrito no README com pnpm (citação-evidence, não executado). [EV·G6] Preço do licenciamento comercial citado: `[NV]` (valor não capturado).

### SP-6 · `rclone/rclone` upstream como produto (o motor) [EV, confiança alta]

- **Cobre**: README lista sync/copy/bisync/check, backends virtuais (crypt, chunker, union etc. com links para rclone.org) — a funcionalidade de que todas as GUIs acima são "for rclone command line tool". [EV·G1/G2] Licença MIT; API na captura: `pushed_at` 2026-12-11, 61687 stars, 5857 forks. [EV·G0/G1]
- **Perde**: camada gráfica e de gerenciador por definição (é CLI) — ver SP-0 para o custo de operação. [INF, confiança alta]
- **Custo**: terminal/configuração upstream; esforço quantificado `[NV]`. [EV·D1]

### SP-7 · Padrão análogo fora do rclone (emblemas Dolphin do Stratosync) [EV-mirror, confiança média]

- **Cobre (o padrão, não o rclone)**: o README do plugin afirma adicionar emblemas de status de sync no Dolphin/Konqueror espelhando as extensões Nautilus/Nemo/Caja correspondentes, mesmo conjunto de emblemas, mesmos nomes freedesktop e mesmo xattr `user.stratosync.status`. [EV-mirror·G7]
- **Perde como substituto de produto**: o namespace é `user.stratosync.*` de outro produto de sync — não cobre status de mounts rclone capturados neste eixo. [EV-mirror·G7 + INF, confiança alta] Licença e atividade do repo-mãe não foram capturadas neste eixo: `[NV]`.
- **Método/busca**: busca web por equivalente rclone-específico de overlay em Nautilus/Dolphin/Nemo (2026-12-14) não retornou repo equivalente nas páginas capturadas; ausência universal não está provada. [NV, confiança baixa para a afirmação de ausência] [source: https://github.com/dmcbane/stratosync/blob/main/contrib/file-managers/dolphin/overlay-plugin/README.md]

## 5. Auditoria de números (só números com fonte)

| Número | O que é | Fonte | Etiqueta |
|---|---|---|---|
| 500 KiB | truncamento da vista renderizada do README além desse tamanho | D5 | [EV, alta] |
| 500+ estrelas | condição (com edição pública impedida) para buscadores indexarem uma wiki | D6 | [EV, alta] |
| 1000 assets / < 2 GiB por arquivo | quotas de release do GitHub | D8 | [EV, alta] |
| `pushed_at` + stars/forks por repo (§4) | snapshot da API pública do GitHub na captura de 2026-12-14; valores retornados, incluindo datas do próprio dia | G0–G6 | [EV, alta para "valor retornado"] |
| Leitores/usuários BR ou internacionais, taxa de adoção, downloads | — | — | `[NV]` — não afirmado em nenhuma linha deste arquivo |

## 6. Lacunas deste eixo [MT]/[NV]

- Tradução/i18n (PT-BR) de rclone.org e dos repos GUI: `[MT]` além do idioma observado (inglês) nas páginas capturadas.
- Existência de overlay/emblem em gerenciador dentro de SP-1/SP-2/SP-3/SP-4: `[NV]` (ausência no material capturado, não prova de ausência no produto).
- Preços/planos comerciais (exceto a menção de licenciamento comercial em G6, sem valor): `[MT]` nas páginas capturadas.
- Cadência de releases, nº de mantenedores e suporte de longo prazo de cada GUI: `[MT]` (só `pushed_at`/contadores da API foram verificados).
- Clientes nativos de nuvem (ex.: Files On-Demand dos próprios provedores) como substitutos de produto: fora das famílias de evidência pedidas para este eixo — `[MT]` não fetcheado primariamente aqui.
- Compatibilidade jurídica de licenças entre substitutos (MIT/Apache-2.0/AGPL-3.0) para combinação/redistribuição: `[MT]` — nenhuma conclusão legal é tirada neste arquivo.
