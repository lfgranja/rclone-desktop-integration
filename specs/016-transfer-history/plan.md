# Implementation Plan: Histórico de transferências, reset de stats e desmontar tudo

**Branch**: `feature/016-transfer-history` · **Spec**: `specs/016-transfer-history/spec.md` · **Data**: 2026-12-21

## Summary

Adicionar ao painel: histórico de `core/transferred`, reset confirmado de `core/stats-reset` e desmontar tudo confirmado de `mount/unmountall`. Decisões puras no domínio; IO nos adapters; sem `/job/list`.

## Technical Context

- **Stack**: Rust (domínio/infra/Tauri) + Svelte 5 runes/TS. Sem dependência externa nova.
- **Testes**: nextest (unit + contratos HTTP), vitest/Playwright, gates do crate Tauri.
- **Restrições**: domínio IO-free; estado no rclone; nenhuma chamada a `/job/list`; confirmação antes de ações destrutivas; segredos nunca na UI.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Decisão de exibição e guardas de confirmação puras. |
| II. Proptest | Invariantes do histórico: falha é exatamente erro não vazio e falhas nunca excedem itens; a omissão de item incompleto é responsabilidade do adapter, coberta por contrato. |
| III. Lint estrito | clippy pedantic `-D warnings`, `max_width = 100`. |
| V. SDD | Spec de `decision.md` com `Verdict: go`; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Porta no domínio + adapter HTTP; nenhum RC no frontend. |
| VII. Estado é do rclone | Só leitura + as duas ações RC; nada persistido. |
| VIII. Contrato trocável | Métodos novos no trait com degradação `Unavailable`. |

## Project Structure

- `libs/domain/src/model.rs` - `TransferredItem`, `TransferHistory`.
- `libs/domain/src/ports.rs` - `transferred()`, `reset_stats()`, `unmount_all()`.
- `libs/infra/src/rc/http_client.rs` + `libs/infra/tests/http_transfer_history.rs`.
- `apps/desktop/src-tauri/src/commands/parity.rs` (novos comandos) + `dto.rs` + registros triplos.
- `apps/desktop/src/lib/api/parity.ts`/`transfer_history.ts`, store de transferências, painel e confirmação, mock e testes.

## Complexity Tracking

Sem violações: sem dependência nova, sem persistência, sem polling novo.
