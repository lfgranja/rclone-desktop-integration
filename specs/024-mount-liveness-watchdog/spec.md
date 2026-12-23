# Feature Specification: Watchdog de liveness por mount com triagem

**Feature Branch**: `024-mount-liveness-watchdog`

**Created**: 2026-12-23

**Status**: Draft

**Input**: `.specify/assessments/feature-scan-20261223/decision.md` (`Veredito: go` condicional, watchdog como próximo SDD) + evidência do eixo de dores (`sources/pain-points.md`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Distinguir "montado" de "montado e sem responder" (Priority: P1)

Quem usa um mount grande ou longo vê, por mount, um estado próprio de **sem resposta** em vez de um painel que parece saudável ou que simplesmente não carrega.

**Why this priority**: é a dor de maior severidade restante (gerenciador congelado, processo inkilável, mount quebrado após suspensão).

**Independent Test**: com um mount real paralisado, o painel classifica `sem resposta` dentro do limite; com um mount saudável, nunca.

**Acceptance Scenarios**:

1. **Given** um mount saudável, **When** o watchdog sonda, **Then** o estado é `responsivo` e nenhum alarme é exibido.
2. **Given** um mount cujo processo está paralisado, **When** o probe estoura o teto, **Then** o mount aparece `sem resposta` e o restante do painel continua utilizável.
3. **Given** uma observação antiga, **Then** ela nunca é apresentada como atual (timestamp visível e estado explícito).

---

### User Story 2 - Triagem e ação segura (Priority: P2)

Quem vê `sem resposta` consegue entender o que aconteceu (última resposta, latência, tipo de erro) e agir sem perder dados: desmontar com segurança (respeitando a fila de uploads) ou tentar de novo (remount com as opções salvas), sempre com confirmação.

**Why this priority**: detectar sem agir é meio caminho; a ação é o que evita a perda de dados.

**Independent Test**: com mount paralisado, o diálogo mostra a triagem; o remount preserva as opções e a fila de uploads.

**Acceptance Scenarios**:

1. **Given** um mount `sem resposta`, **When** o usuário abre a triagem, **Then** vê última resposta, latência e motivo, sem segredo.
2. **Given** a triagem, **When** o usuário confirma desmontar, **Then** a fila de uploads é drenada/avisada como na spec 015.
3. **Given** a triagem, **When** o usuário confirma tentar de novo, **Then** o mount volta com as opções persistidas (spec 014/017).

---

### User Story 3 - Aviso dentro do app (Priority: P3)

Quem tem o app aberto é avisado quando um mount fica sem resposta, sem tray e sem daemon.

**Why this priority**: feedback barato que multiplica o watchdog; respeita a anti-meta de tray.

**Independent Test**: com o mount paralisado, o aviso aparece uma vez com ação; com o app fechado, nada existe.

**Acceptance Scenarios**:

1. **Given** o app aberto e um mount que fica `sem resposta`, **Then** um aviso aparece com uma ação.
2. **Given** o app fechado, **Then** nenhum aviso ou processo permanece.

---

### Edge Cases

- Mount ocioso vs. travado: o probe precisa ser barato e com teto próprio, nunca ilimitado.
- Suspensão/retomada: o estado pode estar obsoleto; a classificação precisa distinguir `obsoleto-pós-suspensão` de `sem resposta`.
- Um mount travado não pode bloquear a sondagem nem a UI dos outros mounts.
- Daemon desconectado é `desconectado`, não `sem resposta`.
- Fila de uploads: desmontar nunca descarta dados; remount preserva opções e fila.
- Erros do daemon são fixos e sem segredo.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O probe por mount MUST ter timeout próprio, ser cancelável e rodar fora do caminho de interação da UI.
- **FR-002**: A classificação MUST distinguir ao menos `responsivo`, `lento`, `sem resposta`, `desconectado` e `obsoleto-pós-suspensão`.
- **FR-003**: Observação antiga NUNCA MUST ser apresentada como atual; cada estado carrega timestamp e motivo.
- **FR-004**: Nenhum estado operacional pode ser duplicado: leitura e ações passam só pela API RC do rclone.
- **FR-005**: Ações de restart (desmontar/tentar de novo) MUST preservar opções de mount e respeitar a fila de uploads, com confirmação explícita.
- **FR-006**: Mensagens de erro MUST ser fixas e livres de segredo.
- **FR-007**: O aviso MUST ser in-app; sem tray, sem daemon quando o app fecha.
- **FR-008**: O watchdog MUST limitar probes por mount e respeitar o orçamento de consultas do ciclo.
- **FR-009**: Mounts saudáveis MUST manter o comportamento atual (sem regressão visual ou funcional).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Um mount paralisado é classificado `sem resposta` em ≤ 15 s no teste ao vivo.
- **SC-002**: Zero falso positivo em property-based testing de observações saudáveis.
- **SC-003**: A UI responde durante a sondagem (nenhum bloqueio da thread de interação).
- **SC-004**: A evidência é um mount real paralisado neste host, não só fake.

## Assumptions

- O transporte RC tem timeout de 5 s; o watchdog precisa de teto próprio e cancelável, menor que o do painel para não multiplicar a espera.
- O processo do mount é observável por `mount/listmounts` e `core/pid`.
- O estado persistido de opções e mounts (specs 014/017) é a fonte para o remount.
- O paralizado é simulável com `SIGSTOP` no processo do mount em teste de integração.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do umbrella `feature-scan-20261223` (`Veredito: go` condicional; watchdog escolhido).
- Escopo: desktop Linux (Rust domain/infra + Tauri + Svelte). Android, Windows/macOS e tray ficam fora.
- Orçamento: um ciclo médio com ACR e gate remoto.
