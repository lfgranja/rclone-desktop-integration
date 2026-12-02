# Feature Specification: VFS Observatory — design system e app shell

**Feature Branch**: `002-design-system`

**Created**: 2026-12-01

**Status**: Draft

**Input**: Direção do operador (worktree `feature/028-design-system`): estender o design system MDMV ratificado como **VFS Observatory**, com tokens, CSS base/componentes, shell rail/workspace/aside, espectro e linhas de estado, filtros, painel de remotes, tema claro/escuro e guia vivo em `/design-system`. Sem novas dependências, sem Tailwind, sem mudanças de backend/RC. Acessibilidade WCAG 2.2 AA, alvos de 44 px, foco visível, redundância texto+ícone+cor, movimento reduzido e papéis semânticos.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Shell de operação e tema (Priority: P1)

Um operador abre o VFS Observatory e encontra uma superfície de instrumento: navegação à esquerda, área de trabalho com o resumo do ciclo e lista de arquivos, e um painel lateral com remotes e contexto. A hierarquia é clara, o tema escuro é o padrão operacional e o tema claro é uma escolha persistente. Em qualquer largura, o conteúdo continua legível e alcançável por teclado.

**Why this priority**: sem shell e tokens confiáveis, as demais superfícies não têm onde existir de forma consistente; é o MVP visual que sustenta todos os estados.

**Independent Test**: abrir a aplicação isoladamente, alternar o tema, navegar por Tab a partir do skip link e redimensionar para 1180 px, 820 px e 320 px. Nenhum estado de arquivo, filtro ou remotes precisa estar implementado além do necessário para renderizar o shell.

**Acceptance Scenarios**:

1. **Given** a aplicação aberta em tema escuro padrão, **When** o operador aciona o controle de tema, **Then** a interface muda para o tema claro, o rótulo acessível do controle descreve a nova ação e a escolha permanece após recarregar.
2. **Given** a aplicação em qualquer tema, **When** o operador pressiona Tab no topo, **Then** um link de salto visível aparece e leva ao conteúdo principal; landmarks, títulos e navegação expõem papéis e nomes acessíveis.
3. **Given** uma janela de 1180 px ou menos, **When** o layout reorganiza, **Then** o painel lateral desce sem sobrepor o workspace; em 820 px ou menos, a navegação vira uma faixa superior e nenhum conteúdo essencial desaparece.
4. **Given** uma janela de 320 px, **When** o operador percorre o shell, **Then** o conteúdo permanece utilizável, sem rolagem horizontal da página e sem alvo interativo abaixo de 44 px.

---

### User Story 2 — Visualização do estado canônico (Priority: P2)

O operador vê cada arquivo monitorado com estado, descrição, ícone, cor e — quando aplicável — percentual de upload, além de um espectro da distribuição e filtros por situação. O mesmo vocabulário de dez estados aparece nas linhas, nos chips e no painel de remotes, de modo que ele reconhece o sinal sem decorar cores.

**Why this priority**: é a razão de existir do painel; depende do shell, mas pode ser testada isoladamente com uma fonte de estado controlada.

**Independent Test**: renderizar o painel com um conjunto controlado de arquivos cobrindo os dez estados, aplicar cada filtro e verificar linhas, chips, espectro, percentual, marca de observação antiga e mensagens vazias. Nenhum remote real ou RC é necessário.

**Acceptance Scenarios**:

1. **Given** um arquivo em upload com percentual válido, **When** a linha é exibida, **Then** estado, ícone, rótulo textual e percentual aparecem juntos; percentual ausente, inválido ou fora de 0–100 não é inventado.
2. **Given** um conjunto de arquivos em estados diferentes, **When** o espectro é exibido, **Then** a distribuição tem resumo acessível e legenda textual com contagem, e o estado vazio informa que não há observação.
3. **Given** os filtros "Todos", "Em voo", "Erros" e "Obsoletos", **When** o operador seleciona um filtro, **Then** o chip expõe `aria-pressed`, a contagem corresponde à lista e um resultado vazio explica como voltar.
4. **Given** uma observação marcada como antiga, **When** a linha é exibida, **Then** o marcador "Stale" é textual e não apenas cromático, e o valor não é apresentado como atual.
5. **Given** o painel de remotes em carregamento, erro, vazio ou com itens, **When** o estado muda, **Then** mensagens usam `status`/`alert` apropriados e os itens listados são apresentados como configuração somente leitura.

