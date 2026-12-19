# Feature Specification: Android write path no provider SAF

**Feature Branch**: `feature/012-android-write`
**Created**: 2026-12-19
**Status**: Draft
**Input**: Decisão D4 do SWE (2026-12-19): abrir spec própria para escrita no provider SAF Android, a partir do assess `.specify/assessments/android-write-path/` (Verdict: go condicional).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Criar e editar arquivos pela DocumentsUI (Priority: P1)

Um usuário Android navega um remote rclone pela DocumentsUI, cria um documento novo ou abre um existente para edição num app SAF; ao salvar e fechar, o conteúdo chega ao remote. Se algo falhar no meio, o arquivo original continua intacto.

**Why this priority**: é a metade que falta do gerenciamento de arquivos e o que destrava o "estado de upload" do P4.

**Independent Test**: pela DocumentsUI num remote configurado, criar `novo.txt`, gravar bytes, reabrir e conferir o conteúdo; abrir `existente.txt` para escrita, gravar conteúdo novo, e conferir a troca; injetar falha e conferir o original byte-idêntico.

**Acceptance Scenarios**:

1. **Given** um remote configurado e o provider ativo, **When** o usuário cria um arquivo e grava bytes, **Then** o arquivo existe no remote com o conteúdo gravado.
2. **Given** um arquivo existente, **When** o usuário o abre para escrita e conclui, **Then** o conteúdo é substituído uma única vez, sem arquivo parcial visível.
3. **Given** uma escrita em andamento, **When** o upload falha, **Then** o destino permanece como antes e o erro é reportado ao SAF.

---

### User Story 2 - Renomear e apagar documentos (Priority: P2)

Um usuário renomeia ou apaga arquivos e pastas pela DocumentsUI; a mudança reflete no remote.

**Why this priority**: completa o ciclo de vida do documento; depende da mesma validação de path da P1.

**Independent Test**: renomear um arquivo e conferir o nome antigo ausente e o novo presente; apagar e conferir a ausência; tentar apagar diretório não vazio e receber erro explícito.

**Acceptance Scenarios**:

1. **Given** um arquivo no remote, **When** o usuário o renomeia, **Then** só o novo nome existe.
2. **Given** um arquivo, **When** o usuário o apaga, **Then** ele deixa de existir no remote.
3. **Given** um diretório não vazio, **When** o usuário tenta apagá-lo, **Then** a operação é recusada com erro explícito (nunca apaga em cascata silenciosa).

---

### User Story 3 - Estado de upload honesto (Priority: P3)

Durante a gravação de um documento, as colunas canônicas de estado mostram o que o fonte sabe (pendente/enviando, com percentual só nesses estados); ao terminar, mostram o estado final. Nunca inventam estado.

**Why this priority**: é o "estado de upload" do P4 e a invariante de honestidade da casa; depende das P1/P2 para existir.

**Independent Test**: durante um upload, consultar as colunas via provider e conferir que o estado é de upload com percentual em `0..=100`; após falha, conferir estado de erro/disponível coerente; em arquivo só remoto, conferir que não há percentual.

**Acceptance Scenarios**:

1. **Given** um upload em andamento, **When** o SAF consulta o documento, **Then** o estado é de upload e o percentual está em `0..=100`.
2. **Given** um arquivo somente remoto, **When** o SAF consulta, **Then** nenhum percentual é reportado.
3. **Given** um upload falho, **When** o SAF consulta, **Then** o estado reflete a falha, nunca "concluído".

### Edge Cases

