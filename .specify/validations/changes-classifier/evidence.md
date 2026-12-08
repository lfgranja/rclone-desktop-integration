# Evidence — changes-classifier (ciclo 067)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/067-changes-classifier` @ `origin/dev` (`1f977ae`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `sh scripts/ci/classify_changes.sh --self-test` | 12/12 PASS (docs-only, Rust, workflow, scripts/ci, Cargo.lock, Svelte, specs tasks/converge, baseline de governance, constitution, shared dentro de docs, README.md, lista vazia ⇒ full) | PASS |
| 2 | parse do `ci.yml` | 2 jobs (`changes`, `verify`), `verify.needs=changes`, 26 steps; nada condicional | PASS |
| 3 | efeito no run do PR | `[NV]` até o run; o `changes` deve reportar `full` neste PR (toca código/CI) | PENDENTE no remoto |

## Notas

- A classificação é **somente informativa** neste ciclo: nenhum job é pulado e o contexto required `verify.sh (MDMV satellite gate)` continua sendo produzido pelo job `verify` incondicional.
- O conjunto `shared ⇒ full` (lockfiles, gate, workflows, scripts/ci, toolchain/policy) é versionado dentro do script e coberto pelo self-test.
