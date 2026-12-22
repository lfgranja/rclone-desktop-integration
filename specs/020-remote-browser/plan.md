# Implementation Plan: Navegador e operações de remote

**Branch**: `feature/020-remote-browser` · **Spec**: `specs/020-remote-browser/spec.md` · **Data**: 2026-12-21

## Summary

Navegar num remote (`operations/list`, `operations/stat`) e operar (`operations/mkdir`, `operations/movefile`, `operations/delete` confirmados, `sync/copy` async) acionando o rclone via RC, com gate pelo mapa de capacidades (019) e `operations/fsinfo`. Sem motor de sync.

## Technical Context

- Rust (domínio/infra/Tauri) + Svelte 5 runes/TS; sem dependência nova.
- Testes: nextest (domínio + contratos), vitest/Playwright, crate Tauri.
- Restrições: confirmação destrutiva; guard de nome/caminho; sem segredo; rclone executa.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Guard de caminho e decisão de habilitação puras. |
| II. Proptest | Caminho nunca escapa da raiz; ação destrutiva nunca sem intenção. |
| III. Lint estrito | clippy pedantic `-D warnings`. |
| V. SDD | Spec de `decision.md` `go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta + adapter HTTP. |
| VII. Estado é do rclone | Só operações RC; nada persistido. |
| VIII. Contrato trocável | Defaults `Unavailable` honestos. |

## Project Structure

- `libs/domain/src/model.rs` - `RemoteEntry`, `OperationTarget`.
- `libs/domain/src/service/remote_browser.rs` - validação de caminho e plano de operação.
- `libs/domain/src/ports.rs` - `operations_list`, `operations_stat`, `operations_mkdir`, `operations_movefile`, `operations_delete`, `sync_copy_async`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_operations.rs`.
- `apps/desktop/src-tauri` - comandos + DTOs + registros.
- `apps/desktop/src/lib/api/operations.ts`, store e painel do navegador, mock e testes.

## Complexity Tracking

Uma porta + adapter; nenhuma dependência nova, nenhum estado persistido.
