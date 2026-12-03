# Evidence — docs-state-consolidation

- **Slug**: `docs-state-consolidation`
- **Data**: 2026-12-03
- **Âncora**: `dev @ 5d950ec`; `origin/main @ 7cb3399` (ancestral de `dev`, `0 10`).
- **Superfície**: docs-only; sem UI, binário ou contrato de runtime.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git diff --stat` (herdado) | `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md` (3 arquivos, +121/−109) | PASS (escopo docs) |
| 2 | `grep -c '^\- \*\*FR-' spec.md` / `SC-` | `22` / `8` | PASS |
| 2 | `grep -n 'pub enum CanonicalState' libs/domain/src/model.rs` | linha `99` (referência corrigida de `:91`) | PASS |
| 2 | `git merge-base --is-ancestor origin/main origin/dev` | exit 0; `rev-list --left-right --count` = `0 10` | PASS |
| 3 | `python3 scripts/ci/check_sdd_completeness.py --root .` | `PASS (spec_dirs=2 gaps=0 baselined=0 strict_from=88)` | PASS |
| 4 | `python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md` | `PASS (files=1 tasks=40 edges=62 cycles=0)` | PASS |
| 5 | `python3 scripts/ci/check_task_id_uniqueness.py --root .` | `PASS (tasks_files=2 duplicates=0 baselined=0)` | PASS |
| 6 | `python3 scripts/ci/check_converge_append_only.py --root .` | `PASS (files=2 baselined=2)` | PASS |
| 7 | `bash scripts/ci/check_secrets.sh` | `secrets-hygiene: PASS (scanned 919, 0 findings)` | PASS |

## Ajustes de revisão aplicados ao material herdado

- `AGENTS.md`: cadeia de autoridade restaurada para incluir `../../STACK_TECNOLOGICA_MDMV.md` (regra do HQ); referência do enum corrigida de `model.rs:91` para `model.rs:99`.
- Fatos conferidos: 22 FRs, 8 SCs, T001–T040, `dev`/`main` e ancestralidade.

## Agentic Code Review

- Revisor independente `AcrDocs197` (contexto limpo, provider distinto do autor). Achados advisory: P2 — `AGENTS.md` invertia a ordem de autoridade da constituição (`spec.md`/`plan.md` antes de ADRs); P3 — “orchestrator authorization” divergia de “autorização B9” usada em `ROADMAP.md`/`STATE.md`. Ambos corrigidos neste head; veredito do revisor: `no deterministic blocker`.

## `[NV]`

- CI do PR no head exato: reobservado após o push das correções.
- Efeitos remotos além do check de CI: `[NV]`.