---

### User Story 3 — Guia vivo do sistema (Priority: P3)

Um mantenedor abre `/design-system` e vê a fonte de verdade visual renderizada pelo próprio produto: cores com função, escala tipográfica, os dez estados canônicos, componentes de operação e princípios. O guia permite alternar o tema, voltar ao observatório e inspecionar o vocabulário que novas telas devem reutilizar.

**Why this priority**: fecha o ciclo de governança visual; é valioso sozinho, mas depende dos tokens, componentes e estados das histórias anteriores.

**Independent Test**: abrir `/design-system` sem dados de produção e verificar que o guia renderiza tokens, dez estados, demos de componentes e princípios com os mesmos componentes do produto, em ambos os temas.

**Acceptance Scenarios**:

1. **Given** a rota `/design-system`, **When** o guia carrega, **Then** há um `h1` único, seções com `h2`, link de retorno ao observatório e controle de tema.
2. **Given** o guia aberto, **When** o operador compara uma amostra de estado/componente com o produto, **Then** ambos usam o mesmo vocabulário visual e os mesmos tokens, sem paleta ou componente paralelo.
3. **Given** o guia em tema claro ou escuro, **When** o operador lê swatches e estados, **Then** cada amostra nomeia o token e nenhum estado depende só da cor.

---

### Edge Cases

- **Lista vazia**: sem paths observados, o painel mostra estado vazio explícito ("Unavailable"/"Nenhum arquivo monitorado") sem simular linhas.
- **Filtro sem resultado**: o painel mantém o filtro selecionado, informa que nada corresponde e oferece caminho de volta; não exibe lista vazia silenciosa.
- **Observação antiga (stale)**: o marcador é textual e visível; o valor não é promovido a atual.
- **Percentual inválido**: `NaN`, infinito, negativo ou acima de 100 não renderiza barra nem número; a linha permanece com estado e descrição.
- **Path longo**: o caminho usa truncamento visual com `title`/texto acessível; não força overflow horizontal da página.
- **Tema claro**: superfícies, bordas, textos e tons de estado continuam legíveis e distinguíveis; o laranja não carrega texto sobre fundo claro sem o tom ajustado.
- **Movimento reduzido**: com `prefers-reduced-motion: reduce`, animações e transições ficam em 1 ms e não há deslocamento/entrada animada.
- **Storage indisponível**: o tema padrão escuro permanece válido e o toggle ainda altera a sessão atual; nenhuma exceção visível.
- **RC/remotes indisponível**: o painel de remotes mostra erro com `role="alert"` e o restante do shell continua utilizável.
- **320 px**: o shell empilha, a telemetria reorganiza e nenhum controle fica abaixo de 44 px ou fora da viewport.
- **Fontes ausentes**: o fallback do sistema preserva hierarquia e legibilidade; a interface não depende de download de fonte.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST centralizar cor, tipografia, espaço, raio, profundidade, movimento e layout em uma camada de tokens única, com tema escuro como padrão e tema claro como variante semântica.
- **FR-002**: Os tokens MUST preservar a marca MDMV: azul `#0077B6` e azul-claro `#38BDF8` conforme o tema, laranja `#F77F00` como acento, Noto Sans para corpo/display e Noto Sans Mono para paths, contadores e dados.
- **FR-003**: A camada base MUST definir reset, superfícies do documento, seleção, scrollbar, foco visível, tipografia base e comportamento de movimento reduzido.
- **FR-004**: A camada de componentes MUST oferecer o vocabulário compartilhado de painel/shell double-bezel, botão, botão de ícone, chip, badge, progresso, métrica, toolbar, estado vazio, divisor e utilitários de acessibilidade.
- **FR-005**: O shell MUST organizar a aplicação em rail de navegação, workspace principal e painel lateral, com landmarks nomeados, um `h1` por tela e colapso responsivo sem perda de conteúdo.
- **FR-006**: O controle de tema MUST alternar entre escuro e claro, atualizar o rótulo acessível, persistir a preferência quando o storage estiver disponível e tolerar sua indisponibilidade.
- **FR-007**: Cada arquivo monitorado MUST exibir estado canônico, descrição, ícone e cor de tom; o percentual MUST aparecer apenas para upload com valor finito entre 0 e 100.
- **FR-008**: O espectro de estados MUST apresentar a distribuição do ciclo com resumo acessível, legenda textual, contagem por estado e mensagem explícita quando não há observação.
- **FR-009**: Os filtros MUST cobrir todos, em voo, erros e obsoletos, expor seleção por `aria-pressed`, refletir contagens e tratar resultado vazio.
- **FR-010**: O painel de remotes MUST representar carregamento, erro, vazio e lista, com mensagens semânticas e itens somente leitura.
- **FR-011**: A interface MUST usar HTML semântico, headings em ordem, landmarks nomeados, skip link, nomes acessíveis em controles de ícone e `aria-hidden` em ícones decorativos.
- **FR-012**: Todo alvo interativo MUST ter no mínimo 44 px na dimensão de toque e foco visível distinto, sem remover o indicador de foco.
- **FR-013**: A interface MUST respeitar `prefers-reduced-motion`, reduzindo animações e transições a duração mínima e evitando movimento essencial.
- **FR-014**: O guia `/design-system` MUST renderizar a fonte de verdade viva com cores/tokens, tipografia, dez estados, componentes de operação e princípios, reutilizando os componentes do produto.
- **FR-015**: A feature MUST NOT introduzir novas dependências, Tailwind, mudanças de backend/RC, novos estados canônicos ou escrita de estado operacional; o tema é a única preferência persistida.
- **FR-016**: A interface MUST atender WCAG 2.2 AA para contraste de texto e componentes não textuais, mantendo redundância texto+ícone+cor em todos os estados.

