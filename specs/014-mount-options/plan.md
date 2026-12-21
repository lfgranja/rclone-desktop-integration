# Implementation Plan: Opções de montagem no diálogo

**Branch**: `feature/014-mount-options` | **Date**: 2026-12-20 | **Spec**: `specs/014-mount-options/spec.md`
**Input**: Assess `.specify/assessments/mount-options/` (go condicional, Option A).

## Summary

Expor no diálogo de mount as opções que o daemon anuncia (`options/info blocks=vfs,mount`), validá-las no cliente e enviá-las ao `mount/mount` como `vfsOpt`/`mountOpt` com FieldName Go, com guarda-corpos (allow-other só com fuse.conf, read-only explicado, cache com limites) e degradação honesta quando o schema não vem. Sem persistência, sem passthrough.

## Technical Context

- **Linguagem/versão**: Rust 1.100.0 (libs), TypeScript strict + Svelte 5 runes (UI).
- **Dependências primárias**: rclone RC (`options/info`, `mount/mount` com `vfsOpt`/`mountOpt`).
- **Testing**: `cargo nextest` (domain/infra), `vitest` (frontend), Playwright (mock), roteiro ao vivo contra o fork.
- **Plataforma alvo**: Linux desktop (Tauri 2).
- **Metas**: opção inválida nunca chega ao daemon; opção escolhida vale de fato (FieldName Go); nada inseguro exposto.

## Constitution Check

- **I. Determinístico primeiro**: validação por tipo + testes por payload. OK.
- **II. Proptest**: invariante "só FieldName no aninhado" e "nunca expor proibidas" por propriedade. OK.
- **III. Lint estrito**: clippy pedantic `-D warnings`, svelte-check. OK.
- **V. SDD**: spec 014 → plan → tasks → analyze → implement → converge → validate → release. OK.
- **VI. Adaptador/interface**: métodos novos na porta `RcClient` + adapter; validação no domínio puro. OK.
- **VII. Estado no rclone**: nenhum perfil persistido; schema em memória da sessão do diálogo. OK.
- **VIII. Contrato trocável**: não muda o contrato de status. OK.

## Project Structure

### Documentation

```text
specs/014-mount-options/
  spec.md · plan.md · tasks.md
  checklists/requirements-quality.md
  analyze.md · converge.md
```

### Source Code

```text
libs/domain/
  src/model.rs                  # MountOption, MountOptionsDraft, OptionsSchema, validadores
  src/ports.rs                  # RcClient: mount_options_schema(), mount_remote_with_options(...)
  src/service/mount_options.rs  # validação pura por tipo + guarda-corpos + allowlist
libs/infra/src/rc/http_client.rs # options/info; mount com vfsOpt/mountOpt
libs/infra/src/rc/client.rs      # InMemoryRcClient
apps/desktop/src-tauri/src/
  commands/remotes.rs           # query_mount_options + mount_remote com opções
  dto.rs · state.rs · main.rs · build.rs · capabilities/default.json
apps/desktop/src/
  lib/api/remotes.ts (ou mount_options.ts) · lib/components/RemoteManager.svelte · App wiring · mock
```

## Fases

1. Domínio puro: tipos do schema/opção, validação por tipo, allowlist (proibidas/sensitive), regra do FieldName, guarda-corpos; proptest.
2. Infra: `options/info` (parse dos blocos), `mount/mount` com `vfsOpt`/`mountOpt`; contratos HTTP.
3. Tauri: comandos e DTOs, registros triplos.
4. Frontend: client validador, campos tipados no diálogo, guarda-corpos visíveis, mock; vitest + e2e.
5. Ao vivo: mount real com `CacheMode=writes` via app/fork; evidência.

## Complexity Tracking

Sem violação de constituição. A superfície nova é o formulário tipado no diálogo existente; nenhum estado persistido.
