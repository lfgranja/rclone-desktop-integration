# Idea Intake: histórico de transferências + jobs

- **Slug**: transfer-history
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #4)
- **Type**: improvement

## Idea (as captured)

> "Histórico de transferências + jobs."

## Restated

Guardar e mostrar o que já terminou (sucesso, falha, parado) além da lista ativa, com reset de contadores e painel de jobs em execução, para o usuário entender o que aconteceu depois que a linha sai do painel.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: dor #7 (GUI não mostra estado real) e concorrente #10 (fila com histórico/retry).

## First-Glance Unknowns

- [NEEDS CLARIFICATION: `core/transferred` já existe no fork e devolve o quê?]
- [NEEDS CLARIFICATION: `job/list` é consulta pontual - como usar sem violar o teste que pina zero polling contínuo?]
- [NEEDS CLARIFICATION: histórico é do rclone (stats) ou persistido pelo app? por quanto tempo?]
