# Implementation Plan: Lote de verificação

**Branch**: `feature/023-verified-gaps` · **Spec**: `specs/023-verified-gaps/spec.md` · **Data**: 2026-12-22

## Summary

Quatro testes S (validadores 018/021, SSR e e2e do controle de banda), `webServer.timeout` de 120 s no Playwright e correção do registro/mídia do Dolphin. Sem mudança de semântica do gate e sem tocar Android.

## Technical Context

- Testes Vitest/Playwright existentes + config do Playwright + docs; nenhuma dependência nova.
- Venue: CI remoto autoritativo; local com servidor aquecido para e2e.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Testes determinísticos com mocks; nenhum daemon real. |
| II. Proptest | Não aplicável: sem lógica nova de domínio (só testes). |
| III. Lint estrito | `check` do frontend limpo. |
| V. SDD | Spec do umbrella `go`; roteiro/evidência no PR. |
| VI. Adaptador/interface | Nenhuma camada nova; testes das existentes. |
| VII. Estado é do rclone | Nada persistido. |
| VIII. Contrato trocável | Validadores testados contra payloads hostis. |

## Project Structure

- `apps/desktop/playwright.config.ts` - timeout do webServer.
- `apps/desktop/src/lib/api/tests/{remotes,file_tools}.spec.ts` - validadores.
- `apps/desktop/src/lib/components/tests/transfers_panel.spec.ts` - SSR do controle de banda.
- `apps/desktop/tests/e2e/transfers.spec.ts` - e2e do controle.
- `AGENTS.md` + `docs/media/dolphin-menu-gui/` - registro corrigido.

## Complexity Tracking

Nenhuma violação: só testes, uma linha de config e docs.
