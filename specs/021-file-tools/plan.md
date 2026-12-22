# Implementation Plan: Ferramentas read-only e revogação de link

**Branch**: `feature/021-file-tools` · **Spec**: `specs/021-file-tools/spec.md` · **Data**: 2026-12-22

## Summary

Relatórios read-only por remote (verificar, hashear, medir) e revogação do link público, acionando o rclone via RC, com gate pelo mapa de capacidades (019) e `fsinfo`. Sem `copyurl`/`cleanup`.

## Technical Context

- Rust (domínio/infra/Tauri) + Svelte 5 runes/TS; sem dependência nova.
- Testes: nextest (domínio + contratos), vitest/Playwright, crate Tauri.
- Restrições: read-only exceto o `unlink` do link; guard de nome/caminho; sem segredo.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Modelo do relatório e guard puros no domínio. |
| II. Proptest | Relatório nunca inventa números (campos ausentes ficam ausentes). |
| III. Lint estrito | clippy pedantic `-D warnings`. |
| V. SDD | Spec de `decision.md` `go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta + adapter HTTP. |
| VII. Estado é do rclone | Só operações RC; nada persistido. |
| VIII. Contrato trocável | Defaults `Unavailable` honestos. |

## Project Structure

- `libs/domain/src/model.rs` - `CheckReport`, `PathMeasure`, `HashLine`.
- `libs/domain/src/ports.rs` - `operations_check`, `operations_hashsum`, `operations_size`, `public_link_unlink`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_file_tools.rs`.
- `apps/desktop/src-tauri` - comandos + DTOs + registros.
- `apps/desktop/src/lib/api/file_tools.ts`, store e painel, mock e testes.

## Complexity Tracking

Uma porta + adapter; nenhuma dependência nova.
