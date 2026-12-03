# Test Roadmap — docs-state-consolidation

- **Slug**: `docs-state-consolidation`
- **Data**: 2026-12-03
- **Alvo**: herdar e finalizar a atualização documental não commitada de `AGENTS.md`, `OBJETIVO.md` e `ROADMAP.md` (estado verificado de 2026-12-02, topologia `dev`/`main`, contagem de tarefas).
- **Superfície**: documentação apenas; nenhuma UI, binário ou contrato de runtime muda.

## Pré-condições

- HEAD `dev @ 5d950ec`; `origin/main @ 7cb3399` ancestral de `dev`.
- Arquivos herdados presentes no checkout compartilhado, sem dono ativo no ledger (última unidade `done`).

## Passos

1. `git diff --stat` antes do commit: confirmar que só `AGENTS.md`, `OBJETIVO.md`, `ROADMAP.md` e `.specify/validations/docs-state-consolidation/` entram.
2. Conferir cada afirmação factual contra o repositório: 22 FRs/8 SCs (`grep -c`), T001–T040 (`tasks.md`), enum de dez estados em `libs/domain/src/model.rs:99`, `dev`/`main` e ancestralidade (`git rev-parse`, `git merge-base --is-ancestor`).
3. `python3 scripts/ci/check_sdd_completeness.py --root .`
4. `python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md`
5. `python3 scripts/ci/check_task_id_uniqueness.py --root .`
6. `python3 scripts/ci/check_converge_append_only.py --root .`
7. `bash scripts/ci/check_secrets.sh`
8. CI do PR no head exato; após merge, confirmar `dev` atualizado.

## Critério de aceite

- Nenhuma afirmação `[EV]` sem comando executado e saída observada; remoto permanece `[NV]` até o CI do PR.
- Gates 3–7 PASS (sem relaxar baseline, policy ou timeout).
- `AGENTS.md` mantém a cadeia de autoridade do HQ (constituição → `STACK_TECNOLOGICA_MDMV.md` → ADRs → spec/plan → AGENTS).
- Nenhum arquivo de código, workflow ou contrato alterado.
- Rollback: `git revert` do merge commit; nenhum efeito em produção.
