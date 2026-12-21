# Feature Specification: Histórico de transferências, reset de stats e desmontar tudo

**Feature Branch**: `016-transfer-history`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/transfer-history/decision.md` (`Verdict: go`, recorte A) + sonda ao vivo do fork.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver o que já terminou (Priority: P1)

Quem acompanha cópias longas vê, além do "agora", a lista das transferências concluídas do daemon (nome, tamanho, desfecho), sem que elas sumam quando terminam.

**Why this priority**: é o valor mínimo: o painel hoje só mostra o presente.

**Independent Test**: após uma transferência terminar, ela aparece no histórico com os dados de `core/transferred`; sem tráfego, a seção aparece vazia e honesta.

**Acceptance Scenarios**:

1. **Given** o daemon com transferências concluídas, **When** o painel atualiza, **Then** o histórico lista os itens com nome, tamanho e desfecho.
2. **Given** nenhuma transferência concluída, **Then** o histórico aparece vazio, sem números inventados.
3. **Given** `core/transferred` indisponível, **Then** a seção degrada sem erro visível nem histórico falso.

---

### User Story 2 - Zerar os contadores do daemon (Priority: P2)

Quem terminou uma leva de cópias zera os contadores do daemon pela UI, após confirmação, em vez de reiniciar o processo.

**Why this priority**: barato e fecha a dor de contadores acumulados.

**Independent Test**: confirmar o reset chama `core/stats-reset` uma vez e a UI reflete os contadores zerados; cancelar não chama nada.

**Acceptance Scenarios**:

1. **Given** o painel aberto, **When** o usuário confirma "zerar contadores", **Then** exatamente uma chamada a `core/stats-reset` acontece e o painel atualiza.
2. **Given** a confirmação aberta, **When** o usuário cancela, **Then** nenhuma chamada acontece.

---

### User Story 3 - Desmontar tudo (Priority: P3)

Quem vai fechar o daemon desmonta todos os remotes com uma ação confirmada, em vez de repetir remote a remote.

**Why this priority**: conveniência de alto impacto mas destrutiva em relação aos mounts; exige confirmação.

**Independent Test**: confirmar chama `mount/unmountall` uma vez e os remotes aparecem desconectados após o refresh; cancelar não chama nada.

**Acceptance Scenarios**:

1. **Given** mounts ativos, **When** o usuário confirma "desmontar tudo", **Then** uma chamada a `mount/unmountall` acontece e a lista reflete o resultado.
2. **Given** nenhum mount, **When** o usuário aciona, **Then** a ação é inofensiva e informada.
3. **Given** a confirmação, **When** o usuário cancela, **Then** nada é desmontado.

---

### Edge Cases

- `core/transferred` com itens sem nome ou campos estranhos → item omitido, nunca inventado.
- Números não seguros ou negativos no payload → seção degrada.
- Reset/unmountall com erro do RC → mensagem fixa, sem segredo, e o painel não finge sucesso.
- `mount/unmountall` com o broker/status dependentes → o refresh existente invalida os status.
- Jobs do daemon (`/job/list`) → fora desta fatia (invariante do ALVO).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O painel DEVE exibir o histórico de transferências concluídas lido de `core/transferred`.
- **FR-002**: Cada item DEVE mostrar só campos reais do daemon (nome, tamanho, desfecho); item incompleto é omitido, nunca preenchido.
- **FR-003**: Zerar contadores DEVE exigir confirmação explícita e chamar `core/stats-reset` exatamente uma vez por confirmação.
- **FR-004**: Desmontar tudo DEVE exigir confirmação explícita e chamar `mount/unmountall` exatamente uma vez por confirmação.
- **FR-005**: Após reset/unmountall, o painel DEVE atualizar pelo caminho de refresh existente (sem estado paralelo).
- **FR-006**: Endpoint indisponível ou payload inválido NÃO DEVE produzir histórico falso nem erro cru na UI.
- **FR-007**: Esta fatia NÃO DEVE consultar `/job/list`; a listagem de jobs fica separada com gatilho nomeado.
- **FR-008**: Nenhum segredo ou credencial DEVE cruzar a UI; erros do RC viram mensagens fixas.
- **FR-009**: Nenhum estado DEVE ser persistido localmente; o daemon é a verdade.

### Key Entities

- **Item do histórico**: nome, tamanho, desfecho e origem (`fs` quando anunciado).
- **Snapshot do histórico**: lista validada dos itens concluídos.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: O histórico exibido é igual ao payload de `core/transferred` (teste de contrato).
- **SC-002**: Reset e unmountall fazem zero chamadas sem confirmação e exatamente uma com confirmação (teste de store).
- **SC-003**: Endpoint indisponível → zero erro visível e zero item inventado (teste de componente/store).
- **SC-004**: Nenhum número negativo ou não seguro chega à UI (teste do validador).

## Assumptions

- O fork pinado expõe `core/transferred`, `core/stats-reset` e `mount/unmountall` (sondado ao vivo `[EV]`); daemons sem eles degradam.
- O refresh existente do painel reflete o resultado de reset/unmountall.
- A confirmação usa o mesmo padrão de diálogo do app.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `transfer-history` (`Verdict: go` condicional). O item "jobs" da fila #4 fica separado por causa do invariante do `/job/list`.
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
