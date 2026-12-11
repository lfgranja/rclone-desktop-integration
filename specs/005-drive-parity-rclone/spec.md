# Feature Specification: Ações lite no gerenciador via broker local (refresh + link público)

**Feature Branch**: `feature/103-drive-parity-specify`

**Created**: 2026-12-11

**Status**: Draft (R1 `go` estreito/condicional em `.specify/assessments/drive-parity-rclone/decision.md`, ciclos 100–101; gatilho do operador: bloco `go:` reenviado + disparo v5)

**Input**: especificar somente a Option B revisada do assess: no Dolphin e no Nautilus, o usuário executa "atualizar listagem" e "copiar link público" (quando o backend suporta) sobre arquivos de um mount rclone, via broker no app — sem pin, sem liberar espaço, sem share por pessoa, sem promessa de expiração, sem daemon novo. Fora de escopo também: download-com-chooser (DEFER), versões/atividade/lixeira (DEFER), motor de sync contínuo, conta/busca/cota, Windows/macOS/Android.

## User Stories & Testing

### User Story 1 - Atualizar a listagem a partir do gerenciador (Priority: P1)

Um usuário com o app aberto seleciona uma pasta/arquivo do mount no Dolphin ou Nautilus, escolhe "Atualizar listagem" no menu de contexto e vê o estado convergir com o painel, sem abrir terminal nem painel.

**Independent Test**: com o app rodando contra `rcd` de laboratório e um mount projetado, invocar a ação pelo canal do manager em sandbox (Xvfb/container) e conferir no manager e no painel o mesmo estado pós-refresh.

**Acceptance Scenarios**:

1. **Given** app aberto e arquivo dentro de um mount configurado, **When** o usuário escolhe atualizar, **Then** a listagem do diretório é relida do remoto e a projeção republica (nova geração) antes de qualquer pintura nova.
2. **Given** arquivo fora de qualquer mount, **When** o menu é montado, **Then** a ação não aparece (ou aparece desabilitada, conforme o canal) e nenhuma consulta RC é emitida.
3. **Given** o app fechado, **When** o usuário abre o menu no manager, **Then** nenhuma ação do broker aparece — o comportamento dos emblemas atuais não muda.

### User Story 2 - Copiar link público quando o backend suporta (Priority: P2)

Sobre um arquivo cujo backend anuncia suporte a link público, o usuário escolhe "Copiar link público", recebe a URL na área de transferência e nunca vê promessa de expiração associada.

**Independent Test**: backend de laboratório com `PublicLink` ativo vs. backend sem a feature (ex.: local): ação visível/copiável só no primeiro; nenhum rótulo ou campo de expiração em nenhuma superfície.

**Acceptance Scenarios**:

1. **Given** backend com link público suportado, **When** o usuário copia, **Then** o app obtém/cria o link via RC autenticado e a URL chega ao plugin só para a área de transferência do mesmo usuário.
2. **Given** backend sem suporte, **When** o menu é montado, **Then** a ação não copia nada nem finge suporte.
3. **Given** falha do backend ao criar o link, **When** o erro volta, **Then** o usuário vê mensagem fixa sem URL parcial, sem segredo e sem caminho interno.

### User Story 3 - Nada muda quando o broker não está no caminho (Priority: P3)

Panel, emblemas e preferências seguem exatamente como hoje quando o app fecha, o manager não tem o plugin novo ou a ação não é usada.

## Requirements

### Functional Requirements

