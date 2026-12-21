# Implementation Plan: Mapa de capacidades

**Branch**: `feature/019-capability-discovery` · **Spec**: `specs/019-capability-discovery/spec.md` · **Data**: 2026-12-21

## Summary

Consultar `rc/list` uma vez por sessão e `operations/fsinfo` por remote; expor helpers puros fail-open; consumir nos painéis recentes (histórico de transferências, desmontar tudo, opções do provedor, perfil de mounts).

## Technical Context

- Rust (domínio/infra/Tauri) + Svelte 5 runes/TS; sem dependência nova.
- Testes: nextest (domínio + contratos), vitest/Playwright, crate Tauri.
- Restrições: fail-open; sem persistência; nenhum segredo.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Helpers puros fail-open no domínio. |
| II. Proptest | Invariantes: mapa vazio nunca esconde; só esconde o não anunciado. |
| III. Lint estrito | clippy pedantic `-D warnings`. |
| V. SDD | Spec de `decision.md` `go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta + adapter HTTP. |
| VII. Estado é do rclone | Só leitura; nada persistido. |
| VIII. Contrato trocável | Defaults `Unavailable` honestos. |

## Project Structure

- `libs/domain/src/model.rs` - `CapabilityMap`, `RemoteFeatures`.
- `libs/domain/src/ports.rs` - `rc_list_methods`, `fs_info`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_capabilities.rs`.
- `apps/desktop/src-tauri` - comandos `query_capabilities`, `query_remote_features` + registros.
- `apps/desktop/src/lib/api/capabilities.ts`, store, consumidores, mock e testes.

## Complexity Tracking

Uma porta + um adapter; nenhum estado persistido.
