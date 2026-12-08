# Evidence — regression-workflow (ciclo 062)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/062-regression-workflow` @ `origin/dev` (`0221b9b`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | parse YAML (`yaml.safe_load`) | documento válido: chaves `on`, `permissions`, `jobs`; job `regression` com steps completos | PASS
| 2 | comparação de pins com `ci.yml` | checkout `11d5960…`, setup-python `a26af69…`, dtolnay `df2a88e…`, taiki-e `073e1fd…`, setup-node `49933ea…`, upload-artifact `ea165f8…` idênticos | PASS
| 3 | gates SDD | completeness/task-id/converge/DAG PASS | PASS (local) |
| 4 | efeito do workflow | `[NV]` até um `workflow_dispatch` real disparar o run triplo | PENDENTE no remoto |

## Correção da ACR rodada 1

Blocker F1 encontrado pela revisão: `OUT_DIR` era definido no workflow sem ser criado, e o harness só cria diretório quando `OUT_DIR` está vazio ⇒ o passo do gate falharia em todo dispatch. Corrigido com `mkdir -p "$OUT_DIR"` antes do harness (verificado: com o diretório criado, 3/3 runs idênticos e `run-1..3.log` escritos; YAML reparseado). Também aplicados os 2 lows: `concurrency` no workflow e `timeout-minutes: 15` na instalação do Playwright.