- Falha do engine no meio do upload → staging descartado, destino intacto.
- FD de escrita fechado sem nenhum byte → o destino não é apagado nem truncado.
- Path fora da raiz do remote (id forjado) → recusado com a mesma validação da leitura.
- Remote sem suporte a criação/remoção → erro SAF honesto, sem simular sucesso.
- `openDocument` com `"w"` em diretório → recusado.
- Rename para nome já existente → política explícita (ver FR-006).
- Cancelamento pelo app SAF (pipe fechado no meio) → mesmo tratamento da falha.
- Dois escritores no mesmo documento → serialização (FR-009).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O provider MUST implementar `createDocument` para arquivos e diretórios nos roots de remotes graváveis.
- **FR-002**: O provider MUST implementar `deleteDocument` para arquivos e para diretórios **vazios**; diretório não vazio MUST ser recusado com erro explícito.
- **FR-003**: O provider MUST implementar `renameDocument` de arquivos e diretórios, preservando o confinamento à raiz do remote.
- **FR-004**: O provider MUST implementar `openDocument` para os modos de escrita suportados (`"w"`, `"wt"`, `"wa"` quando aplicável), entregando um descritor de escrita; o conteúdo MUST ser concluído no fechamento do descritor.
- **FR-005**: O provider MUST implementar `isChildDocument` de forma consistente com a hierarquia listada.
- **FR-006**: `openDocument "w"` sobre arquivo existente MUST NOT alterar o destino antes da conclusão do upload; a política de sobrescrita MUST ficar explícita: `[NEEDS CLARIFICATION: overwrite/conflict policy for openDocument "w"]`.
- **FR-007**: Qualquer falha de escrita MUST ser fail-closed: o destino permanece intacto e o erro é reportado ao SAF.
- **FR-008**: As colunas `mdmv_state`/`mdmv_percentage` MUST refletir upload apenas quando houver upload real, com percentual em `0..=100`, e MUST NOT inventar estado quando o fonte não souber. O estado de upload MUST vir da escrita em voo do próprio provider, nunca do status VFS por arquivo: a decisão C3 (status por arquivo deferido) permanece intacta.
- **FR-009**: Escritas MUST ser serializadas por documento (nunca duas no mesmo path ao mesmo tempo).
- **FR-010**: O provider MUST NOT guardar credenciais nem estado operacional: toda operação passa pelo engine em processo.
- **FR-011**: A validação de ids/paths de escrita MUST ser a mesma da leitura (confinamento à raiz, sem alias, UTF-8 válido).
- **FR-012**: O provider MUST NOT exigir root, mount nativo nem permissões além das SAF já declaradas.

### Key Entities

- **RemoteRoot**: um root SAF por remote configurado; a raiz de confinamento de todo id.
- **DocumentId**: id opaco endurecido que resolve para (remote, path) sob a mesma validação da leitura.
- **Escrita em andamento**: uma gravação aberta por documento, com destino e estado observável; o conteúdo só se torna visível no destino quando a gravação conclui.
- **Estado canônico exibido**: as colunas `mdmv_state`/`mdmv_percentage` que espelham o contrato de status Android (dez estados; percentual só em upload).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pela DocumentsUI num remote real no device, criar, editar, renomear e apagar um arquivo funcionam (roteiro executado com evidência).
- **SC-002**: Falha injetada no meio de uma escrita deixa o arquivo original byte-idêntico (teste determinístico, não só inspeção).
- **SC-003**: Zero segredos no provider e nenhuma credencial em log/erro (varredura + revisão).
- **SC-004**: Nenhuma operação fora da raiz do remote é aceita, provado com ids forjados.
- **SC-005**: Nenhum percentual é reportado fora de estados de upload (teste de propriedade sobre os dez estados canônicos).
- **SC-006**: A suíte JVM fica verde e os caminhos críticos têm teste instrumentado no device antes do merge da implementação.

## Assumptions

- O AAR pinado expõe as operações de escrita necessárias; se não expuser, o ciclo para e escala para um novo pin do fork (condição 1 do `go`, nunca simulada).
- O device 2201117TY (Android 13, arm64) segue disponível por adb.
- O staging usa o diretório privado do app (sem permissão nova).
- O provider segue read-only por padrão quando o remote ou o engine não suportar escrita.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

> Esta seção é aditiva e **documental**: nenhum gate determinístico lê templates.

O manifesto de contexto é opt-in (`examples/context-budget-manifest.json` via `.specify/templates/context-budget-manifest-template.json` + `scripts/ci/check_context_budget.py`); não foi criado neste incremento. Checklists ficam em `checklists/requirements-quality.md` (estágio `checklist`, não executado neste incremento).
