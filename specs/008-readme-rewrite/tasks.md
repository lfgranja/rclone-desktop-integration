# Tasks: README verídico do produto shipped

**Feature**: `specs/008-readme-rewrite` · **Branch**: `feature/179-readme-rewrite`
**Input**: `spec.md` (FR-001…FR-010), `plan.md`, `clarify.md` (Q1–Q3), assess `readme-rewrite` (`Verdict: go`)

- [x] T001 Reescrever `README.md` do zero (EN-primary, front door enxuto delegante) cobrindo FR-001…FR-010. [EV: arquivo de 98 linhas/7.809 B no head da worktree, 2026-12-14]
- [x] T002 Validar o head exato: padrões proibidos (SC-003), links relativos (SC-005/FR-010), cadeia de subida `main.rs:33-56` (SC-002), checklist D1–D11 (SC-001), fronteira `[NV]` (SC-004) e `bash scripts/ci/docs_gates.sh` verde. [EV: `.specify/validations/readme-rewrite/evidence.md` passos 1–8 PASS; docs_gates PASS]
- [x] T003 Registrar o ciclo: `test-roadmap.md`, `evidence.md`, `converge.md`, `validate.md` (aprovado) e `release.md` (docs-only, sem bump). [EV: artefatos versionados neste PR]
- [x] T004 Commit com paths explícitos, push e PR para `dev` (corpo Anexo D; `Issues addressed` com as chaves R6); rodada de ACR independente e correções determinísticas. [EV: PR #569; ACR round 1 = 2 high + 1 low confirmados nas primárias e corrigidos em `cd6ca48`; round 2 = correct]
- [x] T005 Recheck de CI verde no head exato; tríade completa ⇒ merge em `dev`; fechamento do ledger (done) e limpeza worktree/branch com manifesto. [EV: heavy gate PASS 9m16s no head `cd6ca48` (run 49420303091); merge `cd8df05` em 2026-12-14T23:42:42Z; issues R6 #564–#568 fechadas pelo merge]
