# Implementation Plan: Limitador de banda em runtime

**Branch**: `feature/022-bwlimit` · **Spec**: `specs/022-bwlimit/spec.md` · **Data**: 2026-12-22

## Summary

Consultar `core/bwlimit` ao abrir o painel e aplicar um rate validado localmente (bytes/s binário, `UP:DOWN`, `off`), exibindo o retorno canônico do daemon. Global, runtime-only, sem polling, gated pelo mapa de capacidades.

## Technical Context

- Rust (domínio/infra/Tauri) + Svelte 5 runes/TS; sem dependência nova.
- Testes: nextest (parsing do rate + contrato), vitest, crate Tauri.
- Restrições: sem persistência, sem erro Go cru, rótulo global separado da cota.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Parsing do rate puro no domínio. |
| II. Proptest | Rate aceito nunca rejeita o retorno canônico do daemon. |
| III. Lint estrito | clippy pedantic `-D warnings`. |
| V. SDD | Spec de `decision.md` `go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta + adapter HTTP. |
| VII. Estado é do rclone | Só RC; nada persistido. |
| VIII. Contrato trocável | Defaults `Unavailable` honestos. |

## Project Structure

- `libs/domain/src/model.rs` - `BandwidthState` + `parse_bandwidth_rate` puro.
- `libs/domain/src/ports.rs` - `bandwidth_state`, `set_bandwidth`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_bwlimit.rs`.
- `apps/desktop/src-tauri` - comandos `query_bandwidth`, `set_bandwidth` + registros.
- `apps/desktop/src/lib/api/bwlimit.ts`, store e painel, mock e testes.

## Complexity Tracking

Uma porta + adapter; nenhuma dependência nova.
