# Feature Specification: Integração desktop multiplataforma para rclone com overlays e painel de status

**Feature Branch**: `001-rclone-desktop-integration`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "GUI multiplataforma no espírito de OneDrive/Google Drive: overlays de status de cache/upload no gerenciador de arquivos e um painel com o estado por arquivo em Linux, macOS, Windows e Android, com gestão de remotes, acesso seguro ao rclone e funcionamento offline."

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Estado por arquivo no painel de status (Priority: P1)

Usuário com um mount ativo abre o painel e vê, para cada arquivo que consultou recentemente, se ele está disponível localmente, somente remoto, parcial, alterado e aguardando upload, em upload ou em erro — com percentual quando houver transferência em curso. Ele não precisa recorrer à linha de comando nem interpretar respostas brutas do serviço para saber se pode trabalhar offline.

**Why this priority**: é a capacidade que resolve a dor central e é pré-condição de todas as demais: sem um estado confiável e atualizado por arquivo, overlays e integração móvel não teriam o que apresentar.

**Independent Test**: executar o painel isoladamente com uma fonte de status controlada que muda o estado de um arquivo; conferir que o novo estado aparece em até 5 s e que a interface continua responsiva durante a consulta. Nenhum overlay, remote adicional ou dispositivo móvel é necessário para esta validação.

**Acceptance Scenarios**:

1. **Given** um mount ativo com um arquivo em upload a 40%, **When** o usuário abre o painel, **Then** o arquivo aparece com o estado "em upload" e percentual 40%, com atualização para o estado real em até 5 s após a mudança na origem.
2. **Given** um arquivo alterado localmente e ainda não enviado, **When** o usuário consulta o painel, **Then** o estado exibido é "pendente de upload" com o horário da última alteração, sem percentual que sugira transferência iniciada.
3. **Given** uma falha na consulta do estado, **When** o painel tenta atualizar, **Then** exibe "indisponível" com ação de nova tentativa, mantém a interface utilizável e não apresenta o último valor como se fosse atual.

---

### User Story 2 — Overlays de status no gerenciador de arquivos (Priority: P2)

O usuário vê o mesmo estado do painel diretamente nos ícones dos arquivos: no Windows Explorer, no Finder do macOS e no Nemo, Nautilus ou Dolphin no Linux. Assim ele decide sem sair do gerenciador se um arquivo já está disponível localmente ou se ainda depende de upload.

**Why this priority**: entrega a experiência "OneDrive/Google Drive" no fluxo de trabalho real do usuário, mas depende do modelo de estado validado na story P1; por isso vem logo depois dela e antes da gestão e do mobile.

**Independent Test**: instalar apenas a integração com um gerenciador de arquivos de uma plataforma, colocar um arquivo em upload e verificar que o emblema correspondente aparece no gerenciador em até 5 s, sem abrir o painel e sem repetir a consulta para cada arquivo da pasta. Cada plataforma é testável por sua própria suíte de contrato.

**Acceptance Scenarios**:

1. **Given** uma pasta montada aberta no Windows Explorer com um arquivo em upload, **When** a integração está ativa, **Then** o emblema "em upload" e o percentual são exibidos em até 5 s sem varrer novamente todos os arquivos da pasta.
2. **Given** o mesmo arquivo visível no Finder e no painel, **When** seu estado muda para "disponível localmente", **Then** as duas apresentações convergem para o novo estado em até 5 s (p95), sem estado conflitante persistente.
3. **Given** um ambiente Linux sem Nemo, Nautilus ou Dolphin instalados, **When** o usuário inicia a aplicação, **Then** nenhuma integração de ícones é instalada, o usuário é informado da limitação e o painel continua funcional.

---

### User Story 3 — Gestão de remotes e conexão (Priority: P3)

O usuário adiciona, edita, lista, conecta, desconecta e remove seus remotes na interface principal, sem editar arquivos de configuração manualmente e sem expor credenciais. O resultado das operações aparece no painel e alimenta os estados dos arquivos.

**Why this priority**: necessário para que o produto seja utilizável do primeiro launch e para permitir recuperação de falhas de conexão; pode ser entregue e testado depois do consumo de status, pois não altera o modelo de estado.

**Independent Test**: em uma instalação limpa, adicionar um remote apenas pela interface, vê-lo na lista, desconectá-lo e reconectá-lo, verificando que o painel passa a "desconectado" e volta a exibir estados atualizados. Overlays e Android não são necessários.

**Acceptance Scenarios**:

