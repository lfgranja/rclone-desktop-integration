# Evidência — atualização do AGENTS.md (docs-only)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Data**: 2026-12-09 (UTC)

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | Leitura dos arquivos-fonte das duas afirmações | `tauri = "=2.13.0"` + `tauri-build = "=2.8.0"` em `apps/desktop/src-tauri/Cargo.toml`; `@tauri-apps/api`/`cli` `2.13.0` em `apps/desktop/package.json`; `.pre-commit-config.yaml` com ruff, typos, `poetry run pytest`, `poetry run mypy` | PASS | terminal |
| 2 | PR docs-only no CI path-aware | pendente (abrir após o merge do #330) | pendente | `gh pr checks` |
| 3 | Diff do PR | somente `AGENTS.md` e `.specify/validations/agents-md-refresh/` | PASS (a confirmar no PR) | `git diff --stat` |
