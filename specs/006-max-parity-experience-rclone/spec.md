# Feature Specification: Ações de paridade sobre primitivas reais (cópia para local, transferências, cota gated)

**Feature Branch**: `feature/124-parity-actions`

**Created**: 2026-12-12

**Status**: Draft (R1 `go` para a Option B em `.specify/assessments/max-parity-experience-rclone/decision.md`, ciclo de assess 2026-12-12; gatilho do operador: bloco `go:` reenviado + disparo 80/20 ciclo 124)

**Input**: especificar somente a fatia Linux ADAPT da Option B do assess de paridade máxima — baixar cópia de arquivo para um local escolhido, acompanhar transferências/trabalhos no painel (parar rotulado como parar) e ver cota do remote quando o backend expõe, estendendo o link público com validade somente onde o backend provar honrá-la. Fora de escopo: pin "sempre neste dispositivo", liberar espaço por arquivo, share por pessoa/senha, pausa/retomada, motor de sync contínuo operado pela GUI, conta/busca indexada/web, versões/atividade/lixeira genéricas (DEFER), superfícies Windows/macOS/Android (DEFER por venue), daemon/tray novo.

## User Stories & Testing

### User Story 1 - Baixar cópia de um arquivo para um local escolhido (Priority: P1)

Um usuário com o app aberto seleciona um arquivo do mount no Dolphin ou Nautilus, escolhe "Baixar cópia para…", escolhe o destino **no aplicativo** (nunca no plugin) e recebe o arquivo copiado no destino, com o progresso acompanhável no painel, sem abrir terminal nem expor credencial ao gerenciador.

**Why this priority**: é a ação de menu familiar aos clientes de nuvem que já tem primitiva real e provada no backend (`operations/copyfile`) e elimina a troca de contexto para CLI/GUI web; o destino no app mantém o canal verbo+paths e o orçamento de menu intactos.

**Independent Test**: com o app rodando contra `rcd` de laboratório e um mount projetado, invocar o verbo pelo canal do manager em sandbox (Xvfb/container), escolher o destino no picker do painel, e conferir o arquivo no destino local + o trabalho correspondente no painel; cancelar o picker não executa cópia alguma.

**Acceptance Scenarios**:

1. **Given** app aberto, arquivo dentro de mount configurado e backend com cópia suportada em cache, **When** o usuário escolhe "Baixar cópia para…" e confirma um destino fora das raízes de mount, **Then** o arquivo é copiado para o destino via RC autenticado no app e a conclusão é visível sem erro.
2. **Given** o picker aberto, **When** o usuário cancela, **Then** nenhuma cópia é disparada e nenhum estado muda.
3. **Given** arquivo fora de qualquer mount ou cache frio/sem feature, **When** o menu é montado, **Then** a ação não aparece (ou aparece desabilitada, conforme o canal) e nenhuma consulta RC é emitida na montagem.
4. **Given** o app fechado, **When** o usuário abre o menu no manager, **Then** nenhuma ação nova aparece — emblemas e ações da spec 005 seguem como hoje.

### User Story 2 - Acompanhar transferências e parar um trabalho no painel (Priority: P2)

Um usuário com uploads/downloads em curso abre o painel e vê os trabalhos ativos/recentes com nome, percentual/bytes quando o daemon fornece e estado; pode parar um trabalho específico — rotulado sempre como **Parar**, nunca como pausar/retomar — e o painel nunca apresenta transferências vencidas como atuais.

**Why this priority**: substitui o acompanhamento por terminal/`core/stats` cru pela superfície que o produto já mantém (stores single-flight, limpeza de estado em falha), usando primitivas reais de jobs/stats sem prometer pausa que o backend não tem.

**Independent Test**: contra fake RC com fixtures de stats/jobs e contra `rcd` de laboratório com transferência real, conferir a lista no painel, parar um trabalho fixture e observar o estado convergindo; derrubar o backend e observar o painel limpar os valores apresentados (nunca stale-como-atual).

**Acceptance Scenarios**:

1. **Given** uma transferência em curso com nome/percentual no stats do daemon, **When** o painel está visível, **Then** o trabalho aparece com esses dados dentro do ciclo de atualização da superfície.
2. **Given** um trabalho listado, **When** o usuário escolhe parar, **Then** somente aquele trabalho é parado e a lista converge sem rotular a ação como pausa/retomada em nenhuma superfície.
3. **Given** falha do backend, **When** a atualização falha, **Then** os trabalhos apresentados são limpos (comportamento já exigido dos stores atuais), sem apresentar valor antigo como atual.

### User Story 3 - Ver a cota do remote e a validade do link somente quando provadas (Priority: P3)

