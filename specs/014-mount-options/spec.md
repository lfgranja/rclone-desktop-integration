# Feature Specification: Opções de montagem no diálogo

**Feature Branch**: `feature/014-mount-options`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Assess `.specify/assessments/mount-options/` (Verdict: go condicional, Option A). Condição 1 fechada por `.specify/validations/fork-method-probe/` (fork pinado: `options/info blocks=vfs,mount` → mount 22 / vfs 33 opções, cada uma com `Name`, `FieldName`, `Type`, `Default`, `Advanced`, `Sensitive`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Escolher opções ao montar um remote (Priority: P1)

Ao montar um remote no diálogo, o usuário vê os campos de configuração que o próprio daemon anuncia para VFS e mount (modo de cache, tamanho máximo do cache, write-back, read-only…), cada um com o default do daemon e uma explicação curta. As escolhas valem só para aquele mount.

**Why this priority**: hoje o mount usa defaults (`vfs-cache-mode=off`), o que explica as dores de cache e de escrita; escolher opções é o ajuste de maior alavancagem e destrava o painel de saúde do VFS e o unmount seguro.

**Independent Test**: contra o daemon do fork pinado, abrir o diálogo, conferir que cada campo corresponde a uma opção de `options/info`, montar com `CacheMode=writes` e ver `opt.CacheMode=2` no `vfs/stats` do mount.

**Acceptance Scenarios**:

1. **Given** o diálogo de mount aberto, **When** o schema carrega, **Then** cada opção exposta aparece tipada, com default e ajuda do daemon.
2. **Given** `CacheMode=writes` escolhido, **When** o mount é criado, **Then** `vfs/stats` do mount reporta `CacheMode=2` (a opção foi aplicada, não ignorada).
3. **Given** um campo deixado no default, **When** o mount é criado, **Then** a opção não é enviada (o daemon decide o default), e o resultado é igual ao de hoje.

---

### User Story 2 - Errar sem quebrar (Priority: P2)

O usuário digita um valor inválido (número negativo, duração malformada, texto onde é bool) e recebe a rejeição antes de qualquer tentativa de mount; nada é enviado ao daemon.

**Why this priority**: o rclone ignora silenciosamente chaves desconhecidas em bloco aninhado (Name de CLI no lugar do FieldName Go); sem validação no cliente, o usuário escolhe uma opção e ela não vale nada.

**Independent Test**: preencher um valor inválido, tentar montar, conferir a mensagem por campo e zero chamadas ao endpoint de mount.

**Acceptance Scenarios**:

1. **Given** um valor inválido num campo, **When** o usuário tenta montar, **Then** o mount não é chamado e o campo indica o erro.
2. **Given** um valor válido, **When** o mount é chamado, **Then** só as opções escolhidas viajam, no bloco certo (`vfsOpt`/`mountOpt`) e com o FieldName Go.

---

### User Story 3 - Guarda-corpos e degradação honesta (Priority: P3)

`allow-other` só aparece como possível se o sistema habilitar `user_allow_other` no fuse.conf; `read-only` vem explicado; e se o daemon não devolver o schema, o diálogo diz isso e monta com defaults em vez de inventar campo.

**Why this priority**: é a invariante de honestidade e segurança da casa; um formulário inventado ou um mount inseguro é pior que nenhum.

**Independent Test**: sem fuse.conf, tentar habilitar `allow-other` e conferir a recusa; derrubar o endpoint de schema e conferir o aviso + mount com defaults.

**Acceptance Scenarios**:

1. **Given** fuse.conf sem `user_allow_other`, **When** o diálogo abre, **Then** `allow-other` está indisponível com o motivo.
2. **Given** schema indisponível, **When** o diálogo abre, **Then** ele informa, não mostra campo inventado, e o mount prossegue com defaults.
3. **Given** a lista de opções expostas, **When** inspecionada, **Then** não há passthrough cru, `daemon*` nem `debug_fuse`.

### Edge Cases

- Opção `Sensitive` (ex.: senha de config) → nunca exibida.
- Opção `Advanced` → oculta por padrão, revelável.
- Tipo desconhecido do schema → não vira input livre; é omitida com aviso.
- Mount falha após o envio das opções → erro fixo, sem vazar valores.
- Daemon reiniciado entre abrir o diálogo e montar → schema em cache da sessão do diálogo ainda é o anunciado na abertura.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O diálogo DEVE carregar o schema de `options/info` para os blocos `vfs` e `mount`, uma vez por abertura, mantido só em memória.
- **FR-002**: Cada opção exposta DEVE ser tipada a partir do schema (`Type`), com default e ajuda do daemon.
- **FR-003**: A validação DEVE ocorrer no cliente antes de qualquer chamada de mount; valor inválido nunca é enviado.
- **FR-004**: No bloco aninhado, a chave enviada DEVE ser o FieldName Go (`vfsOpt`/`mountOpt`); o Name de CLI no aninhado é proibido (silenciosamente ignorado pelo rclone). Opções no default não são enviadas.
- **FR-005**: `allow-other` DEVE ficar indisponível quando o fuse.conf do sistema não habilitar `user_allow_other`; `read-only` DEVE ser explicado; o modo de cache DEVE sugerir limites.
- **FR-006**: Passthrough cru, `daemon*` e `debug_fuse` NUNCA DEVEM ser expostos.
- **FR-007**: Nenhum perfil é persistido (fatia A); nenhum read-back do mount vivo; o app não guarda estado operacional.
- **FR-008**: Schema indisponível ⇒ o diálogo informa e o mount prossegue com defaults; nenhum campo é inventado.
- **FR-009**: Depois do mount com opções, o efeito DEVE ser observável pelo `vfs/stats` do mount (ex.: `CacheMode`).

### Key Entities

- **MountOption**: name, field name, tipo, default, ajuda, advanced, sensitive, valor escolhido.
- **MountOptionsDraft**: o conjunto de valores escolhidos por bloco (vfs, mount), só dos campos alterados.
- **OptionsSchema**: lista de blocos com suas opções, como anunciada pelo daemon.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Contra o fork pinado, montar pelo diálogo com `CacheMode=writes` resulta em `vfs/stats` com `CacheMode=2` (opção aplicada, não ignorada).
- **SC-002**: Com um valor inválido, o número de chamadas ao endpoint de mount é zero (teste fixa a contagem).
- **SC-003**: Sem `user_allow_other` no fuse.conf, `allow-other` nunca é oferecido como habilitável.
- **SC-004**: Com schema indisponível, o diálogo mostra o aviso e zero campos inventados (teste por payload).
- **SC-005**: Nenhuma opção fora da allowlist (passthrough, daemon, debug_fuse, sensitive) aparece no diálogo (teste por schema).

## Assumptions

- O fork pinado expõe `options/info` e aceita `vfsOpt` com FieldName Go: confirmado ao vivo em `.specify/validations/fork-method-probe/` (2026-12-20).
- O timeout de IO de 5 s do RC cobre `mount/mount` local; um falso negativo por timeout vira erro fixo, nunca sucesso presumido.
- A UI reusa o diálogo de mount existente do `RemoteManager`, sem nova rota.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

`N/A` neste repositório: `scripts/ci/check_context_budget.py` não existe aqui.
