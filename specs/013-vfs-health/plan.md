# Implementation Plan: Painel de saúde do VFS por mount

**Branch**: `feature/013-vfs-health` | **Date**: 2026-12-20 | **Spec**: `specs/013-vfs-health/spec.md`
**Input**: Spec 013 (go condicional do assess `.specify/assessments/vfs-health/`; condição 1 fechada por `.specify/validations/fork-method-probe/`).

## Summary

Adicionar um painel read-only por mount que mostra o consumo do cache VFS (uso vs limite, arquivos, erros, uploads) e o disco do diretório de cache, com rótulos honestos para cache desligado, ambiguidade e estimativas. Tudo vem do RC a cada refresh: nenhum estado operacional novo no app.

## Technical Context

- **Linguagem/versão**: Rust 1.100.0 (libs), TypeScript strict + Svelte 5 runes (UI).
- **Dependências primárias**: rclone RC (`vfs/list`, `vfs/stats`, `core/du`, `mount/listmounts`).
- **Testing**: `cargo nextest` (domain/infra), `vitest` (frontend), Playwright (e2e com mock), roteiro ao vivo contra o fork pinado.
- **Plataforma alvo**: Linux desktop (Tauri 2).
- **Tipo de projeto**: app desktop com biblioteca hexagonal (domain ← infra ← superfícies).
- **Metas**: payloads validados; zero chamada `core/du` sem cache em disco; nenhum número adivinhado.

## Constitution Check

- **I. Trabalho determinístico primeiro**: mapeamento por payloads fixos + testes. OK.
- **II. Invariantes por proptest**: invariante de rotulagem (nunca número sob ambiguidade; `bytesUsed` sempre estimativa; `outOfSpace` nunca "disco cheio"). OK.
- **III. Lint mais estrito não conflitante**: clippy pedantic `-D warnings`, svelte-check. OK.
- **V. Governança SDD**: spec 013 → plan → tasks → analyze → implement → converge → validate. OK.
- **VI. Adaptador/interface**: a nova capacidade entra como métodos na porta `RcClient` existente + adapter `HttpRcClient`; o serviço de domínio é puro. OK.
- **VII. Estado operacional pertence ao rclone**: nada é persistido; cada leitura vem do RC. OK.
- **VIII. Contrato de status trocável**: o painel não muda o contrato de status; usa endpoints padrão do RC. OK.

## Project Structure

### Documentation (this feature)

```text
specs/013-vfs-health/
  spec.md
  plan.md
  tasks.md
  checklists/requirements-quality.md
  analyze.md
  converge.md
```

### Source Code (repository root)

```text
libs/domain/
  src/model.rs                     # VfsCacheStats, DiskUsage, VfsHealth (dados puros)
  src/ports.rs                     # RcClient: vfs_list(), vfs_stats(fs), disk_usage(path)
  src/service/vfs_health.rs        # junção fs→mount, decisão de rótulos (puro)
  src/service/mod.rs
libs/infra/
  src/rc/http_client.rs            # implementa vfs/list, vfs/stats, core/du
  src/rc/client.rs                 # InMemoryRcClient implementa os novos métodos
tests/                             # contrato raiz (fixtures RC)
apps/desktop/src-tauri/src/
  commands/vfs_health.rs           # comando query_vfs_health + DTO
  commands/mod.rs · dto.rs · main.rs · build.rs · capabilities/default.json
apps/desktop/src/
  lib/api/vfs_health.ts            # valida payload do Tauri antes de confiar
  lib/stores/vfs_health.svelte.ts  # getter store single-flight
  lib/components/VfsHealthPanel.svelte
  App.svelte                       # monta o painel + mock
```

## Fases

1. **Domínio (puro)**: tipos e serviço com a junção e as regras de rótulo; proptest das invariantes; sem IO.
2. **Infra**: três chamadas RC com parse defensivo (`vfs/list`, `vfs/stats`, `core/du`) + fake; testes de contrato por fixture.
3. **Tauri**: comando `query_vfs_health` com DTO validado; três registros (handler, manifest, capability).
4. **Frontend**: client validador → store → painel → montagem no App + mock; vitest por payload; e2e com mock.
5. **Evidência ao vivo**: roteiro contra o fork pinado com um mount real (valores batem campo a campo).

## Complexity Tracking

Nenhuma violação de constituição. A superfície nova é uma seção de UI read-only e três métodos na porta existente; sem persistência, sem ação, sem novo runtime.