- **FR-001**: O app DEVE escutar um broker local em socket Unix sob `$XDG_RUNTIME_DIR/rclone-desktop-integration/` (diretório `0700`, socket do mesmo dono), com início/fim atados ao ciclo de vida do app. Nenhum daemon, tray ou autostart NOVO é criado por esta feature.
- **FR-002**: O protocolo do broker DEVE ser uma tabela fixa de verbos (`MENU_ITEMS`, `REFRESH`, `PUBLICLINK`) com paths canônicos; verbo desconhecido, path fora das raízes de mount ou payload malformado recebem erro fixo sem detalhes internos. Nenhum campo de credencial, endpoint ou segredo cruza o socket em nenhuma direção.
- **FR-003**: A aplicação dos verbos DEVE ser mediada pelo app: allow-list de verbos + contenção por raiz de mount (validador existente) antes de qualquer chamada RC; a resolução de credencial (`credential_ref`, store `0600`) permanece só no app, e o RC upstream (all-or-nothing) nunca é exposto ao plugin.
- **FR-004**: `REFRESH` DEVE reler a listagem do diretório contendo a seleção via RC e republicar a projeção na mesma geração lógica do ciclo de status seguinte; é idempotente e seguro repetir.
- **FR-005**: `PUBLICLINK` DEVE ser gated pela feature `PublicLink` do backend, lida de `operations/fsinfo` **em cache app-side** (nunca sondada na montagem do menu); sem a feature, a ação não é executável — ausente ou desabilitada conforme o canal (nunca finge suporte). Cache frio na montagem do menu vale como ausente/desabilitada: nunca sondar a rede para montar o menu; a derivação path→(fs/remote, diretório) vem do mapeamento de mounts já conhecido do app, e o refresh do cache acontece fora do caminho do menu (partida do broker, ação REFRESH, TTL) — nunca por clique de menu.
- **FR-006**: Nenhuma superfície DEVE rotular expiração de link (nem prazo, nem "sem expiração"): a URL é copiada sem metadados de validade, porque nenhum sinal upstream prova que o backend honra `expire`.
- **FR-007**: O Dolphin DEVE receber a ação por plugin in-process de ações de item (`kf6/kfileitemaction`), com construção de menu só a partir de cache (projeção + capacidades), orçamento de montagem compatível com os precedentes shipped (ordem de 100 ms, nunca rede/RC no caminho), e ativação enviando somente verbo+paths. A entrega desse plugin segue a rota de payload **por caminho** já existente do Dolphin (não embutida) — limitação declarada.
- **FR-008**: O Nautilus DEVE receber a ação por `MenuProvider` na extensão Python existente: itens montados do cache via broker, `sensitive` conforme o sinal do servidor, ativação enviando somente verbo+paths; a extensão continua sem ler credencial nem falar com o rclone; o `MenuProvider` registra-se **somente no namespace Nautilus** (a seleção por namespace já existente decide) — Nemo/Caja mantêm só `InfoProvider`, sem itens de menu novos.
- **FR-009**: Com o app fechado, os canais in-process NÃO mostram as ações (comportamento shipped); emblemas/projeção seguem as regras atuais de TTL, sem regressão.
- **FR-010**: Esta feature NÃO adiciona chaves de `Preference`, comandos Tauri públicos novos nem estado operacional persistido; o socket e o cache de capacidades são efêmeros de runtime. Texto do painel sobre disponibilidade pode mudar para descrever as ações.
- **FR-011**: Erros de ação DEVEM usar strings fixas livres de segredo/path interno (padrão existente), e nenhuma mutação acontece sem gesto explícito do usuário no menu (nenhum poll/background executa `REFRESH`/`PUBLICLINK`).

### Key Entities

- **Broker**: servidor local do app (socket Unix) que valida verbos/paths e executa via portas existentes de RC.
- **Verbo de ação**: `MENU_ITEMS` (gating/labels do cache), `REFRESH`, `PUBLICLINK` — payload só paths canônicos.
- **Capability cache**: snapshot por remote de features (`PublicLink` etc.) obtido app-side e servido ao menu sem rede.
- **Projeção pós-ação**: republicação da projeção de overlay após refresh, com geração nova (nunca pintar stale como atual).

## Success Criteria

- **SC-001**: Nos labs de sandbox dos dois managers, as duas ações aparecem com o app rodando, executam sobre o mount de laboratório (rcd+projeção; FUSE real permanece `[NV]`) e convergem com o painel (inspeção visual + estado).
- **SC-002**: Com o app fechado, nenhuma ação aparece nos dois managers; emblemas seguem o comportamento atual.
- **SC-003**: Backend sem `PublicLink` (local) nunca expõe cópia de link; backend com suporte copia a URL; **zero** rótulos de expiração em qualquer superfície (busca textual nos artefatos).
- **SC-004**: Grep de higiene: nenhum literal de credencial/endpoint/token nos plugins de shell; suítes existentes (domínio/infra/crate/Python) sem regressão e gate completo verde nos dois workspaces.
- **SC-005**: Montagem de menu dentro do orçamento shipped (caminho de cache; orçamento medido em lab ≤100 ms por construção de menu) sem chamadas RC durante a montagem (asserção por contador no fake de laboratório).

## Assumptions

- O app aberto é pré-condição aceita das ações, como já é dos emblemas (projeção TTL): menus somem com o app fechado.
- O socket fica no diretório de runtime já usado pela projeção efêmera (ADR 0005), com contenção same-UID documentada (modelo de ameaça local existente, não nova promessa).
- Demanda: job demonstrado em outras superfícies + adjacências Linux; demanda explícita de menu no Linux = 0 escopado nas varreduras do assess — transferência `[INF]` validável pós-release, premissa do operador registrada no specify.
- Clarify (R3): 3 perguntas resolvidas a partir das condições do `go` — ver `clarify.md`; nenhuma pergunta nova ao operador neste specify.