### Key Entities

- **Token de design**: valor nomeado de cor, tipografia, espaço, raio, sombra, movimento ou layout; tem variante escura e clara quando aplicável.
- **Estado canônico**: um dos dez estados do VFS (`LocalAvailable`, `Uploading`, `PendingUpload`, `Partial`, `RemoteOnly`, `Error`, `Disconnected`, `Unavailable`, `CacheRestarting`, `Unmanaged`), com título, descrição, tom, ícone e ordem estável.
- **Preferência de tema**: escolha `dark`/`light` da sessão, persistida localmente; não é estado operacional.
- **Amostra do guia**: swatch, tipo, estado ou componente demonstrativo que referencia o token/componente real.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% das cores, fontes, espaçamentos, raios, sombras e durações usados pelas folhas de estilo referenciam tokens; nenhuma cor de estado é declarada apenas no componente.
- **SC-002**: O shell é utilizável em 1440 px, 1180 px, 820 px e 320 px, sem rolagem horizontal da página em 320 px e sem sobreposição entre rail, workspace e aside.
- **SC-003**: Os dez estados canônicos renderizam com texto, ícone e tom em 10/10 casos; percentual só aparece em upload válido e marcador stale é textual.
- **SC-004**: 100% dos controles interativos do shell e do guia têm nome acessível, ordem de foco alcançável e alvo mínimo de 44 px; skip link e foco visível funcionam por teclado.
- **SC-005**: Textos e tons de estado atendem contraste AA nos temas escuro e claro; nenhuma informação é transmitida apenas por cor.
- **SC-006**: O guia `/design-system` renderiza 7 swatches de cor, os 10 estados, 3 demos de componentes e 5 princípios usando os mesmos componentes do produto, sem paleta paralela.
- **SC-007**: Com `prefers-reduced-motion: reduce`, transições/animações computadas ficam em 1 ms e nenhuma entrada animada desloca conteúdo.
- **SC-008**: A suíte existente (Vitest SSR/componentes e Playwright e2e) permanece verde e `package.json` não ganha dependências nesta feature.

## Assumptions

- O produto é operado principalmente em desktop/Tauri, com o front-end web renderizado em webview; 320 px é o limite de robustez responsiva, não o alvo principal.
- O tema escuro é o padrão operacional; o tema claro é uma escolha explícita e persistente.
- O estado canônico e o contrato RC já existem e não mudam nesta feature; o painel apenas os apresenta.
- As fontes Noto podem não estar instaladas no ambiente; o fallback do sistema é aceitável desde que a hierarquia permaneça legível.
- Não há capturas visuais nem medição de contraste observadas nesta wave; esses resultados são pendências de verificação, não fatos.
- A divergência entre Tailwind v4 (stack/ADR 0001) e CSS puro (`AGENTS.md:159`) é pré-existente; esta feature não a resolve nem introduz dependência.
