# Feature Specification: Limitador de banda em runtime

**Feature Branch**: `022-bwlimit`

**Created**: 2026-12-22

**Status**: Draft

**Input**: Handoff de `.specify/assessments/bwlimit/decision.md` (`Verdict: go` condicional, C+A runtime-only).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver e aplicar um limite de banda (Priority: P1)

Quem está saturando a rede vê o limite atual do daemon e aplica um novo (bytes/s binário, `UP:DOWN` ou `off`) sem reiniciar nada.

**Why this priority**: é o valor inteiro da feature: um input + leitura.

**Independent Test**: abrir o painel mostra o `rate` atual; aplicar `1M` mostra o retorno canônico do daemon.

**Acceptance Scenarios**:

1. **Given** o painel aberto, **When** ele carrega, **Then** uma única consulta a `core/bwlimit` mostra o rate atual.
2. **Given** um rate válido digitado, **When** o usuário aplica, **Then** exatamente uma chamada com o rate acontece e o retorno canônico é exibido.
3. **Given** o método não anunciado pelo daemon, **Then** o controle aparece desabilitado com motivo.

---

### User Story 2 - Validação local estrita (Priority: P2)

O usuário recebe erro local claro para rate inválido, em vez de erro Go cru do daemon.

**Why this priority**: o daemon devolve erro cru; a UI deve validar antes.

**Independent Test**: `abc`, `1M:2M:3M` e vazio são rejeitados sem chamada; `1M`, `1M:2M`, `off` e `10k:off` são aceitos.

**Acceptance Scenarios**:

1. **Given** um rate inválido, **When** o usuário aplica, **Then** zero chamadas e uma mensagem local fixa.
2. **Given** um rate válido, **Then** a chamada usa o texto normalizado.

---

### User Story 3 - Escopo honesto e sem persistência (Priority: P3)

O controle diz que o limite é global do daemon e vale até reiniciar, sem se confundir com a cota por remote.

**Why this priority**: o efeito é global; o rótulo evita a interpretação errada.

**Independent Test**: o painel exibe o rótulo global e o aviso de runtime; nenhum arquivo é gravado.

**Acceptance Scenarios**:

1. **Given** o painel, **Then** o rótulo "afeta todos os mounts e transferências deste daemon" aparece junto do controle, separado da cota.
2. **Given** um limite aplicado, **Then** o aviso "vale até o daemon reiniciar" aparece e nada é persistido.

---

### Edge Cases

- `off` → campos em `-1`: exibir "sem limite", nunca número negativo cru.
- Rate com espaços → trim antes de validar.
- Daemon antigo sem `core/bwlimit` → desabilitado (mapa de capacidades), nunca erro.
- Falha do daemon ao aplicar → mensagem fixa e o valor anterior continua exibido.
- Sem polling: a consulta é ao abrir e após aplicar.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O painel DEVE consultar `core/bwlimit` ao abrir (uma vez) e exibir o rate atual.
- **FR-002**: Aplicar DEVE chamar `core/bwlimit` com o rate informado e exibir o retorno canônico (`rate`, `bytesPerSecond{,Tx,Rx}`).
- **FR-003**: O rate DEVE ser validado localmente (sufixos binários `B|K|M|G|T|P`, `UP:DOWN`, `off`), sem exibir erro Go cru.
- **FR-004**: O controle DEVE ser rotulado como global do daemon, separado da cota por remote.
- **FR-005**: O limite DEVE ser runtime-only, com o aviso "vale até o daemon reiniciar"; nenhuma chave persistida.
- **FR-006**: O painel NÃO DEVE pollar o limitador no ciclo de 2 s.
- **FR-007**: O controle DEVE consultar o mapa de capacidades (`core/bwlimit`) antes de aparecer habilitado.
- **FR-009**: Nenhum segredo DEVE cruzar a operação; erros do RC viram mensagens fixas.

### Key Entities

- **Estado do limitador**: rate textual + bytes/s (total, Tx, Rx).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Ao abrir, exatamente uma consulta (teste de store).
- **SC-002**: Rate inválido → zero chamadas ao daemon (teste de validação).
- **SC-003**: Rate válido → exatamente uma chamada com o texto normalizado (teste de store).
- **SC-004**: Nenhum poll do limitador no intervalo de 2 s (teste fixa zero).
- **SC-005**: Nenhuma persistência (o store não grava arquivo).

## Assumptions

- O fork expõe `core/bwlimit` (sondado ao vivo; ver `sources/`).
- O rate do RC é bytes/s binário e o retorno canônico é o do daemon.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `bwlimit` (`Verdict: go` condicional, já terminal em 2026-12-20).
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
