# Roteiro de testes — atualização do AGENTS.md (docs-only)

- **Slug**: `agents-md-refresh`
- **Natureza**: documentação; nenhum comportamento executável muda.
- **Escopo**: `AGENTS.md` (duas linhas: `.pre-commit-config.yaml` legado e pins exatos do Tauri).
- **Evidência de suporte**: `cat apps/desktop/src-tauri/Cargo.toml` (`tauri = "=2.13.0"`,
  `tauri-build = "=2.8.0"`), `apps/desktop/package.json` (`@tauri-apps/api`/`cli` 2.13.0) e
  `.pre-commit-config.yaml` (hooks ruff/typos/poetry pytest/mypy sobre a árvore Python legada).
- **Superfícies**: nenhuma UI; somente leitura de documentação.
- **Rollback**: `git revert` do merge.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | Comparar as afirmações novas com os arquivos-fonte | pins idênticos nos três arquivos; hooks do pre-commit apontam para a árvore legada | sim (local) |
| 2 | Abrir o PR após o merge da repaginação de CI | `changes` classifica `docs-only`; `verify_light` roda; `verify_heavy` skipped; agregador verde | sim (remoto) |
| 3 | Confirmar que nenhum arquivo executável entrou no diff | diff contém apenas `AGENTS.md` e `.specify/validations/agents-md-refresh/` | sim (local) |
