# Feature Specification: Ferramentas de arquivo read-only e revogação de link público

**Feature Branch**: `021-file-tools`

**Created**: 2026-12-22

**Status**: Draft

**Input**: Handoff de `.specify/assessments/file-tools/decision.md` (`Verdict: go` condicional, Opção A) + sondas ao vivo.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Provar que a cópia chegou íntegra (Priority: P1)

Quem copiou dados para um remote verifica origem × destino pelo hash e vê um relatório honesto de divergências e faltantes, sem sair do app.

**Why this priority**: é a pergunta mais comum ("copiei certo?") e não altera nada.

**Independent Test**: verificar duas pastas iguais devolve sucesso sem diferenças; com um arquivo alterado, o relatório lista o divergente e o faltante com os nomes reais.

**Acceptance Scenarios**:

1. **Given** origem e destino válidos, **When** o usuário verifica, **Then** o relatório mostra `hashType`, diferenças e faltantes reais.
2. **Given** arquivos iguais, **Then** o relatório diz sucesso sem divergências.
3. **Given** erro do daemon, **Then** mensagem fixa e nenhum relatório inventado.

---

### User Story 2 - Hashear e medir um caminho (Priority: P2)

Quem quer conferir um arquivo ou o tamanho de uma pasta obtém os hashes anunciados e a contagem/bytes do daemon.

**Why this priority**: read-only barato, reaproveitado por outras telas.

**Independent Test**: hashear um caminho devolve as linhas `<hex>  <relpath>` do daemon; medir devolve `count` e `bytes` iguais à sonda.

**Acceptance Scenarios**:

1. **Given** um caminho válido, **When** o usuário hasheia, **Then** as linhas exibidas são exatamente as do daemon.
2. **Given** um hash não anunciado pelo backend, **Then** a ação aparece desabilitada com motivo.
3. **Given** um caminho, **When** o usuário mede, **Then** contagem e bytes são exibidos (e `sizeless` quando houver).

---

### User Story 3 - Revogar o link público (Priority: P3)

Quem compartilhou um link público pelo app consegue revogá-lo pelo app, em vez de esperar expiração (que o app não promete sem prova).

**Why this priority**: o app cria o link mas não o revoga - ciclo aberto.

**Independent Test**: revogar um link usa `operations/publiclink` com `unlink:true` e reporta o resultado; um backend sem `PublicLink` desabilita a ação.

**Acceptance Scenarios**:

1. **Given** um remote com link público suportado, **When** o usuário revoga, **Then** exatamente uma chamada com `unlink:true` acontece e o resultado é mostrado.
2. **Given** backend sem `PublicLink`, **Then** a ação está desabilitada com motivo.
3. **Given** erro do daemon, **Then** mensagem fixa sem segredo.

---

### Edge Cases

- Hash não anunciado no `fsinfo` → desabilitado (nunca tenta).
- `operations/check` sem `match` na resposta (build atual) → o relatório não inventa esse campo.
- Relatório grande → mostra os nomes e a contagem total.
- `operations/size` com `sizeless > 0` → exibe o aviso.
- Caminho inválido/escapado → rejeitado antes do RC.
- Daemon offline → erro fixo, sem números.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O app DEVE verificar origem × destino via `operations/check` e exibir `hashType`, `differ`, `missingOnSrc`, `missingOnDst`, `error` e `status`/`success` do daemon.
- **FR-002**: O app DEVE hashear um caminho via `operations/hashsum` com um `hashType` anunciado.
- **FR-003**: O app DEVE medir um caminho via `operations/size` exibindo `count`, `bytes` e `sizeless`.
- **FR-004**: O app DEVE revogar o link público via `operations/publiclink` com `unlink: true`.
- **FR-005**: Cada ação DEVE consultar o mapa de capacidades e o `fsinfo` do remote antes de aparecer habilitada (hash anunciado; `PublicLink`).
- **FR-006**: Nome do remote e caminho DEVEM passar pelo guard existente antes de qualquer chamada.
- **FR-007**: Nenhum relatório DEVE inventar números: o que o daemon não devolveu é ausente, com `sizeless`/erros exibidos como vieram.
- **FR-008**: Erros do RC DEVEM virar mensagens fixas e sem segredo.
- **FR-009**: Esta fatia NÃO DEVE executar `copyurl` nem `cleanup` (risco próprio, próxima fatia com gatilho).

### Key Entities

- **Relatório de verificação**: hashType, listas de divergentes/faltantes/erros, sucesso.
- **Medida**: contagem, bytes, sem-tamanho.
- **Entrada de hash**: linha `<hex>  <relpath>`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: O relatório exibido é igual ao payload de `operations/check` (teste de contrato).
- **SC-002**: Revogar faz exatamente uma chamada com `unlink:true` (teste de store).
- **SC-003**: Hash não anunciado → botão desabilitado, zero chamadas (teste de componente).
- **SC-004**: Nenhum número aparece sem o daemon tê-lo devolvido (teste do validador).

## Assumptions

- Os métodos existem no fork (sondados `[EV]`); daemons antigos degradam pelo mapa de capacidades.
- O broker existente pode ganhar a revogação sem novo segredo.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `file-tools` (`Verdict: go` condicional).
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