Um usuário vê, por remote, total/usado/livre quando o backend expõe cota; para remotes sem a feature, vê indisponibilidade explícita. Ao copiar link público, só vê validade associada quando houver prova registrada de que o backend honra expiração — caso contrário, o comportamento shipped (URL sem metadados de validade) permanece intocado.

**Why this priority**: cota e validade são vocabulário familiar de OneDrive/Drive, mas só são honestos gated por feature do backend; sem prova, qualquer número ou prazo seria fabricado.

**Independent Test**: fixtures de laboratório com backend expondo `About` vs. sem a feature: números só no primeiro; link com backend que prova suporte a expire rotula validade, backend sem prova nunca rotula (busca textual) e nunca pede expiração.

**Acceptance Scenarios**:

1. **Given** remote com feature `About` em cache, **When** o painel lista remotes, **Then** total/usado/livre/(trashed/objetos quando fornecidos) são exibidos da resposta autenticada.
2. **Given** remote sem `About`, **When** o painel lista remotes, **Then** a cota aparece explicitamente indisponível — nenhum número é derivado, cacheado de outra fonte ou herdado de consulta anterior.
3. **Given** backend sem prova de suporte a expiração, **When** o usuário copia link, **Then** nenhuma expiração é pedida nem rotulada; **Given** prova registrada, **Then** a validade pedida e rotulada é exatamente a provada.

### Edge Cases

- Destino escolhido dentro de uma raiz de mount: a cópia local **não** pode mirar o próprio mount (laço origem=destino) — o picker rejeita destinos sob raízes de mount com mensagem fixa, sem disparar RC.
- Destino já existente: nenhuma sobrescrita silenciosa; o picker exige confirmação explícita de substituição antes de qualquer chamada de cópia.
- Seleção é pasta (não arquivo): a ação de cópia desta spec não aparece para diretórios (cópia recursiva é trabalho futuro próprio, não atalho desta fatia).
- Parar um trabalho já concluído entre a listagem e o clique: erro fixo sem segredo; a lista converge na atualização seguinte.
- Stats/Jobs ausentes no daemon em uso (resposta sem os campos): a superfície mostra indisponível explícito, nunca zeros inventados como medida.
- Menu montado com cache frio de capacidades: ações novas ausentes/desabilitadas como na spec 005 — nunca sondar rede para montar o menu.
- Picker aberto e app perdendo conexão com o RC: cancelar/fechar o picker não deixa cópia parcial rotulada como concluída; erro fixo no painel.

## Requirements

### Functional Requirements

- **FR-001**: O broker existente (spec 005) DEVE crescer somente por verbos nomeados nesta spec, mantendo tabela fixa allow-listada, payload só com verbo+paths canônicos, contenção por raiz de mount antes de qualquer RC e erros fixos sem detalhes internos. Nenhum campo de credencial, endpoint ou segredo cruza o socket em nenhuma direção — inclusive no verbo novo de cópia, cujo destino é escolhido **no app**, nunca transmitido pelo plugin.
- **FR-002**: A ação "Baixar cópia para…" DEVE ser gated pela capacidade do backend lida **em cache app-side** (nunca sondada na montagem do menu; cache frio vale como ausente/desabilitada, conforme o canal), nos mesmos dois gerenciadores e namespaces da spec 005 (Dolphin por plugin de ações; Nautilus por `MenuProvider` somente no namespace Nautilus; Nemo/Caja seguem sem itens novos).
- **FR-003**: Ao ativar a ação, o plugin envia somente verbo+paths; o **destino é escolhido no aplicativo** (picker próprio do painel, sem dependência nova de runtime): cancelar é no-op sem RC; destino sob raiz de mount é rejeitado com mensagem fixa antes de qualquer chamada; destino existente exige confirmação explícita de substituição no picker.
- **FR-004**: Nenhuma tarefa de UX da cópia começa antes do spike registrado (T001) provar o caminho do picker por shell dentro do orçamento de menu (construção ≤ ~100 ms só de cache, zero RC na montagem). Se um chooser nativo do shell for provado viável dentro desse orçamento, ele pode substituir o picker do app por decisão registrada no implement; caso contrário, vale o picker do app (FR-003) como comportamento especificado.
- **FR-005**: A cópia DEVE executar app-side via RC autenticado sobre o transporte validado existente, de forma assíncrona quando o backend suportar (trabalho acompanhável na US2); conclusão aparece na superfície de transferências, e falha volta como mensagem fixa sem URL parcial, sem segredo e sem caminho interno além do necessário à ação do usuário.
- **FR-006**: O painel DEVE listar trabalhos/transferências a partir das primitivas de stats/jobs do daemon (nome, percentual e/ou bytes, estado — somente o que a resposta fornecer; leitura dos campos de taxa registrada em `converge.md`, ciclo 172), com atualização single-flight no padrão dos stores atuais e **somente enquanto a superfície estiver visível**: nenhum poll de transferências em background, e falha de atualização limpa os valores apresentados (nunca apresenta stale como atual).
- **FR-007**: Parar um trabalho DEVE ser ação explícita rotulada **Parar**; nenhuma superfície DEVE rotular ou oferecer pausar/retomar, e nenhuma cópia ou transferência promete retomada byte-level.
- **FR-008**: A cota por remote DEVE ser obtida da primitiva `about` do backend somente quando a feature correspondente estiver presente no cache de capacidades; o painel exibe total/usado/livre e trashed/objetos quando fornecidos, e indisponibilidade explícita quando a feature falta — sem derivar número de qualquer outra fonte e sem polling por arquivo ou por menu.
- **FR-009**: A extensão de expiração do link público DEVE pedir e rotular validade **somente** com prova registrada, por backend, de que a expiração é honrada (probe nomeado na plan/implement); sem essa prova, o comportamento shipped permanece byte-a-byte: nenhuma expiração pedida, nenhum rótulo de validade em qualquer superfície.
- **FR-010**: Esta feature NÃO adiciona: rotulagem/ação de pin, liberar-espaço/evict, share por pessoa/senha, pausa/retomada, busca indexada, daemon/tray, backend/conta nova, nem chaves de `Preference` novas. O destino da cópia não é persistido entre usos; caches de capacidades/jobs/cota são efêmeros de runtime nos moldes existentes.
- **FR-011**: Toda mutação nova (copiar, parar) exige gesto explícito do usuário; nenhum poll, projeção ou item de menu executa mutação em background. Erros novos usam o padrão de strings fixas livres de segredo das superfícies existentes.

