# Implementation Plan: Formulário dinâmico de remote

**Branch**: `feature/018-remote-form` · **Spec**: `specs/018-remote-form/spec.md` · **Data**: 2026-12-21

## Summary

Consultar `config/providers` quando o provedor é escolhido, renderizar as opções anunciadas de forma tipada (bool, número, enum por exemplos, segredo mascarado, texto), com avançadas recolhidas e busca; o payload final continua o mapa de parâmetros do `config/create`. Schema indisponível → texto livre atual.

## Technical Context

- **Stack**: Rust (domínio/infra/ponte Tauri) + Svelte 5 runes/TS. Sem dependência externa nova.
- **Testes**: nextest (modelo e contratos HTTP), vitest/Playwright, gates do crate Tauri.
- **Restrições**: domínio IO-free; nenhum campo inventado; segredo nunca ecoado; nenhuma escrita nova no rclone.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Montagem do payload e mapeamento de tipos puros no domínio (a UI espelha a montagem em TS, porque não importa código Rust; a versão do domínio é a testada). |
| II. Proptest | Payload nunca contém campo não anunciado nem valor vazio. |
| III. Lint estrito | clippy pedantic `-D warnings`, `max_width = 100`. |
| V. SDD | Spec de `decision.md` `go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta `config_providers` + adapter HTTP; nenhum RC no frontend. |
| VII. Estado é do rclone | Só leitura do schema; o create existente é a única escrita. |
| VIII. Contrato trocável | Método novo no trait com default `Unavailable`. |

## Project Structure

- `libs/domain/src/model.rs` - `ProviderOption`, `ProviderOptionKind`, `ProviderSchema`.
- `libs/domain/src/service/remote_form.rs` - mapeamento de tipo e montagem do payload.
- `libs/domain/src/ports.rs` - `config_providers`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_provider_options.rs`.
- `apps/desktop/src-tauri` - comando `query_provider_options`, DTO, registros triplos.
- `apps/desktop/src/lib/api/remotes.ts` + store + `RemoteManager.svelte` + mock e testes.

## Complexity Tracking

Uma porta nova + um adapter; nenhuma dependência externa, nenhuma persistência.
