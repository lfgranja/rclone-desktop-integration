# Feature Specification: Navegador e operações de remote

**Feature Branch**: `020-remote-browser`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/remote-browser/decision.md` (`Verdict: go` condicional, Opção A) + sondas ao vivo.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Navegar no conteúdo de um remote (Priority: P1)

Quem abre um remote vê seus diretórios e arquivos e pode descer/voltar no caminho, sem sair do app.

**Why this priority**: é a base de qualquer operação: sem ver, não se age.

**Independent Test**: abrir um remote local e listar a raiz devolve os mesmos nomes que `operations/list` do daemon.

**Acceptance Scenarios**:

1. **Given** um remote válido, **When** o usuário abre o navegador, **Then** a listagem mostra os itens do caminho atual com tipo e tamanho.
2. **Given** um diretório na listagem, **When** o usuário entra nele, **Then** o caminho atual muda e a listagem recarrega.
3. **Given** um erro do daemon, **Then** a mensagem é fixa e a lista não mostra conteúdo inventado.

---

### User Story 2 - Operações não destrutivas e cópia como job (Priority: P2)

Quem organiza um remote cria pastas e dispara cópias para um destino; a cópia assíncrona aparece no painel de transferências existente.

**Why this priority**: ação útil sem risco de perda.

**Independent Test**: criar uma pasta aparece na listagem; disparar uma cópia `_async` gera um job visível no painel de transferências.

**Acceptance Scenarios**:

1. **Given** o navegador aberto, **When** o usuário cria uma pasta, **Then** ela aparece após recarregar.
2. **Given** origem e destino, **When** o usuário copia, **Then** um job assíncrono é disparado e acompanhado pelo painel existente.
3. **Given** um backend sem suporte, **Then** a ação aparece desabilitada com motivo.

---

### User Story 3 - Operações destrutivas com confirmação (Priority: P3)

Mover e apagar exigem confirmação explícita em dois passos e reportam o resultado.

**Why this priority**: são irreversíveis; o risco exige o rito.

**Independent Test**: o primeiro clique arma ("Confirmar apagar?"), o segundo executa; cancelar não chama o daemon.

**Acceptance Scenarios**:

1. **Given** um item selecionado, **When** o usuário clica apagar, **Then** nada é chamado até o segundo clique.
2. **Given** a confirmação, **Then** exatamente uma chamada a `operations/delete` acontece e a listagem recarrega.
3. **Given** um erro do daemon, **Then** a mensagem fixa aparece e o item continua listado.

---

### Edge Cases

- Backend sem `Move`/`Copy`/`CanHaveEmptyDirectories` → ação desabilitada pelo `fsinfo` (spec 019).
- Caminho com `..` ou fora da raiz do remote → rejeitado antes de qualquer chamada.
- Daemon offline → erro fixo, sem lista fantasma.
- Cópia lenta → o job segue no painel de transferências; o navegador não bloqueia.
- Remoção de diretório não vazio → o daemon decide; o erro é exibido sem apagar parcialmente pela UI.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O app DEVE listar o conteúdo de um caminho de remote via `operations/list`.
- **FR-002**: O app DEVE inspecionar um item via `operations/stat` quando pedido.
- **FR-003**: O app DEVE criar diretórios via `operations/mkdir`.
- **FR-004**: O app DEVE mover itens via `operations/movefile`, com confirmação em dois passos.
- **FR-005**: O app DEVE apagar itens via `operations/delete`, com confirmação em dois passos; sem confirmação, zero chamadas.
- **FR-006**: O app DEVE disparar cópias como `sync/copy` assíncrono, acompanhadas pelo painel de transferências existente.
- **FR-007**: Cada ação DEVE consultar o mapa de capacidades (spec 019) e o `fsinfo` do remote antes de aparecer habilitada.
- **FR-008**: O nome do remote e o caminho relativo DEVEM passar pelo guard existente antes de qualquer operação.
- **FR-009**: Nenhum segredo ou credencial DEVE cruzar a operação; erros do RC viram mensagens fixas.
- **FR-010**: O app NÃO DEVE implementar motor de sync/conflitos próprio: só aciona o rclone e mostra o resultado.

### Key Entities

- **Entrada de diretório**: nome, caminho, tamanho, mtime, é-diretório.
- **Alvo de operação**: remote, caminho de origem, caminho de destino (quando aplicável).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A listagem exibida é igual ao payload de `operations/list` (teste de contrato).
- **SC-002**: Sem confirmação, apagar/mover fazem zero chamadas; com confirmação, exatamente uma (teste de store).
- **SC-003**: Ação não suportada pelo backend fica desabilitada, nunca falha (teste de componente).
- **SC-004**: A cópia assíncrona aparece no painel de transferências (teste de fluxo).
- **SC-005**: Caminho inválido/escapado é rejeitado antes do RC (teste do guard).

## Assumptions

- Os endpoints existem no fork (sondados `[EV]`); daemons antigos degradam pelo mapa de capacidades.
- O job de `sync/copy` async aparece em `core/stats` com grupo `job/N`, lido pelo painel existente.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `remote-browser` (`Verdict: go` condicional). O #9 (capacidades) foi o pré-requisito e já está entregue.
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