### Key Entities

- **CopyRequest**: verbo+paths vindos do plugin + destino escolhido só no app; nunca carrega credencial nem viaja do plugin para o app com o destino.
- **TransferJobView**: snapshot exibível de um trabalho/transferência (identificador opaco do daemon, nome, percentual/bytes quando fornecidos, estado) — copiar e parar são gestos sobre ele, nunca sobre o shell.
- **RemoteQuotaSnapshot**: total/usado/livre/(trashed/objetos) de um remote quando a feature existe; ausência da feature é estado explícito, não zero.
- **Capability cache (estendido)**: features por remote além de `PublicLink` (cópia, jobs/stats, about, expiração provada) alimentadas fora do caminho de menu, com a mesma disciplina de cache frio = desabilitado da spec 005.

## Success Criteria

- **SC-001**: Nos labs dos dois managers, a cópia executa sobre o mount de laboratório (`rcd`+projeção; FUSE real permanece `[NV]`) e o arquivo aparece no destino escolhido no app; cancelar o picker executa zero cópias (inspeção visual + contador no fake).
- **SC-002**: Montagem de menu das ações novas dentro do orçamento shipped (só cache; ≤100 ms medido em lab) com **zero** chamadas RC durante a montagem (asserção por contador), como no SC-005 da spec 005.
- **SC-003**: O painel exibe nome/percentual de fixture de stats igual ao fornecido; parar um trabalho fixture o encerra na fixture; **zero** ocorrências de rótulo de pausa/retomada nas superfícies (busca textual nos artefatos entregues).
- **SC-004**: Cota exibe os números da fixture de `about` somente no backend com a feature; no backend sem a feature, exibe indisponível e nenhum número — inclusive após uma consulta bem-sucedida anterior a outro remote (sem herança entre remotes).
- **SC-005**: Sem prova de expiração por backend, zero pedidos expiração e zero rótulos de validade (busca textual + contador no fake); com prova fixture, somente a validade provada é pedida e rotulada.
- **SC-006**: Suítes existentes (domínio/infra/crate Tauri/Python) sem regressão, gate completo verde nos dois workspaces e no `verify.sh`, e grep de higiene sem literal de credencial/endpoint/token em `shell_integration/`.

## Assumptions

- O app aberto continua pré-condição das ações de gerenciador, como na spec 005; picker, painel de transferências e cota vivem no app.
- Os endpoints novos (copyfile, jobs/stats, about) existem na doc primária do rclone acessada em 2026-12-12, mas o comportamento deles **no daemon que o produto serve** é premissa a validar no implement com `rcd` real — até lá, `[NV]` por endpoint/backend, nunca fato.
- O formato de status por arquivo segue o contrato existente (fork hoje, upstream `[NV]`) — esta spec não congela nenhum dos dois.
- Demanda: premissa do operador registrada no assess (NC-2 residual `[NV]` de frequência); nenhum sucesso desta spec depende de telemetria, que é anti-meta vigente.
- Nemo/Caja seguem emblem-only nesta fatia, como na spec 005; entregas por plataforma além de Dolphin/Nautilus são fases próprias com assess dedicado.
