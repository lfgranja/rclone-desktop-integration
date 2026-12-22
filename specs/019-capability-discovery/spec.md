# Feature Specification: Mapa de capacidades do daemon e dos remotes

**Feature Branch**: `019-capability-discovery`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/capability-discovery/decision.md` (`Verdict: go` condicional, Opção A) + sondas ao vivo.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver só o que o daemon pode fazer (Priority: P1)

Quem roda um daemon antigo não vê ações que ele não suporta: a UI consulta o que o daemon anuncia (`rc/list`) e esconde/desabilita o que não existe, com motivo.

**Why this priority**: é o habilitante do #7 e fecha a fonte de botões que só falham.

**Independent Test**: com um daemon que não anuncia `core/transferred`, a seção de histórico não aparece; com um que anuncia, aparece.

**Acceptance Scenarios**:

1. **Given** os métodos anunciados, **When** um painel consulta `supports('core/transferred')`, **Then** recebe falso só quando o daemon respondeu e não anunciou o método.
2. **Given** `rc/list` indisponível, **Then** o mapa fica vazio e tudo se comporta como hoje (fail-open).
3. **Given** o mapa completo, **Then** nenhuma ação é escondida por um método que o daemon anunciou.

---

### User Story 2 - Features por remote (Priority: P2)

Quem abre um remote vê o que aquele fs suporta (`operations/fsinfo`): features e hashes, sem adivinhar.

**Why this priority**: evita ações por backend; habilita o #7.

**Independent Test**: consultar um fs local devolve as features anunciadas; um fs inexistente degrada sem erro cru.

**Acceptance Scenarios**:

1. **Given** um fs válido, **Then** features e hashes anunciados ficam disponíveis para consulta.
2. **Given** falha do fsinfo, **Then** o remote fica "desconhecido" (fail-open) e a UI não esconde nada por isso.

---

### User Story 3 - Consumidores existentes respeitam o mapa (Priority: P3)

Os painéis recentes (histórico de transferências, desmontar tudo, formulário do provedor, perfil de mounts) passam a consultar o mapa em vez de assumir suporte.

**Why this priority**: sem consumidor o mapa é código morto.

**Independent Test**: no mock sem `mount/unmountall`, o botão desmontar tudo não aparece; com o método, aparece.

**Acceptance Scenarios**:

1. **Given** o método ausente, **When** o painel renderiza, **Then** a ação não aparece (ou aparece desabilitada com motivo).
2. **Given** o mapa vazio, **Then** todos os painéis se comportam como hoje.

---

### Edge Cases

- `rc/list` com `commands` vazio → mapa vazio (fail-open), nunca "nada suportado".
- Método com espaços/case estranho → comparação exata pelo `Path` anunciado.
- Daemon que muda de versão durante a sessão → o mapa vale a sessão (sem persistência); refetch explícito quando o app reconecta.
- fsinfo de um remote removido → desconhecido (fail-open).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O app DEVE consultar `rc/list` no início da sessão e montar o conjunto de métodos anunciados.
- **FR-002**: O app DEVE consultar `operations/fsinfo` por remote sob demanda e guardar features/hashes.
- **FR-003**: `supports(method)` DEVE ser fail-open: verdadeiro quando o mapa é desconhecido (vazio) e quando o método foi anunciado.
- **FR-004**: Descoberta indisponível NÃO DEVE esconder nenhuma ação nem produzir erro novo na UI.
- **FR-005**: Nenhuma capacidade DEVE ser afirmada sem anúncio do daemon.
- **FR-006**: Os painéis de histórico de transferências, desmontar tudo, formulário do provedor e perfil de mounts DEVEM consultar o mapa.
- **FR-007**: O mapa NÃO DEVE ser persistido; vale a sessão.
- **FR-008**: Nenhum segredo DEVE cruzar a descoberta; erros do RC viram mensagens fixas.

### Key Entities

- **Mapa de capacidades**: conjunto de métodos RC + features por remote.
- **Feature de fs**: features e hashes anunciados por `fsinfo`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o método ausente, a ação é escondida; com o método presente, visível (teste de componente/store).
- **SC-002**: Mapa vazio → comportamento atual em todos os painéis (teste).
- **SC-003**: O payload de `rc/list` e `fsinfo` é validado antes de entrar no mapa (teste de contrato/validador).
- **SC-004**: Nenhuma chamada a uma ação escondida (teste fixa zero chamadas).

## Assumptions

- `rc/list` e `operations/fsinfo` existem no fork e no stock 1.76.1 (sondados `[EV]`); daemons antigos degradam.
- O mapa por remote usa o prefixo `"<remote>:"` do fs (regra do 015).

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `capability-discovery` (`Verdict: go` condicional).
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