1. **Given** uma instalação sem remotes, **When** o usuário cadastra um remote com configuração válida, **Then** ele aparece na lista, pode ser selecionado como origem de estado e o painel começa a exibir os arquivos em até 5 s.
2. **Given** um remote com credenciais inválidas, **When** o usuário tenta conectá-lo, **Then** a falha é explicada ao usuário sem exibir o segredo e nenhuma conexão não autorizada é estabelecida.
3. **Given** um remote conectado com arquivos em upload, **When** o usuário o desconecta, **Then** o painel passa a exibir "desconectado" e deixa de marcar estados anteriores como vigentes até a reconexão.

---

### User Story 4 — Documentos e estado no Android (Priority: P4)

No Android, o usuário encontra os arquivos dos seus remotes no seletor de documentos do sistema, navega por eles, abre arquivos já em cache e consulta o estado de cache/upload — sem exigir um mount nativo visível ao sistema ou permissões elevadas.

**Why this priority**: cobre a quarta plataforma-alvo com integração real de documentos em vez de adaptar um overlay de desktop; fica por último porque depende da estabilidade do modelo de estado e de validação específica da plataforma móvel.

**Independent Test**: em dispositivo ou emulador Android, abrir o seletor de documentos do sistema, navegar até um remote configurado e conferir que um arquivo em upload mostra seu estado e percentual, e que um arquivo em cache pode ser aberto. Nenhuma das stories anteriores precisa estar presente neste teste além da fonte de estado.

**Acceptance Scenarios**:

1. **Given** um dispositivo Android com provedor de documentos compatível e remote configurado, **When** o usuário abre o seletor de arquivos do sistema, **Then** os arquivos do remote aparecem com o estado atual e os arquivos em cache podem ser abertos sem rede.
2. **Given** um arquivo em upload no Android, **When** o usuário consulta seus detalhes, **Then** o estado e o percentual exibidos coincidem com os do painel em até 5 s.
3. **Given** um dispositivo sem provedor de documentos compatível, **When** o usuário abre a aplicação, **Then** recebe aviso claro de que a navegação de arquivos está indisponível, as demais funções continuam acessíveis e nenhuma tentativa de montagem nativa é feita.

---

### Edge Cases

