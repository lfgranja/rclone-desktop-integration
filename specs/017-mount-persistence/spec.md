# Feature Specification: Persistência de mounts e reconciliação na abertura

**Feature Branch**: `017-mount-persistence`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/mount-persistence/decision.md` (`Verdict: go` condicional, Opção 1).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - O mount sobrevive ao reinício do app (Priority: P1)

Quem monta um remote pelo app e reinicia o app ou o daemon encontra o remote montado de novo na abertura seguinte, sem editar systemd à mão.

**Why this priority**: é a dor #8 (users editam unit systemd porque a GUI não persiste mounts).

**Independent Test**: montar pelo app, fechar e reabrir com o daemon vivo e o mount ausente: o app remonta o que o perfil deseja.

**Acceptance Scenarios**:

1. **Given** um perfil com um mount desejado e o daemon sem esse mount, **When** o app abre, **Then** ele monta o remote e mostra o resultado.
2. **Given** o mesmo mount ainda ativo, **When** o app abre, **Then** nada é remontado (nenhuma chamada de mount duplicada).
3. **Given** o remote do perfil não existe mais no rclone, **Then** o perfil órfão é exibido e nunca remontado.

---

### User Story 2 - Desmontar pelo app desliga a intenção (Priority: P2)

Quem desmonta um remote pelo app não o vê remontado na próxima abertura: a intenção acompanha a ação, e o fluxo de unmount seguro (spec 015) continua no comando.

**Why this priority**: sem isso a reconciliação desfaria a escolha do usuário.

**Independent Test**: desmontar pelo app, reabrir: o mount não volta.

**Acceptance Scenarios**:

1. **Given** um mount montado pelo app, **When** o usuário desmonta, **Then** a intenção daquele mount vira desligada.
2. **Given** intenção desligada, **When** o app abre, **Then** nada é montado.
3. **Given** um mount feito fora do app (rclone CLI), **Then** ele aparece como não gerenciado e nunca é desmontado pela reconciliação.

---

### User Story 3 - Intenção × realidade honesta (Priority: P3)

O painel mostra, por remote: o que o perfil deseja, o que o daemon tem de fato e o que difere - sem afirmar sucesso que não houve.

**Why this priority**: o perfil é intenção; o rclone é estado (invariante VII da constituição).

**Independent Test**: com perfil desejado e mount ausente e falha de mount simulada, o painel mostra a divergência e um erro fixo, sem "montado".

**Acceptance Scenarios**:

1. **Given** desejo ligado e mount ativo, **Then** o painel mostra "gerenciado · montado".
2. **Given** desejo ligado e mount ausente, **Then** "intenção pendente" (com o motivo se a remontagem falhou).
3. **Given** mount ativo sem perfil, **Then** "não gerenciado".

---

### Edge Cases

- Mount root não gravável → reconciliar falha com erro fixo; o app continua utilizável e mostra o motivo.
- Daemon offline na abertura → nenhum mount é tentado; o perfil fica pendente e a UI mostra o estado honesto.
- Perfil corrompido ou chaves estranhas → o arquivo é rejeitado inteiro (nunca meia-leitura) e o app abre sem perfil.
- Vários remotes no perfil → a falha de um não impede os outros.
- Stale mount (ponto preso sem VFS) → fora desta fatia, gatilho nomeado no `converge.md` (exige revisão de segurança de novo spawn).
- Uploads pendentes → a reconciliação nunca desmonta, então nunca descarta uploads; desmontar continua sendo o fluxo do 015.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Montar pelo app DEVE gravar a intenção no perfil (remote, desejado, opções relevantes), num artefato app-local `0600` com chaves próprias e sem credenciais.
- **FR-002**: Desmontar pelo app DEVE marcar a intenção como desligada para aquele remote.
- **FR-003**: Na abertura, o app DEVE reconciliar: montar os remotes desejados que estiverem ausentes, uma única vez por sessão, e NUNCA desmontar.
- **FR-004**: A reconciliação NÃO DEVE remontar durante a sessão o que o usuário desmontar - só na próxima abertura.
- **FR-005**: O painel DEVE mostrar intenção × realidade por remote (gerenciado montado, intenção pendente, não gerenciado) sem afirmar sucesso inexistente.
- **FR-006**: Perfil órfão (remote removido) DEVE ser exibido como tal e nunca remontado; o usuário pode limpá-lo.
- **FR-007**: Falha de mount na reconciliação NÃO DEVE derrubar o app: erro fixo por remote e os demais seguem.
- **FR-008**: Esta fatia NÃO DEVE habilitar a unit do daemon nem criar autostart no login.
- **FR-009**: Nenhum segredo DEVE entrar no perfil ou na UI; o perfil guarda intenção, não credencial.
- **FR-010**: A fonte da verdade operacional permanece o rclone: a reconciliação só age pela API RC (`mount/listmounts`, `mount/mount`).

### Key Entities

- **Intenção de mount**: remote, desejado (on/off), opções escolhidas, atualizado em.
- **Estado reconciliado**: por remote, intenção × mount real × desfecho da última tentativa.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com perfil desejado e mount ausente, a abertura monta exatamente uma vez por remote (teste de contrato).
- **SC-002**: Nenhum unmount é chamado pela reconciliação (teste fixa zero chamadas).
- **SC-003**: Desmontar pelo app desliga a intenção e a abertura seguinte não monta (teste de store).
- **SC-004**: Perfil inválido → app abre sem perfil e sem erro cru (teste do store de arquivo).
- **SC-005**: O painel nunca mostra "montado" sem mount real (teste de componente).

## Assumptions

- O mount root é gravável no ambiente alvo ou o erro é exibido honestamente (condição 2 do decide).
- O `rcd` adotado é o dono dos mounts do perfil.
- Stale mount via `fusermount -uz` fica fora (condição 3: exige revisão de segurança).
- O perfil usa um arquivo próprio `0600` (ADR a escrever antes da primeira gravação - condição 1).

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `mount-persistence` (`Verdict: go` condicional, Opção 1). Autostart/login é `defer` com gatilho.
- Escopo: app desktop (domínio, infra de arquivo, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com ADR, roteiro, ACR e gate remoto.
