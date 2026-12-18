# Feature Specification: Setup zero-terminal pela GUI (Option A do assess zero-terminal-setup-ui)

**Feature Branch**: `feature/196-zero-terminal-setup`
**Created**: 2026-12-15
**Status**: Draft (tranches: T001–T008 núcleo neste ciclo; wizard OAuth T009+ tranche seguinte sob a mesma spec)
**Input**: assess `zero-terminal-setup-ui` (`Verdict: go` estreito/condicional, Option A), `problem.md`, `concept.md`, `research.md`

## User Stories & Testing

### User Story 1 - Primeiro uso inteiro pela GUI, sem terminal (Priority: P1)

Como pessoa que instala o pacote e abre o app, quero que a própria janela obtenha o que falta — binário rclone quando ausente, credencial RC gerada com segurança e daemon autenticado supervisionado — sem eu abrir terminal nenhum.

**Why this priority**: é o objetivo imposto pelo SWE neste ciclo (zero terminal); hoje cada conserto exige terminal (≥4 toques no caminho shipped).

**Independent Test**: ambiente limpo com fixture (sem binário no PATH, sem credencial): abrir o app em modo pré-flight, executar as ações da GUI em sequência (obter binário → gerar credencial → subir daemon → reverificar) e conferir o painel principal abrindo com o daemon respondendo autenticado, sem nenhum comando digitado pelo usuário.

**Acceptance Scenarios**:

1. **Given** binário rclone ausente, **When** a pessoa escolhe obter o rclone no painel, **Then** o app baixa a versão pinada, verifica o checksum commitado, instala por usuário e o item passa a OK sem terminal e sem elevação.
2. **Given** nenhum arquivo de credencial, **When** a pessoa escolhe gerar a credencial, **Then** um arquivo `0600` no formato exato do leitor é criado sem que a senha apareça na tela, no payload ou em log — e um arquivo já existente nunca é sobrescrito.
3. **Given** binário e credencial prontos e porta livre, **When** a pessoa escolhe subir o daemon, **Then** o daemon autenticado em loopback sobe sob supervisão do app (modelo aprovado no spike-gate) e o item da porta passa a aceitando; fechar o app encerra o daemon que o app subiu **nesta sessão** (a unidade é apenas iniciada com `start`, nunca habilitada para login).
4. **Given** um daemon manual já escutando na porta com a mesma credencial, **When** o diagnóstico roda, **Then** o app o adota (pronto sem tentar subir outro) em vez de disputar a porta.

### User Story 2 - Aproveitar o que a máquina já tem (Priority: P1)

Como pessoa que já usa rclone pelo terminal, quero que a GUI reconheça o binário presente, a credencial válida e os nomes de remotes já configurados, sem re-perguntar nem sobrescrever nada.

**Why this priority**: autofill lícito (nomes via RC + códigos de presença) já é a fronteira constitucional; recomeçar do zero destruiria o valor do setup existente.

**Independent Test**: fixture com binário no PATH e remotes semeados no mock: diagnóstico marca presença e, pronto o daemon, a lista de remotes aparece sem digitação.

**Acceptance Scenarios**:

1. **Given** binário presente no PATH, **When** o diagnóstico roda, **Then** o item está OK e nenhuma obtenção é oferecida.
2. **Given** daemon pronto, **When** o painel principal abre, **Then** os remotes já configurados do usuário aparecem na lista sem cadastro manual.

### User Story 3 - Criar remoteecast OAuth sem terminal nem colar segredo (Priority: P2, tranche 2)

Como pessoa que conecta uma conta nova, quero criar o remote de um provedor OAuth inteiro pela GUI — o browser abre, autorizo, e o remote aparece criado — sem colar token nem digitar comando.

**Why this priority**: fecha o último toque residual (hoje, criar remote OAuth exige fluxo interativo de terminal ou o formulário cru de parâmetros).

**Independent Test**: mock do wizard (estados `continue`/`oauthstatus` semeados) + teste de integração contra daemon real em CI quando o plumbing assíncrono existir.

**Acceptance Scenarios**:

1. **Given** provedor OAuth escolhido, **When** a pessoa confirma o início, **Then** o browser abre na autorização do provedor e o retorno conclui o remote sem campo de colar segredo.
2. **Given** porta de redirect ocupada ou abandono do fluxo, **When** o wizard falha, **Then** o erro é nomeado na tela sem eco de segredo e o cancelamento limpa o estado.

