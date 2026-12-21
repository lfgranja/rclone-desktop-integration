# Implementation Plan: Unmount seguro com a fila de uploads

**Branch**: `feature/015-safe-unmount` · **Spec**: `specs/015-safe-unmount/spec.md` · **Data**: 2026-12-21

## Summary

Antes de desmontar (ou parar o daemon), ler a fila de uploads do VFS via `vfs/queue`, avisar com números reais quando houver pendências, e oferecer dreno observado (expiração acelerada por id + polling com timeout) com escape para o comportamento nativo. A decisão de aviso e a máquina de dreno vivem no domínio; o polling da UI repete o deadline em TS porque não importa código Rust (duplicação registrada no converge).

## Technical Context

- **Linguagem/stack**: Rust (domínio + infra RC + ponte Tauri), Svelte 5 runes + TS no frontend. Sem dependência externa nova.
- **Testes**: nextest no workspace raiz (unit + proptest do domínio), contratos HTTP com servidor fake de uma resposta, vitest/Playwright no frontend, gates do crate Tauri.
- **Alvo**: Linux desktop; o daemon é o rclone (fork pinado expõe `vfs/queue`, `vfs/stats`, `vfs/queue-set-expiry`; daemons antigos degradam para o nativo).
- **Restrições**: domínio IO-free; estado operacional pertence ao rclone; sem bloqueio rígido; timeout sempre encerra; segredos nunca cruzam a UI.
- **Escala**: app desktop; sem Android SAF nesta fatia.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Trabalho determinístico primeiro | Decisão de aviso e máquina de dreno puras, com relógio injetado; IO só nos adapters. |
| II. Invariantes via proptest | Propriedades do dreno: nunca passa do timeout, nunca remove item, snapshot vazio nunca avisa. |
| III. Lint estrito | clippy pedantic `-D warnings` nos dois workspaces, `max_width = 100`. |
| IV. Roteamento de modelo | N/A para a feature (decisão de orquestração). |
| V. Governança SDD | Spec derivado de `decision.md` com `Verdict: go`; roteiro, evidência, validate e release no ciclo. |
| VI. Adaptador/interface | Nova porta no domínio (`vfs_queue`, `vfs_queue_set_expiry`) e adapter HTTP; nenhuma chamada RC do frontend. |
| VII. Estado operacional é do rclone | Só leitura da fila + `queue-set-expiry`; nenhum estado persistido localmente. |
| VIII. Contrato de status trocável | Os métodos novos entram no trait existente e degradam honestamente quando ausentes. |

## Project Structure

### Documentation

- `specs/015-safe-unmount/spec.md` · `plan.md` · `tasks.md` · `analyze.md` · `converge.md` · `checklists/`
- `.specify/validations/safe-unmount/{test-roadmap,evidence,validate}.md` · `.specify/releases/safe-unmount/release.md` · `docs/media/015-safe-unmount/`

### Source Code

- `libs/domain/src/model.rs` — `VfsQueueItem`, `VfsQueueSnapshot`, `UnmountPrompt`, `DrainTick`.
- `libs/domain/src/service/unmount_queue.rs` (novo) — decisão pura: quando avisar, máquina de dreno (timeout, cancelamento, renovação).
- `libs/domain/src/ports.rs` + `error.rs` — `vfs_queue(fs)`, `vfs_queue_set_expiry(id, expiry)`.
- `libs/infra/src/rc/http_client.rs` — adapters `vfs/queue` e `vfs/queue-set-expiry`; `libs/infra/tests/http_vfs_queue.rs` (contratos).
- `apps/desktop/src-tauri/src/commands/remotes.rs` + `dto.rs` + registros triplos — `vfs_queue_snapshot`, `vfs_queue_set_expiry`.
- `apps/desktop/src/lib/api/remotes.ts` (validador), `stores/remotes.svelte.ts` (fluxo), `components/RemoteManager.svelte` + `DaemonClosePrompt.svelte` (diálogo), mock e testes.

## Complexity Tracking

Sem violações: uma porta nova + um adapter, nenhuma dependência externa, nenhuma persistência.
