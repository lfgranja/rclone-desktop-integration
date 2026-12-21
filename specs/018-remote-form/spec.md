# Feature Specification: Formulário dinâmico de remote

**Feature Branch**: `018-remote-form`

**Created**: 2026-12-21

**Status**: Draft

**Input**: Handoff de `.specify/assessments/remote-form/decision.md` (`Verdict: go` condicional, Opção A) + sonda ao vivo do fork.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Configurar um remote pelos campos do provedor (Priority: P1)

Quem cria um remote escolhe o provedor e vê os campos que ele realmente aceita - nome, tipo, obrigatoriedade, ajuda e exemplos - em vez de escrever `chave=valor` no escuro.

**Why this priority**: é o maior ganho de usabilidade do backlog (dor #10, concorrente #17 alto).

**Independent Test**: escolher `s3` no formulário: as opções anunciadas pelo daemon aparecem uma vez cada, com os obrigatórios marcados; preencher e criar produz o mesmo payload que o texto livre produziria.

**Acceptance Scenarios**:

1. **Given** o daemon com `config/providers`, **When** o usuário escolhe um provedor, **Then** os campos anunciados aparecem tipados, com obrigatórios visíveis e avançadas recolhidas.
2. **Given** o formulário preenchido, **When** o usuário cria, **Then** o payload é `Record<string,string>` com só os campos preenchidos e a criação segue a API atual.
3. **Given** um provedor sem schema disponível, **Then** o formulário degrada para o texto livre atual, sem erro cru.

---

### User Story 2 - Segredos e exemplos sem exposição (Priority: P2)

Campos marcados como sensíveis são mascarados, e opções com exemplos anunciados são escolha em vez de digitação.

**Why this priority**: segredo em claro na UI é vazamento; exemplos evitam erro de digitação.

**Independent Test**: um provedor com opção sensível mostra input mascarado; uma opção com `Examples` mostra select com os valores e o Help.

**Acceptance Scenarios**:

1. **Given** uma opção `Sensitive`, **Then** o valor é mascarado e nunca aparece em log ou DTO.
2. **Given** uma opção com `Examples`, **Then** o usuário escolhe da lista (nunca digita às cegas).

---

### User Story 3 - Degradação honesta e tipos desconhecidos (Priority: P3)

Tipos que o app não sabe renderizar aparecem como texto identificado, com aviso - nunca como campo inventado ou escondido em silêncio.

**Why this priority**: provedores evoluem; o app não pode mentir sobre o que entende.

**Independent Test**: injetar um tipo desconhecido no schema: o campo aparece como texto rotulado, com aviso, e o valor digitado entra no payload.

**Acceptance Scenarios**:

1. **Given** um tipo desconhecido, **Then** texto identificado com aviso.
2. **Given** `config/providers` falhando, **Then** o formulário livre atual e uma mensagem fixa.

---

### Edge Cases

- Provedor com muitas opções (s3: 78) → avançadas recolhidas e busca por nome.
- Opções obrigatórias do provedor + OAuth wizard → o wizard continua disponível quando o provedor o exige.
- `config/providers` responde sem o provedor pedido → degrada para livre.
- Campo preenchido com espaços → trim antes do payload; vazio não entra.
- Provedor trocado com campos preenchidos → o formulário reinicia o schema e mantém só o que existe no novo (o resto é descartado com aviso).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Ao escolher o provedor, o app DEVE consultar o schema e renderizar cada opção anunciada uma única vez.
- **FR-002**: Cada campo DEVE refletir o tipo anunciado (bool, número, enum por exemplos, segredo mascarado, texto) e a obrigatoriedade.
- **FR-003**: Opções avançadas DEVEM ficar recolhidas por padrão, com busca por nome quando o provedor tiver muitas opções.
- **FR-004**: O payload DEVE ser `Record<string,string>` com só os campos preenchidos e `trim` aplicado - a mesma forma que `config/create` recebe hoje.
- **FR-005**: Tipo desconhecido DEVE virar texto identificado com aviso; nunca campo inventado.
- **FR-006**: Schema indisponível DEVE degradar para o texto livre atual com mensagem fixa.
- **FR-007**: Segredos DEVEM ser mascarados na UI e nunca aparecer em DTO, log ou mensagem de erro.
- **FR-008**: Trocar de provedor DEVE reiniciar o schema e descartar valores que não existem no novo, com aviso.
- **FR-009**: Nenhuma nova escrita no rclone além do `config/create` existente.

### Key Entities

- **Schema de provedor**: nome, prefixo, opções (nome, tipo, obrigatório, avançada, sensível, default, ajuda, exemplos).
- **Draft do remote**: nome, provedor, valores por campo.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o schema, cada opção aparece exatamente uma vez (teste de componente).
- **SC-002**: O payload tipado é igual ao que o texto livre produziria para os mesmos pares (teste do store).
- **SC-003**: Segredo nunca aparece em claro no DTO nem na renderização (teste).
- **SC-004**: Schema indisponível → fallback livre e mensagem fixa (teste).
- **SC-005**: Tipo desconhecido → campo textual rotulado, nunca select vazio (teste).

## Assumptions

- O fork pinado expõe `config/providers` (sondado ao vivo `[EV]`); daemons sem ele degradam.
- A chave do parâmetro é o `Name` da opção (o `FieldName` é vazio no schema de config).
- O OAuth wizard existente continua valendo para os provedores que o exigem.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- Derivado do assessment `remote-form` (`Verdict: go` condicional).
- Escopo: app desktop (domínio, infra RC, ponte Tauri, frontend). Android fora.
- Orçamento: um ciclo de desenvolvimento com roteiro, ACR e gate remoto.
