# Roteiro de testes — repaginação CI/CD path-aware (ciclo 074)

- **Slug**: `ci-path-aware`
- **Issue**: [#329](https://github.com/lfgranja/rclone-desktop-integration/issues/329)
- **Escopo**: `.github/workflows/ci.yml` (job `changes` existente; novos `verify_light`,
  `verify_heavy` e agregador `verify`) e o registro da instrução herdada.
- **IDs**: INBOX CI/CD 2026-12-08, itens 1, 2, 5 e 6; SC-008 (a regressão tripla continua
  sendo a rede de regressão semanal). Não há FR/T de produto: é mudança de CI.
- **Pré-condições**: repositório com GitHub Actions; `gh` autenticado; PR a partir de branch
  no próprio repositório (não fork), para permitir push e escrita de cache.
- **Superfícies**: CLI (`git`, `gh`) e CI (checks do PR). Não há UI de produto neste ALVO.
- **Capturas**: saída de `gh pr checks` / `gh run view --log`; não há screenshot de UI.
- **Rollback**: `git revert` do merge do PR; o workflow anterior volta. Nenhum dado,
  schema ou estado operacional é migrado.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | Parsear o YAML e o grafo de jobs | jobs `changes`, `verify_light`, `verify_heavy`, `verify`; agregador com `needs` dos três e `if: always()`; nome histórico preservado em `verify` | sim (local) |
| 2 | `sh scripts/ci/classify_changes.sh --self-test` | `SELF-TEST: PASS` | sim (local) |
| 3 | Simular a tabela-verdade do agregador | docs=success/heavy=skipped → PASS; docs=skipped/heavy=success → PASS; docs=success/heavy=failure → FAIL; ambos skipped → FAIL; changes=failure → FAIL | sim (local) |
| 4 | PR deste ciclo (toca `.github/workflows/ci.yml`, arquivo shared) | `verify_heavy` executa, `verify_light` é skipped e o agregador `verify` fica verde | sim (remoto, `gh pr checks --watch`) |
| 5 | PR docs-only (atualização do `AGENTS.md`) | `verify_light` executa, `verify_heavy` é skipped e o agregador fica verde | sim (remoto) |
| 6 | PR com falha plantada (teste deliberadamente vermelho) | o agregador `verify` fica **vermelho** | sim (remoto) |
| 7 | Push pós-merge em `dev` | `scope=full`: o caminho pesado roda no merge | sim (remoto) |

Item 4 é, por construção, o canário de arquivo shared: qualquer alteração em
`.github/workflows/*` força `full` no classificador. O cache por pool de confiança e a
prova de gate de deploy ficam como DEFER registrado no PR (o segundo é Tier 4).
