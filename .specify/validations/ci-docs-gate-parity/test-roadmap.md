# Roteiro de testes — paridade dos gates de docs no CI (ciclo 076)

- **Slug**: `ci-docs-gate-parity`
- **Origem**: ACR da promoção #334, lows #1 e #2; ACR deste ciclo, low L1.
- **Escopo**: `scripts/ci/classify_changes.sh`, `scripts/ci/docs_gates.sh` (novo),
  `verify.sh`, `.github/workflows/ci.yml`.
- **Pré-condições**: nenhuma; shell POSIX e Python do ambiente.
- **Superfícies**: CLI (self-test e script de gates) e CI (job `changes`/`verify_light`).
- **Rollback**: `git revert` do merge; nenhum estado persistido muda.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `sh scripts/ci/classify_changes.sh --self-test` | `SELF-TEST: PASS`, incluindo `docs/tool`, `docs/data.json`, `specs/001-x/example.rs`, `docs/Tool.SH` → full e `docs/notes.webp` → docs-only | sim (local) |
| 2 | `sh scripts/ci/docs_gates.sh` | os 4 gates PASS, rc=0 | sim (local) |
| 3 | Inspeção do `verify.sh` | exatamente uma chamada `sh scripts/ci/docs_gates.sh`, nenhuma linha python duplicada | sim (local) |
| 4 | Inspeção do `ci.yml` (job leve) | passo "Run SDD document gates" chama `sh scripts/ci/docs_gates.sh` | sim (local) |
| 5 | Parse YAML | jobs `changes`, `verify_light`, `verify_heavy`, `verify` | sim (local) |
| 6 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |
