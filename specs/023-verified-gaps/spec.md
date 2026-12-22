# Feature Specification: Lote de verificação (testes baratos, timeout e2e, registro Dolphin)

**Feature Branch**: `023-verified-gaps`

**Created**: 2026-12-22

**Status**: Draft

**Input**: Handoff de `.specify/assessments/verified-gaps/decision.md` (`Verdict: go` condicional, Opção A) + 4 eixos de pesquisa.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fechar as lacunas de teste baratas (Priority: P1)

Quem mantém o projeto vê os validadores e o controle de banda cobertos por testes unitários/componente/e2e, em vez de só pelo caminho feliz.

**Why this priority**: são as lacunas S das ACRs de 018/021/022; baratas e reduzem falso-verde.

**Independent Test**: os 4 testes novos passam e falham se a regressão que cobrem for reintroduzida.

**Acceptance Scenarios**:

1. **Given** o validador do schema do provedor, **Then** um payload malformado é rejeitado por teste unitário.
2. **Given** os validadores de ferramentas, **Then** payloads hostis são rejeitados.
3. **Given** o controle de banda renderizado (SSR), **Then** `off` aparece como "sem limite", limitado mostra o canônico + Tx/Rx, desconhecido não inventa números e erro vira alerta.
4. **Given** o SPA em mock, **Then** abrir o painel consulta uma vez, aplicar atualiza a linha "Atual" e falha mostra o erro.

---

### User Story 2 - E2E sem depender de servidor aquecido (Priority: P2)

Quem roda o gate localmente não vê o e2e estourar por cold start do Vite.

**Why this priority**: flake recorrente registrado em várias validações.

**Independent Test**: `playwright test` sem servidor prévio passa dentro do timeout novo.

**Acceptance Scenarios**:

1. **Given** nenhum servidor em 4173, **When** o e2e roda, **Then** o webServer sobe dentro do timeout configurado.
2. **Given** um servidor aquecido, **Then** ele é reusado como hoje.

---

### User Story 3 - Registro do Dolphin correto (Priority: P3)

Quem lê o AGENTS.md ou a mídia vê a verdade: lista já provada; temas/outro DE pendentes.

**Why this priority**: registro falso corrói confiança.

**Independent Test**: o texto não lista a visualização em lista como `[NV]`.

**Acceptance Scenarios**:

1. **Given** o registro de conhecidos `[NV]`, **Then** a lista não aparece lá, e sim os temas/outro DE.
2. **Given** a tabela da mídia do Dolphin, **Then** reflete o mesmo.

---

### Edge Cases

- Teste de componente SSR: o painel não executa handlers; cobrir o markup, não o clique (documentado).
- Timeout maior: 120 s cobre a máquina lenta sem mascarar hang prolongado além disso.
- Os testes novos não dependem de fork nem de daemon real (mock/fake).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Adicionar spec unitário do validador do schema do provedor (018-A).
- **FR-002**: Adicionar spec unitário dos validadores do cliente de ferramentas (021-A).
- **FR-003**: Adicionar teste SSR do controle de banda (022-A).
- **FR-004**: Adicionar e2e do controle de banda (022-B).
- **FR-005**: Configurar `webServer.timeout` de 120 s no Playwright.
- **FR-006**: Corrigir o registro `[NV]` do Dolphin e a tabela da mídia (lista provada).
- **FR-007**: Nenhum teste novo pode depender de daemon real, fork ou rede.
- **FR-008**: Nenhuma mudança de semântica do gate e2e (continua `vite dev`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Os 4 testes novos passam no CI.
- **SC-002**: O e2e agregado passa sem servidor prévio (timeout 120 s).
- **SC-003**: O registro do Dolphin não lista a visualização em lista como `[NV]`.

## Assumptions

- Os dois specs de validador usam o mock de `@tauri-apps/api/core` como os testes vizinhos.
- O teste SSR do painel de transferências reaproveita o helper existente com `supports` e o `MockTransfersClient`.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do umbrella `verified-gaps` (`Verdict: go` condicional). Android e temas do Dolphin ficam `defer` com gatilho; 021-B e e2e-preview ficam para ciclos seguintes.
- Escopo: app desktop (testes, config do Playwright, docs). Android fora.
- Orçamento: um ciclo curto com ACR e gate remoto.
