# Repaginada de CI/CD — andamento (2026-12-08)

Instrução obrigatória completa: `.specify/instructions/ci-cd-repaving-80-20.md` (origem: assess `ci-cd-repaginacao-zero-path-aware` no HQ). Este arquivo é a nota de andamento deste repositório.

## Estado por fase

| Fase | Item | Estado | Evidência |
|---|---|---|---|
| Base | Nunca filtrar o trigger do workflow requerido (`paths:`) | Respeitado | `ci.yml` sem filtros de paths |
| Base | Cache de registro cargo + browsers Playwright, `concurrency` | Entregue | PR #316 |
| A1 | Job `changes` determinístico com conjunto `shared ⇒ full` | Entregue (só eco; nada é pulado) | PR #318, `scripts/ci/classify_changes.sh` (self-test 12 casos, roda na CI) |
| A1 | Canário docs-only observado num PR real | **Este PR** (job `changes` deve reportar `docs-only`) | log do job `classify changed scope` |
| A2 | Agregador único `if: always()` como required (nome do contexto preservado) + jobs condicionais | Pendente | requer canários docs-only/shared/vermelho/contexto-ausente |
| B | Sharding medido, `vitest --changed`, quarentena de flaky, cache por pool | Pendente | depende de A2 |
| C | Woodpecker/Dagger/sccache/merge queue | Opcional por medição | assess |

## Por que A2 não foi feita ainda

A troca para jobs condicionais só é segura com os quatro canários observados em runs reais (docs-only não pode pular o necessário; arquivo shared deve forçar tudo; um teste vermelho plantado deve deixar o agregador vermelho; contexto ausente deve bloquear merge). Isso exige múltiplos PRs de teste e uma janela dedicada; uma mudança parcial na única check que protege o repositório seria pior que a espera.

## Regras que valem desde já

- `verify.sh` e o contexto `verify.sh (MDMV satellite gate)` não mudam de nome nem de conteúdo sem a fase A2 completa.
- Caches só de dados baixados (registro, browsers), nunca de artefatos compilados.
- Timeouts de pré-requisitos são orçamento justificado (duas falhas medidas do mirror apt), não relaxamento de check.
