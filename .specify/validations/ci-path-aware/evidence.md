# Evidência — repaginação CI/CD path-aware (ciclo 074)

- **Issue**: [#329](https://github.com/lfgranja/rclone-desktop-integration/issues/329)
- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Data de abertura**: 2026-12-09 (UTC)

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | Parse YAML + grafo de jobs | `jobs: changes, verify_light, verify_heavy, verify`; `verify` needs `[changes, verify_light, verify_heavy]`, `if: always()`, name `verify.sh (MDMV satellite gate)` | PASS | terminal colado no PR |
| 2 | `classify_changes.sh --self-test` | `SELF-TEST: PASS` | PASS | terminal |
| 3 | Tabela-verdade do agregador | `success/success/skipped → PASS`; `success/skipped/success → PASS`; `success/success/failure → FAIL`; `success/skipped/skipped → FAIL`; `failure/skipped/skipped → FAIL`; `success/skipped/cancelled → FAIL`; `success/failure/success → FAIL` | PASS | terminal |
| 4 | PR shared (este ciclo) | run [48210265925](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48210265925) no head `51d7eaf` (pré-ACR): `classify changed scope` success, `verify.sh (heavy gate)` success (8m42s), `docs-only checks` skipped, agregador `verify.sh (MDMV satellite gate)` success | PASS | `gh pr checks` |
| 5 | PR docs-only | PR #331 MERGED `aea1c92`, run [48215058153](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48215058153) no head `a56115b`: `docs-only checks` success (7s), `verify.sh (heavy gate)` skipped, agregador success | PASS | `gh pr checks 331` |
| 6 | PR com falha plantada | PR #332 (draft, fechado sem merge), run [48215264109](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48215264109): `verify.sh (heavy gate)` **fail** (2m23s) e agregador **fail** (3s) | PASS (vermelho esperado) | `gh pr checks 332` |
| 7 | Push pós-merge em `dev` | run [48214736463](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48214736463) no merge `1741fd7`: success (scope full no push) | PASS | `gh run list --branch dev` |

## Baseline (item 1 da instrução)

- 30 runs de PR do `ci.yml` analisados em 2026-12-08: **p50 8,7 min**, p90 15,3 min,
  min 2,4, max 36,2 (runner-minutes/PR ≈ 8,7, um runner por run).
- Repositório público (`private=false`), `dev` sem proteção e sem ruleset: nenhum
  contexto requerido existe hoje; o nome histórico do job é preservado ainda assim.

## ACR — revisão independente

- Rodada 1 (`correct-with-findings`, contexto limpo; advisory, não é aprovação de plataforma):
  sem blocker/high. O agregador não pode ficar verde sem `changes=success` e ao menos um
  caminho de verificação bem-sucedido (tabela-verdade exaustiva de 64 combinações).
- **Médio corrigido**: `.specify/` continha conteúdo executável de harness classificado como
  docs-only. `classify_changes.sh` agora força `full` para
  `.specify/extensions/*`, `.specify/workflows/*`, `.specify/integrations/*`,
  `.specify/extensions.yml`, `.specify/integration.json` e `.specify/init-options.json`,
  com casos novos no self-test.
- **Lows corrigidos**: relatório de scope restaurado no job pesado; `setup-python` 3.12
  também no caminho leve.
- **Infos corrigidos**: noturno escalonado para 03:30 (evita colisão com a regressão tripla
  de segunda 04:00), `workflow_dispatch` adicionado e mensagem do agregador neutra.
- **Regressão observada e corrigida**: a tentativa de `fetch-depth` condicional
  (`cond && 0 || 1`) colapsou para `1` porque `0` é falsy nas expressões do GitHub Actions;
  o `changes` falhou com `fatal: ambiguous argument 'origin/dev...HEAD'` na run
  [48212294334](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48212294334)
  e o agregador ficou **vermelho** (`changes=failure docs=skipped heavy=skipped`) — prova
  acidental de que o agregador propaga falha. Revertido para `fetch-depth: 0` com comentário.

## Correção (2026-12-09)

- O preflight lights-out do ciclo 076 leu a proteção ao vivo: **`main` É protegido**, com
  required check `verify.sh (MDMV satellite gate)`, `enforce_admins` e force-push desabilitado;
  `dev` não é protegido. A afirmação acima de que "nenhum contexto requerido existe hoje"
  vale somente para `dev` e fica corrigida aqui por acréscimo. Nenhum merge foi afetado.
