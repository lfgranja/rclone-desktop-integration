# Feature Specification: Painel de saúde do VFS por mount

**Feature Branch**: `feature/013-vfs-health`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Assess `.specify/assessments/vfs-health/` (Verdict: go condicional). Condição 1 ("sonda ao vivo confirma `vfs/stats` e `core/du`") fechada por `.specify/validations/fork-method-probe/` (PR #730, fork pinado: 98 métodos, `vfs/stats`/`core/du` presentes, `vfsOpt` FieldName aplicado).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver o que cada mount está consumindo do cache (Priority: P1)

Quem mantém mounts rclone de longa duração abre o app e vê, por mount, quanto do cache VFS está em uso versus o limite configurado, quantos arquivos estão em cache, quantos falharam e quantos uploads estão na fila ou em curso. Hoje esses números só existem no RC cru.

**Why this priority**: é o núcleo do diferencial "estado do VFS visível" e responde à dor principal (cache cheio invisível até o mount travar).

**Independent Test**: contra o daemon do fork pinado com um mount real, conferir card a card que cada número exibido bate campo a campo com a resposta de `vfs/stats`.

**Acceptance Scenarios**:

1. **Given** um mount com cache em disco ativo, **When** o painel carrega, **Then** o card mostra `bytesUsed` versus o limite do cache, arquivos em cache, arquivos com erro e uploads pendentes/em curso.
2. **Given** o refresh periódico do app, **When** um novo arquivo entra no cache, **Then** o card reflete o novo valor no ciclo seguinte, sem estado acumulado no app.
3. **Given** que um mount deixou de existir, **When** o painel atualiza, **Then** o card correspondente desaparece (nada de dado fantasma).

---

### User Story 2 - Ver o disco que o cache ocupa (Priority: P2)

O usuário vê, por mount com cache em disco, quanto espaço o diretório de cache ocupa no disco (livre/disponível/total) via `core/du`; quando o mount não usa cache em disco, o card diz isso com todas as letras em vez de mostrar zero.

**Why this priority**: é o que responde "o disco vai acabar?"; depende do card da P1 existir.

**Independent Test**: com cache `writes`, conferir que o card mostra o uso do disco do `diskCache.path`; com `CacheMode=off`, conferir o rótulo "sem cache em disco" e zero chamadas `core/du` para esse mount.

**Acceptance Scenarios**:

1. **Given** um mount com cache em disco, **When** o painel carrega, **Then** exibe livre/disponível/total do diretório de cache.
2. **Given** um mount com cache desligado, **When** o painel carrega, **Then** exibe "sem cache em disco" e não consulta `core/du`.
3. **Given** que `core/du` falha para um mount, **When** o painel carrega, **Then** só aquele bloco de disco fica indisponível; o card de cache continua com os dados do `vfs/stats`.

---

### User Story 3 - Números honestos sob ambiguidade (Priority: P3)

Quando o RC não consegue atribuir estatísticas com certeza (dois VFS do mesmo fs), ou quando o valor é uma estimativa (o `bytesUsed` é limpeza assíncrona do cleaner), o painel diz exatamente isso: "ambíguo", "estimativa". Nunca mostra um número adivinhado como se fosse exato.

**Why this priority**: é a invariante de honestidade da casa; um número inventado é pior que nenhum.

**Independent Test**: montar dois VFS do mesmo fs e conferir o rótulo "ambíguo"; conferir que `bytesUsed` sempre vem rotulado como estimativa; conferir que `outOfSpace` não vira "disco cheio".

**Acceptance Scenarios**:

1. **Given** dois VFS do mesmo fs, **When** o painel carrega, **Then** o card mostra "ambíguo" e nenhum número de cache daquele fs.
2. **Given** um card com `bytesUsed`, **When** exibido, **Then** o rótulo diz que é estimativa do cleaner.
3. **Given** `outOfSpace` verdadeiro, **When** exibido, **Then** aparece como aviso do cache, nunca como "disco cheio" do sistema.

### Edge Cases

- Payload do RC com campo ausente, tipo trocado ou estrutura de outra versão → o card degrada para "indisponível", nunca inventa nem derruba os demais.
- `diskCache` ausente mas `CacheMode` diferente de off → "sem dados de cache", sem chamar `core/du` com caminho vazio.
- `metadataCache` grande (O(n)) → exibição só de contagens, sem varredura adicional no app.
- Daemon reiniciado entre duas leituras → os cards vêm do refresh seguinte; nenhum estado operacional persiste no app.
- Mais mounts que cabe na tela → a seção rola como as demais; nenhum número é cortado.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O painel DEVE enumerar os mounts a partir de `vfs/list` (fs → mountPoint) e cruzar com `mount/listmounts` para identidade e ponto de montagem; sem mount, a seção fica vazia honesta.
- **FR-002**: Por mount, o painel DEVE consultar `vfs/stats` endereçado ao fs e exibir `bytesUsed`, limite do cache, `files`, `erroredFiles`, `uploadsQueued`, `uploadsInProgress` e `metadataCache {dirs, files}`.
- **FR-003**: O painel DEVE exibir disco (livre/disponível/total) via `core/du` no caminho do `diskCache` somente quando o cache em disco existir; caso contrário DEVE exibir "sem cache em disco" e não consultar `core/du`.
- **FR-004**: Quando o fs não endereçar um único VFS (2+ VFS do mesmo fs), o painel DEVE exibir "ambíguo" e nenhum número de cache para aquele fs, nunca um valor escolhido arbitrariamente.
- **FR-005**: Todo payload do RC DEVE ser validado no cliente (forma, tipo, presença) antes de ser apresentado; campo inválido degrada para "indisponível" e nunca vira número.
- **FR-006**: `bytesUsed` DEVE ser sempre rotulado como estimativa do cleaner, e `outOfSpace` DEVE ser apresentado como aviso do cache, nunca como "disco cheio" do sistema.
- **FR-007**: O painel DEVE ser estritamente read-only: nenhuma ação sobre o cache (`vfs/forget`, `queue-set-expiry`, evict, drenar) nesta fatia.
- **FR-008**: O app NÃO DEVE criar estado operacional novo para isso: todo dado vem do rclone a cada refresh, e falha de leitura não persiste dado antigo como se fosse atual.
- **FR-009**: Falha do RC para um mount NÃO DEVE derrubar os outros cards: cada mount é independente e o erro fica local ao card.

### Key Entities

- **MountHealth**: fs, mountPoint, estado do cache (off | on com estatísticas), disco (uso | sem cache | indisponível), rótulo de ambiguidade.
- **CacheStats**: bytesUsed (estimativa), limite do cache, files, erroredFiles, uploadsQueued, uploadsInProgress, metadataCache {dirs, files}, outOfSpace.
- **DiskUsage**: livre, disponível, total do diretório de cache.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o fork pinado real e um mount com cache, cada valor exibido bate campo a campo com `vfs/stats`/`core/du` do daemon (roteiro executado com evidência no head exato).
- **SC-002**: Com `CacheMode=off`, o painel exibe "sem cache em disco" e faz zero chamadas `core/du` para aquele mount (teste fixa a contagem de chamadas).
- **SC-003**: Com dois VFS do mesmo fs, o painel exibe "ambíguo" e nenhum número de cache para aquele fs.
- **SC-004**: Payload ausente, malformado ou de outra versão nunca vira número (testes de mapeamento por payload).
- **SC-005**: `bytesUsed` aparece sempre rotulado como estimativa e `outOfSpace` nunca como "disco cheio" (testes de mapeamento).
- **SC-006**: Nenhum alarme falso nos cenários de teste: cache off, erro de um mount, daemon reiniciado.

## Assumptions

- O fork pinado responde `vfs/stats` por fs e `core/du` no caminho do cache: confirmado ao vivo em `.specify/validations/fork-method-probe/` (2026-12-20).
- O refresh periódico existente do app (2 s) é o mecanismo de atualização; não há tempo real nem push nesta fatia.
- O painel reusa a superfície de exibição existente (a definir no plano: seção na tela principal ou tile) sem novo estado no app.
- Plataformas não-Linux ficam fora desta fatia, como no resto do produto desktop.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

> Esta seção é aditiva e **documental**: nenhum gate determinístico lê templates.

`N/A` neste repositório: `scripts/ci/check_context_budget.py` não existe aqui, então o manifesto
de orçamento de contexto não é criado nem validado (template existe em `.specify/templates/`,
mas é opt-in e sem validador local não há como exercê-lo).