- **Mount ausente ou indisponível**: ao consultar um mount que não existe mais, o sistema marca os arquivos como "indisponível" com timestamp antigo explicitamente identificado como tal, não exibe o último estado como atual e retenta com intervalo exponencial limitado, sem encerrar a aplicação.
- **Serviço de status não autorizado**: se o endpoint de status recusar a conexão ou exigir credenciais ausentes/inválidas, a sessão é encerrada com mensagem de "acesso não autorizado"; nenhuma credencial é gravada em log, nenhuma conexão é repetida em loop e a configuração de bind não loopback sem autenticação é recusada.
- **Path fora do mount**: arquivos fora de qualquer mount configurado são classificados como "não gerenciado"; nenhuma consulta ao serviço de status é emitida e nenhum emblema é desenhado para eles.
- **Symlink**: o destino é resolvido antes de classificar o arquivo; somente links cujo destino esteja dentro de um mount configurado são gerenciados. Links que apontam para fora do mount são "não gerenciado" e nunca são seguidos para leitura ou exibição de estado.
- **Reset de cache em andamento**: os arquivos afetados entram em estado transitório "cache em reinício", os dados anteriores são invalidados e, ao término, o estado real é exibido em até 5 s; nenhum dado pré-reset é reaproveitado como atual.
- **Conta desconectada**: com a conta do remote desconectada, o painel e os overlays mostram "desconectado", não reaproveitam estados anteriores como vigentes e atualizam em até 5 s após a reconexão.
- **Android sem provedor de documentos**: a navegação de arquivos e a abertura de documentos ficam indisponíveis com aviso específico; gestão de remotes e preferências continuam funcionando e nenhuma montagem nativa ou elevação de privilégio é tentada.
- **Diretório muito grande (≥ 10.000 entradas)**: as consultas são agrupadas e limitadas a no máximo uma por 50 entradas visíveis, evitando uma consulta por arquivo e mantendo o p95 de atualização em até 5 s.
- **Mudança de contrato da origem de status**: se o contrato upstream passar de `local`/`upload`/`bytes` para `status`/`percentage`, a conversão ocorre na camada de acesso; painel, overlays e regras não mudam e a suíte de conformidade continua integralmente aprovada.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST obter todo estado de arquivo por uma única interface de consulta de status, de modo que nenhuma superfície de apresentação acesse a origem do estado diretamente.
- **FR-002**: O sistema MUST representar cada arquivo com um estado canônico dentre: disponível localmente, somente remoto, parcial, pendente de upload, em upload, erro, indisponível, desconectado, cache em reinício e não gerenciado; quando aplicável, o registro MUST conter percentual entre 0 e 100 e o timestamp da última observação.
- **FR-003**: O painel MUST exibir o estado de cada arquivo consultado e atualizar a apresentação em até 5 s (p95) após a mudança na origem.
- **FR-004**: A consulta de status MUST NOT bloquear a interação do usuário com a interface; nenhuma chamada síncrona à origem de estado pode ocorrer no caminho de interação do usuário.
- **FR-005**: Cada integração de gerenciador de arquivos — Windows Explorer, Finder do macOS, Nemo, Nautilus e Dolphin no Linux — MUST apresentar para o mesmo arquivo o mesmo estado canônico do painel, com divergência máxima de 5 s (p95).
- **FR-006**: As integrações MUST atualizar somente as entradas cujo estado mudou e MUST limitar as consultas a no máximo uma requisição por 50 entradas visíveis, sem varredura por arquivo em diretórios com mais de 1.000 entradas.
- **FR-007**: Quando o sistema operacional não oferece mecanismo de overlay disponível, o sistema MUST manter painel e gestão de remotes operacionais e MUST informar ao usuário a limitação.
- **FR-008**: O sistema MUST aceitar ao menos duas formas de contrato de status — a do fork (`paths`/`statuses` com `local`, `upload` e `bytes`) e a proposta upstream (`status`, `percentage` e `vfs/dir-status`) — convertendo ambas para o mesmo modelo canônico, sem alterar painel, overlays ou regras de negócio.
- **FR-009**: A escolha da forma de contrato MUST ser feita por configuração externa à apresentação; a troca de contrato MUST aprovar o mesmo conjunto de casos de conformidade e MUST NOT produzir mudança observável para o usuário.
- **FR-010**: Usuários MUST poder listar, adicionar, editar, remover, conectar e desconectar remotes na interface principal, com o resultado refletido no painel em até 5 s.
- **FR-011**: Toda conexão com o serviço de status MUST ficar restrita a loopback; quando o endpoint for alcançável por terceiros, a conexão MUST ser autenticada, e o sistema MUST recusar qualquer configuração de bind não loopback sem autenticação.
- **FR-012**: O sistema MUST NOT registrar, exibir ou persistir segredos em texto claro em logs, mensagens de erro, relatórios de falha ou arquivos legíveis por terceiros; credenciais MUST ficar em local com permissão restrita ao usuário.
- **FR-013**: Preferências locais MUST ser gravadas de forma atômica em arquivo com permissão equivalente a acesso exclusivo do dono (`0o600`), e o estado operacional — remotes, cache e uploads — MUST NOT ser duplicado nesse arquivo.
- **FR-014**: Para qualquer path fora dos mounts configurados, o sistema MUST classificar o arquivo como "não gerenciado", MUST NOT consultar o serviço de status e MUST NOT desenhar overlay.
- **FR-015**: Para symlinks, o sistema MUST resolver o destino e classificar o arquivo como gerenciado somente se o destino estiver dentro de um mount configurado; links para fora do mount MUST ser "não gerenciado" e MUST NOT ser seguidos para leitura de estado.
- **FR-016**: Quando o mount não estiver disponível, o sistema MUST marcar os arquivos como "indisponível", identificar a última observação como antiga e retentar com intervalo exponencial limitado, sem encerrar a aplicação.
- **FR-017**: Durante reset de cache em andamento, o sistema MUST marcar os arquivos afetados como "cache em reinício", invalidar os dados anteriores e, ao concluir, exibir o estado real em até 5 s.
- **FR-018**: Com a conta ou o remote desconectado, o sistema MUST exibir "desconectado", MUST NOT apresentar estados anteriores como vigentes e MUST atualizar o painel em até 5 s após a reconexão.
- **FR-019**: Quando a origem de status retorna erro ou não responde, o sistema MUST degradar para "indisponível" com ação de nova tentativa e MUST NOT bloquear a gestão de remotes nem a navegação do painel.
- **FR-020**: No Android, o sistema MUST expor arquivos dos remotes por meio do provedor de documentos do sistema, sem exigir mount nativo ou permissões elevadas, permitindo navegar, abrir arquivos em cache e consultar o estado de cache/upload.
- **FR-021**: No Android, quando nenhum provedor de documentos compatível estiver disponível, o sistema MUST informar a indisponibilidade, manter a gestão de remotes e as preferências funcionais e MUST NOT tentar montagem nativa.
- **FR-022**: Em diretórios com pelo menos 10.000 entradas, o sistema MUST coalescer as consultas das entradas visíveis em lotes, manter o p95 de atualização em até 5 s e MUST NOT emitir uma consulta por arquivo.

### Key Entities *(include if feature involves data)*

