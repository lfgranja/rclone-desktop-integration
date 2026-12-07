# Test Roadmap — overlay-setup-ux assess

- **Slug**: overlay-setup-ux
- **Tipo**: GOVERNANÇA/documental (assess; nenhum comportamento de produto muda)
- **Âncora**: branch `docs/overlay-setup-ux-assess` @ `dev` (`df604dd`)
- **Superfície**: CLI/docs. Sem UI nova ⇒ captura de tela dispensada (nenhum efeito visual), pela mesma justificativa dos assess anteriores.

## Passos

1. **Cadeia do assess** — os 5 artefatos existem em `.specify/assessments/overlay-setup-ux/` (intake, research, define, shape, decide), na ordem, com `Veredito: go` restrito à fatia mínima em `decide.md`.
2. **Gates SDD** — `check_sdd_completeness.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `check_work_order_dag.py --self-test` → PASS.
3. **Escopo do diff** — somente `.specify/assessments/overlay-setup-ux/` e `.specify/validations/overlay-setup-ux/`; nenhum path de código.
4. **CI remota** + ACR independente no head exato antes do merge em `dev`.

## Rollback

Reverter o PR (aditivo, docs-only). Nenhum dado de usuário ou config é afetado.

## Automatizável?

Sim (1–4).
