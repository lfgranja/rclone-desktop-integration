# Validação de Entrega: Android write path

- **Slug**: `android-write`
- **Data**: 2026-12-19
- **Diretório da funcionalidade**: `specs/012-android-write/`
- **Status**: em execução; **R4 não emitido** — nenhuma aprovação é inferida de testes locais.
- **Resultado da validação de entrega (R4)**: não emitido.

## Escopo a validar

- FR-001…FR-012 e SC-001…SC-006 de `specs/012-android-write/spec.md`.
- Condições do `go` (`.specify/assessments/android-write/decision.md`): superfície de escrita do AAR provada · fail-closed provado · device validado.

## Matriz (a preencher com evidência real)

| Item | Evidência | Resultado |
|---|---|---|
| SC-001 — criar/editar/renomear/apagar pela DocumentsUI no device | `[NV]` | não executado |
| SC-002 — falha deixa o original byte-idêntico | `[NV]` | não executado |
| SC-003 — zero segredos no provider | `[NV]` | não executado |
| SC-004 — path forjado fora da raiz recusado | `[NV]` | não executado |
| SC-005 — percentual só em upload | `[NV]` | não executado |
| SC-006 — JVM verde + instrumentado crítico | `[NV]` | não executado |

## Pré-condições

- Implementação mergeada em `dev`.
- Device 2201117TY disponível por adb (na leitura de 2026-12-19: `[NV]`).

## Encerramento

R4 permanece **pendente**. Este arquivo é o plano de validação, não um atestado; a mudança de status depende de execução real, captura observada e decisão do SWE.