- **Estado de arquivo**: identifica um arquivo dentro de um mount e registra seu estado canônico, percentual quando aplicável e timestamp da última observação; é a unidade exibida no painel, nos overlays e no provedor de documentos.
- **Remote**: configuração de conexão nomeada, com identificador, tipo, parâmetros não secretos e estado de conexão (conectado, desconectado ou inválido); a origem verdadeira de sua operação permanece no rclone.
- **Ponto de montagem**: associação entre um remote e um caminho local, com indicação de disponibilidade; define o limite usado para classificar paths como gerenciados ou não gerenciados.
- **Apresentação de overlay**: associação entre um arquivo gerenciado e o emblema exibido em uma plataforma; deriva sempre do estado de arquivo, nunca de uma consulta independente.
- **Preferência local**: configuração de interface ou de conexão mantida no dispositivo, distinta do estado operacional e gravada com permissão restrita.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Em cenário com 100 arquivos e pelo menos três repetições, o intervalo entre uma mudança no VFS e a visualização do novo estado no painel e no overlay é de no máximo 5 s no percentil 95.
- **SC-002**: As quatro plataformas-alvo — Linux, macOS, Windows e Android — concluem o fluxo "consultar estado de um arquivo" em ambiente de teste, com os três gerenciadores de arquivos Linux (Nemo, Nautilus e Dolphin) cobertos por testes de contrato; cobertura alvo: 4/4 plataformas e 3/3 gerenciadores.
- **SC-003**: Em cada plataforma desktop, pelo menos 95 de 100 cenários de contrato de overlay exibem o estado correto no emblema dentro do limite de latência, sem falsos positivos para arquivos fora do mount.
- **SC-004**: O mesmo conjunto de 20 casos de conformidade é aprovado integralmente (20/20) com as duas formas de contrato de status suportadas, sem alteração na apresentação observada e sem mudança nas regras de negócio.
- **SC-005**: Em cinco instalações limpas por plataforma, a mediana do tempo entre o início da instalação e a primeira exibição de um estado real de arquivo é de no máximo 10 minutos, com pelo menos 90% das instalações concluídas sem intervenção externa.
- **SC-006**: Na matriz de testes de segurança, 100% das conexões com o serviço de status usam bind loopback e autenticação quando necessário, e uma varredura automatizada encontra zero segredos em logs, mensagens de erro e arquivos do repositório.
- **SC-007**: Em um diretório com 10.000 entradas e 200 entradas visíveis, o p95 de atualização permanece em até 5 s e são emitidas no máximo quatro consultas agrupadas por ciclo de atualização.
- **SC-008**: Os fluxos das stories P1 a P4 passam sem regressão funcional em três execuções consecutivas da suíte de regressão após cada entrega.

## Assumptions

- As decisões de stack são contexto documental, não requisitos de usuário: GUI principal em Tauri v2 com Svelte 5 Runes (ADR 0001); domínio em Rust puro com portas e adaptadores para status, overlays, cliente RC, preferências e autenticação (ADR 0001 e princípio VI da constituição); painel de status em eframe/egui como exceção confinada e não substituto da GUI (ADR 0003).
- O estado operacional pertence ao rclone (configuração e API RC); a aplicação não duplica esse estado em banco local. Preferências ficam em arquivo local com permissão restrita; Postgres é canônico somente em componentes servidor, fora do escopo deste cliente (ADR 0002).
- O contrato de status do mantenedor segue pendente (`[NV]`, issue #8779): a incompatibilidade é tratada como risco carregado e requisito de compatibilidade (FR-008/FR-009, SC-004), não como pré-condição para iniciar.
- Existem versões do rclone com as quais o adaptador de status é compatível; a matriz exata de versões é definida no planejamento e validada pelos testes de conformidade, sem suporte irrestrito implícito.
- O acesso ao RC é equivalente a acesso de shell e permanece em loopback com autenticação; nenhum segredo é armazenado no repositório.
- Em Android, a integração real é o provedor de documentos do sistema; não há mount nativo, root ou sincronização de preferências entre dispositivos nesta entrega.
- A aparência do painel de diagnóstico não precisa ser nativa; a consistência entre os estados exibidos em todas as superfícies é que é observável e testável.
- Não há backend, login de usuário, telemetria de usuário final ou métricas de adoção prévias; os critérios mensuráveis acima usam cenários controlados de teste.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

> Seção aditiva e documental do template do hub: nenhum gate determinístico a lê. O manifesto de contexto é declarativo e opt-in; se for adotado em wave posterior, segue `docs/governance/context-budget-manifest.md` e é validado separadamente. Esta spec não incorpora checklist interno: o registro de qualidade de requisitos vive em `checklists/requirements.md`.
