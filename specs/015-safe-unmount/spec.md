# Feature Specification: Unmount seguro com a fila de uploads

**Feature Branch**: `015-safe-unmount`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/safe-unmount/decision.md` (Option B, `go` condicional) + sonda ao vivo do fork.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver o que falta subir antes de desmontar (Priority: P1)

Quem desmonta um remote montado com cache de escrita vê, antes do unmount, quantos uploads ainda estão pendentes (itens e bytes), em vez de descobrir depois que arquivos sumiram.

**Why this priority**: perda silenciosa de dados é a pior falha do produto; o aviso é o valor mínimo entregável.

**Independent Test**: com um remote montado em `vfs-cache-mode=writes` e um arquivo recém-escrito, pedir para desmontar: o aviso aparece com números reais da fila e nada é desmontado antes da escolha.

**Acceptance Scenarios**:

1. **Given** um mount com uploads pendentes, **When** o usuário pede para desmontar, **Then** o aviso mostra itens e bytes pendentes e o unmount só acontece depois de uma escolha explícita.
2. **Given** fila vazia, **When** o usuário desmonta, **Then** o comportamento é o nativo, sem aviso.
3. **Given** fila não observável (cache `off`, daemon antigo ou erro), **When** o usuário desmonta, **Then** nenhum aviso é mostrado e nenhum "tudo salvo" é afirmado - a ausência da fila é honesta.

---

### User Story 2 - Aguardar o dreno com timeout e cancelar (Priority: P2)

No aviso, "Aguardar" acelera a expiração dos itens pendentes e acompanha o progresso; o usuário pode cancelar ou, ao esgotar o timeout, decidir entre continuar aguardando ou desmontar mesmo assim.

**Why this priority**: o aviso sem dreno obriga o usuário a escolher entre esperar no escuro e desmontar perdendo dados.

**Independent Test**: com um upload em andamento, escolher "Aguardar": a contagem diminui, a UI continua responsiva, e o timeout encerra oferecendo as saídas - nunca um deadlock.

**Acceptance Scenarios**:

1. **Given** o aviso aberto, **When** o usuário escolhe "Aguardar", **Then** o app solicita a expiração dos itens e mostra o progresso por polling.
2. **Given** um upload que não termina, **When** o timeout (padrão 30 s, renovável) expira, **Then** o app oferece "continuar aguardando" ou "desmontar mesmo assim" e para o polling por conta própria.
3. **Given** o dreno em andamento, **When** o usuário cancela, **Then** nada é desmontado e o polling para.

---

### User Story 3 - Desmontar mesmo assim e avisar também na parada do daemon (Priority: P3)

Quem decide desmontar mesmo assim mantém o comportamento nativo (o rclone retoma no próximo run), e o mesmo aviso aparece quando o app vai parar o daemon com uploads pendentes.

**Why this priority**: o escape é obrigatório para nunca bloquear, e a parada do daemon é o outro caminho que derruba uploads.

**Independent Test**: escolher "Desmontar mesmo assim" executa o unmount atual; fechar o app com fila pendente mostra o mesmo aviso antes de parar o daemon.

**Acceptance Scenarios**:

1. **Given** o aviso aberto, **When** o usuário escolhe "Desmontar mesmo assim", **Then** o unmount segue o caminho RC atual.
2. **Given** fila pendente, **When** o usuário confirma parar o daemon no fechamento, **Then** o aviso de unmount seguro aparece antes.
3. **Given** o fechamento que mantém o daemon, **Then** nada muda.

---

### Edge Cases

- `vfs/queue` indisponível na versão do daemon → sem aviso e sem erro visível; o comportamento é o nativo.
- Upload com erro permanente (`tries` alto) → aparece no aviso, mas o dreno não espera por ele além do timeout; o escape sempre existe.
- Corrida final: arquivo fechado depois do último poll → o aviso é advisory e isso é documentado, nunca prometido como garantia.
- Fila que não diminui durante o dreno → timeout, nunca loop.
- Vários mounts no mesmo daemon → o aviso é por remote/mount que está sendo desmontado.
- Remote sem mount gerenciado → sem aviso.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Antes de desmontar um remote montado cujo cache pode ter uploads, o app DEVE consultar a fila e apresentar o aviso quando houver itens ou bytes pendentes.
- **FR-002**: O aviso DEVE mostrar números reais da fila (itens e bytes) por mount; valores estimados ou fabricados são proibidos.
- **FR-003**: O aviso DEVE oferecer "Aguardar", "Desmontar mesmo assim" e "Cancelar"; nenhum unmount acontece sem a escolha explícita.
- **FR-004**: "Aguardar" DEVE solicitar a aceleração da expiração dos itens (por id, melhor esforço) e acompanhar por polling com timeout; a UI permanece responsiva.
- **FR-005**: Ao esgotar o timeout, o app DEVE oferecer continuar aguardando ou desmontar mesmo assim; espera indefinida é proibida.
- **FR-006**: Fila não observável (endpoint ausente, erro ou cache `off`) NÃO DEVE produzir aviso nem afirmar "tudo salvo"; o unmount segue o comportamento nativo.
- **FR-007**: O mesmo aviso DEVE preceder a parada do daemon pelo app, com as mesmas opções.
- **FR-008**: "Desmontar mesmo assim" DEVE preservar o comportamento nativo atual (retomada no próximo run).
- **FR-009**: O polling e o dreno DEVEM ser canceláveis e limitados às chamadas RC documentadas; nenhum estado do mount é alterado fora delas.
- **FR-010**: Nenhum segredo ou credencial DEVE cruzar o aviso; erros do RC viram mensagens fixas.

### Key Entities

- **Fila de uploads**: snapshot por mount com itens (id, nome, bytes, tentativas, uploading) e totais.
- **Sessão de dreno**: mount alvo, início, timeout, último snapshot e desfecho (concluída, expirada, cancelada).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com uploads pendentes, o aviso aparece com itens/bytes iguais ao snapshot da fila (teste de contrato).
- **SC-002**: O dreno nunca ultrapassa o timeout configurado (teste de domínio com relógio injetado).
- **SC-003**: A UI não bloqueia durante o dreno: polling assíncrono e cancelável (teste de componente).
- **SC-004**: Fila indisponível → zero aviso e zero erro visível na UI (teste de componente).
- **SC-005**: "Desmontar mesmo assim" chama o mesmo caminho RC do unmount atual (contrato de chamada fixado em teste).

## Assumptions

- O fork expõe `vfs/queue`, `vfs/stats` e `vfs/queue-set-expiry` (sondado ao vivo); em daemons sem esses métodos a feature degrada para o nativo.
- Timeout padrão de 30 s por rodada de espera, renovável, com cancelamento a qualquer momento.
- O dump não resolve erros permanentes de upload; o escape cobre esse caso.
- O gate da parada do daemon usa o diálogo de fechamento existente.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `safe-unmount` (`Verdict: go`, condicional). Dependência de #3 (mount-options) já resolvida.
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android SAF fora do escopo (sem ponte de fila).
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
