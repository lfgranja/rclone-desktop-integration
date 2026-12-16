# Concept: primeiro uso inteiro pela GUI, com o app dono do setup

- **Slug**: zero-terminal-setup-ui
- **Created**: 2026-12-15
- **Recommended option**: Option A — Núcleo zero-terminal gerido pela GUI (binário pinado per-user + daemon supervisionado + credencial gerada)

## Options

### Option A — Núcleo zero-terminal gerido pela GUI [menor viável para o objetivo imposto]

- **Sketch**: Ao abrir sem pré-condições, a janela de diagnóstico deixa de ser só leitura e passa a conduzir o conserto inteiro na tela: o app obtém o binário rclone por canal pinado e verificado quando ele não existe (ou usa o já presente), gera a credencial RC em arquivo `0600` sem sobrescrever uma existente (o segredo nunca passa pela UI), sobe o daemon autenticado sob supervisão própria num modelo de ownership decidido por spike executável (unidade de usuário gerada pela GUI primeiro candidata; filho supervisionado só se o spike provar ausência de órfão, disputa de porta com daemon manual e parada limpa ao fechar), reconhece automaticamente os nomes de remotes já configurados e o estado de cada pré-condição, e entra no painel principal assim que endpoint+credencial ficam prontos. A criação guiada de remotes OAuth entra como tranche seguinte dentro da mesma opção (wizard assíncrono via RC com browser local, sem colar segredo); provedores de credencial são formulários com suas pré-condições nomeadas na tela.
- **Appetite**: large (budget) — três subsistemas novos (provisão verificada de binário, escrita de credencial + supervisão de daemon, plumbing assíncrono do wizard OAuth), cada um com spike-gate antes de virar comportamento shipped.
- **Trade-offs**: zera os ≥4 toques de terminal do caminho shipped com mecanismos que já têm prova de existência (primárias dos docs + prior art shipped); sacrifica a pureza atual de “o app nunca executa/eleva/escreve” — cada comando novo é superfície pré-auth a auditar. O download pinado congela a versão do binário entre releases do app até o próximo bump de pin.
- **Rabbit holes**: singleton/porta disputada com daemon manual do usuário (split-brain de config/credencial); segredo vazando por env de processo, heap JS ou log; skew de contrato do binário obtido vs default Fork (mitigado pelo pin conhecido + seleção derivada da versão pinada, a provar no spike); `systemd --user` ausente em distros não-systemd (fallback = daemon continua externo, com o painel dizendo isso sem fingir zero-terminal).

### Option B — Binário embutido no pacote + daemon filho supervisionado

- **Sketch**: O pacote deb/rpm passa a carregar o executável do rclone ao lado do app; a GUI o spawna como filho, gera a credencial em arquivo e conduz o restante igual à Option A. Zero download, zero elevação, funciona offline.
- **Appetite**: large (budget) — os mesmos três subsistemas da A **mais** o trabalho de empacotamento/licença/skew: ~107 MB descompactados (~29× o asset atual antes de compressão), mecanismo de atribuição MIT a criar, e seleção de contrato para um binário cuja shape (fork vs upstream) hoje é `[NV]` por versão — mismatch zera o status inteiro.
- **Trade-offs**: elimina a perna de download e sua supply-chain em runtime; em troca congela o executor na versão do pacote, infla todos os downloads do app para sempre e troca risco de download por risco de skew silencioso contra o config/daemon que o usuário já tem.
- **Rabbit holes**: os mesmos de ownership da A, mais: formato de `rclone.conf` escrito por duas versões (app e CLI do usuário), compressão/stripping e orçamento de tamanho que ninguém aprovou, apresentação de licença MIT dentro de pacote AGPL.

### Option C — Status quo shipped (diagnóstico read-only + comandos externos) [do-nothing]

- **Sketch**: Manter exatamente o entregue na spec 009: o painel nomeia o que falta e mostra o comando; o usuário executa cada conserto no terminal e reabre/verifica.
- **Appetite**: small (budget ≈ zero — já existe).
- **Trade-offs**: superfície de segredo/execução zero e comportamento provado; não atende ao objetivo imposto (≥4 toques de terminal por first-run permanecem, com os modos de falha documentados de cada um).
- **Rabbit holes**: nenhum novo — é o custo de oportunidade de não fazer nada.

## Recommendation

Recomendo a **Option A**, com duas condições estruturais: (1) ownership do daemon decidido por **spike executável** no specify (candidatos em ordem: unidade `systemd --user` gerada pela GUI — singleton de porta pelo socket unit e segredo fora da UI — e filho supervisionado só se provar ausência de órfão/porta/segredo-em-env; se nenhum passar, a fatia volta a shape em vez de nascer torta); (2) download **pinado por versão + checksum commitado no repo** (nunca canal latest), per-user sem elevação — o modelo shipped mais próximo (Rclone Manager) prova o mecanismo mas usa latest não-pinado e segredo via env, ambos reprovados aqui como desenho. A Option B fica DEFER com gatilho (demanda offline/air-gap demonstrada ou orçamento de tamanho aprovado, mais skew de contrato resolvido por probe de versão). A Option C é o baseline que a A substitui; adotar GUI existente de terceiros foi considerado e descartado como caminho principal porque nenhuma resolve daemon+credencial **deste** app (alternativas E do research).

## Fora do shape:

- Elevação embutida (polkit/pkexec/loja de distro) para instalar o binário — DEFER com gatilho (download pinado falhar/indisponível ou emenda ADR própria).
- Binário embutido no pacote (sidecar) — DEFER com gatilho (offline demonstrado ou orçamento aprovado + skew resolvido).
- Autofill de parâmetros/valores de `rclone.conf` (dump ou parse) — fora, por constituição VII como escrita.
- Colar token como caminho primário de OAuth; segredo via env de processo como desenho-alvo; persistir segredo fora do arquivo `0600`.
- Wizard bloqueante que sequestre a janela até tudo pronto (o diagnóstico atual continua sendo a superfície; o conserto acontece dentro dele sem prender o usuário).

## Assumptions to Validate

- O spike de ownership prova, em Fedora/KDE reais de teste: crash/force-quit sem daemon órfão autenticado, coexistência segura com daemon manual já rodando (adoção, não disputa), parada ao fechar/sair e recusa nomeada de segunda instância.
- O binário pinado obtido por download fala a shape que o cliente espera para aquela versão pinada (contrato derivado da versão pinada, provado contra daemon real no gate — sem env manual de contrato no caminho zero-terminal).
- A escrita de credencial sem eco (geração só no Rust, no-clobber, raiz única coerente com o leitor shipped) passa nos testes de coexistência com credencial manual existente.
- O wizard OAuth assíncrono fecha ponta a ponta (timeout/plumbing, abertura de browser com permissão nova mínima, abandono/`oauthstop`, porta 53682 ocupada) para ao menos um provedor OAuth de cada subclasse antes de generalizar o catálogo.
- Detecção automática do Tailwind sem `@source` segue suficiente para as utilities novas (provado no ciclo 192; nenhuma classe dinâmica fora de `src/`).
