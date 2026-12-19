# Release — design-system (VFS Observatory)

- **Slug**: `design-system`
- **Versão proposta**: `0.2.0` (SemVer MINOR; adiciona o design system e o shell visual sem quebrar o contrato de status)
- **Data**: 2026-12-02
- **Status**: **planned** — nenhum release, tag, deploy ou publicação foi executado

## Pré-release

| Item | Situação |
|---|---|
| R1 — assessment | `[EV]` `Veredito: go` em `.specify/assessments/design-system/decision.md` |
| R3 — clarify | `[EV]` três decisões resolvidas |
| R4 — validação | **pendente**; `validate.md` não aprovado |
| Gate `verify.sh` | `[EV]` CI PASS em #190 (run 46807136302, head `422ac60`); #192 mesclado em `7cb3399` |
| R6 — tasks-toissues | não executado para T001–T020 |
| Evidência visual | capturas em `docs/design-system/`; Tauri real `[NV]` |

## Mudanças propostas

- Tokens MDMV e temas claro/escuro em `apps/desktop/src/lib/styles/`.
- Shell rail/workspace/aside, estados canônicos, espectro, filtros, remotes e tema.
- Guia vivo em `/design-system`.
- `PRODUCT.md` e `DESIGN.md` como fontes de verdade visual.
- Testes Vitest/Playwright e capturas de evidência.

## Rollback

Reverter o merge da feature; não há migração de dados, schema ou estado operacional. A preferência de tema em `localStorage` é local e inofensiva.

## R7

Não emitido. A release depende de R4 aprovado, gate verde no head exato, SemVer/changelog ligando FR/T/bug, rollback e comunicação — e de decisão humana.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