### Edge Cases

- Raiz de credencial efetiva: env ausente aprova a raiz padrão por usuário (`~/.config/rclone-desktop-integration`); env presente (não-vazia) continua mandando — comportamento shipped preservado quando a env existe.
- Credencial existente e válida: "gerar" fica desabilitado/inexistente — nunca sobrescreve; credencial inválida existente (permissão/conformação) não é apagada pela geração: o painel nomeia o código e a geração só acontece sobre ausência.
- Download com checksum divergente ou rede indisponível: erro fixo secret-free na tela, binário parcial removido, item permanece faltando com o comando externo de distro como saída honesta.
- Arquitetura/binário incompatível: provisão só para a arquitetura dos pacotes publicados (x86_64); demais casos mostram o comando de distro em vez de fingir suporte.
- `systemd --user` indisponível (sem user manager): subir daemon falha fechado com mensagem nomeada e o caminho externo manual continua disponível como saída — nunca spawn silencioso alternativo sem prova.
- Dois daemons: se a porta já aceita, o app adota sem disputar. **Limitação registrada (ACR PR #621)**: a adoção é por porta aceitando + credencial local válida; um daemon manual com credencial divergente não é sondado em nome — a divergência emerge como falha de autenticação honesta no caminho pronto, nunca retry silencioso em outra porta.

## Requirements

### Functional Requirements

- **FR-001**: O diagnóstico de pré-flight ganha ações de conserto executáveis pela GUI para cada item faltante do núcleo — obter binário, gerar credencial, subir/parar o daemon supervisionado — todas atrás de confirmação explícita do usuário na tela, com estado ocupado/erro nomeado e reverificação imediata.
- **FR-002**: A geração de credencial acontece somente no Rust: arquivo `0600` no formato exato `usuario:senha` sem newline final, criação de diretório `0700` quando ausente, **nunca** sobrescreve arquivo existente (no-clobber), e nenhum byte do segredo aparece em payload IPC, UI, `Debug` ou erro. A raiz efetiva é a env `RCLONE_CREDENTIAL_ROOT` quando não-vazia e a raiz padrão por usuário (`~/.config/rclone-desktop-integration`) quando ausente — nos dois modos (pré-flight e pronto) pela mesma resolução.
- **FR-003**: A provisão de binário é per-user (diretório de usuário), sem elevação: download de versão **pinada** com checksum SHA-256 commitado no repo, verificação antes de instalar, extração atômica com permissão de executável, e remoção de resíduo em qualquer falha. Binário já presente (PATH ou per-user) nunca é substituído pela provisão.
- **FR-004**: A supervisão do daemon usa exclusivamente o modelo aprovado no spike-gate (unidade de usuário gerada pela GUI como primeira candidata; filho supervisionado só com prova equivalente), com segredo fora de argv (`--rc-pass` em argv é proibido; env de processo do filho também é proibido como desenho-alvo — arquivo de ambiente `0600` referenciado pela unidade ou equivalente provado). A unidade é iniciada com `systemctl --user start` (nunca `enable` — sem persistência de login) e parar ao fechar o app vale para o daemon que o app subiu **nesta sessão** (hook de fechamento da janela); daemon manual ou adotado é apenas adotado, nunca morto nem disputado. (Emenda pós-ACR PR #621 B1, rodada 1.)
- **FR-005**: Em modo pré-flight, os únicos comandos IPC expostos são o diagnóstico e as ações de setup desta spec (mais nenhum comando de status/remotes/overlay/transfers); no modo pronto, os mesmos comandos de setup ficam disponíveis para reuso. Toda ação mutante retorna strings fixas secret-free em falha.
- **FR-006**: A seleção de contrato RC no caminho zero-terminal é derivada da versão do binário efetivamente em uso (pinada da provisão, ou detectada do binário presente via operação existente), sem exigir env manual do usuário; env `RCLONE_RC_CONTRACT` explícita continua mandando quando presente. Binário stock upstream sem endpoint de status degrada para `Unavailable` como hoje — nunca finge pronto.
- **FR-007** *(tranche 2)*: A criação guiada de remote OAuth roda pela GUI via wizard assíncrono do RC (criação com `opt`, abertura do browser, polling de estado e cancelamento limpos), sem colar segredo como caminho primário e sem timeout curto matar o fluxo; provedores de credencial são formulários com pré-condições nomeadas por provedor.
- **FR-008**: O painel comunica cada falha de provisão/supervisão com código fechado e a saída honesta correspondente (comando de distro quando aplicável), incluindo checksum divergente, rede indisponível, arquitetura não suportada, `systemd --user` indisponível e porta 53682 ocupada/bloqueada (código fechado + fallback manual nomeado). Conflito de credencial divergente com daemon manual é limitação registrada no edge correspondente, não sondada.

### Emenda (spec 011, 2026-12-17)

Substitui as cláusulas de FR-004 e SC-002 sobre o fechamento: com daemon iniciado nesta sessão, o app pergunta ao fechar se ele deve continuar até o logout (default **parar**); "manter" o deixa rodando até o logout e a unit segue **nunca** habilitada para login; daemon adotado/manual nunca é perguntado nem parado. A escolha não é persistida (nenhuma chave nova de `Preference`) e nenhum spawn alternativo é introduzido. Referência: `specs/011-setup-guidance/spec.md` (FR-006–FR-008) e `Verdict: go` condicional em `.specify/assessments/setup-guidance-and-daemon-lifecycle/decision.md`.

### Key Entities

- **Provisão de binário**: versão pinada + SHA-256 commitados (constantes no adapter), destino per-user, verificação obrigatória pré-instalação.
- **Supervisão de daemon**: unidade/identidade do serviço por usuário gerada pela GUI (nome estável do produto), arquivo de ambiente `0600` quando aplicável, ciclo de vida start/stop/status idempotente.
- **Credencial gerada**: arquivo `0600` `usuario:senha` sob a raiz efetiva, criado uma única vez (no-clobber), classificável pelo mesmo `diagnose_credential` shipped.

## Success Criteria

- **SC-001**: First-run completo num ambiente limpo de fixture (sem binário, sem credencial, sem daemon) executando zero comandos digitados em terminal: provisão → credencial → daemon → painel principal, com o daemon respondendo autenticado em loopback.
- **SC-002**: Falhas nomeadas cobertas por teste: checksum divergente não instala nada; arquivo de credencial existente nunca é sobrescrito; porta ocupada por daemon manual com credencial válida é adotada; o daemon subido na sessão não sobrevive ao fechamento (hook de janela) e a unit não é habilitada para login; parada limpa provada no spike.
- **SC-003**: Nenhum byte de segredo novo em payload/UI/log/argv/env de processo filho (grep + testes de unidade dos caminhos de erro).
- **SC-004**: Suítes existentes verdes sem regressão (spec 009: ready path com env presente inalterado; mock `?mock=1&setup=1` continua determinístico) + axe 0 violações na superfície nova.
- **SC-005** *(tranche 2)*: remote OAuth de exemplo criado pela GUI sem terminal e sem colar segredo, com abandono e porta ocupada tratados.

## Assumptions

- O spike-gate de ownership (T001) roda **antes** de qualquer comportamento de spawn virar shipped: candidatos são unidade `systemd --user` gerada pela GUI (primeira) e filho supervisionado (só com prova equivalente de órfão/porta/parada/singleton). Se nenhum passar, o núcleo volta a shape neste ciclo em vez de nascer inseguro.
- A versão pinada inicial é a última estável upstream verificável na data da implementação (checksum lido de `SHA256SUMS` oficial no spike, depois commitado como constante); o binário pinado fala a shape de contrato que o spike medir contra daemon real, e a seleção derivada dessa medição fica registrada no código.
- Tranche 2 (wizard OAuth, FR-007/SC-005) entra em ciclo seguinte sob esta mesma spec, com `converge.md` append-only registrando a fronteira entre tranches; o ciclo atual fecha o núcleo (binário+credencial+daemon+autofill de presença/nomes já shipped).
- A raiz única da credencial é a raiz shipped (env ou padrão por usuário); a divergência com o texto constitucional `.tokens/` é pré-existente e não é alargada por esta spec (escrever nas duas é proibido).

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- **Appetite**: large (budget do assess) fatiado em duas tranches; este ciclo entrega o núcleo (T001–T008).
- **Fora de escopo**: elevação GUI de distro (DEFER item 3), binário embutido no pacote (DEFER item 4), autofill de parâmetros/valores (REJECT item 8), colar token primário (AVOID item 10), wizard bloqueante (AVOID item 11).
- **R1**: executado sob `Verdict: go` (estreito/condicional, Option A) em `.specify/assessments/zero-terminal-setup-ui/decision.md`.
