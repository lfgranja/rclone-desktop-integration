# Evidence — overlay-integrations assess (herdado)

- **Data**: 2026-12-06T14:52:53Z (abertura) / reexecução dos gates na mesma sessão
- **Âncora**: branch `docs/overlay-integrations-assess` @ `e17decb`, base `dev`
- **Capturas**: dispensadas — PR somente documental, sem UI ou efeito visual (passo 5 do roadmap prova o escopo por `git status`/diff). Nenhuma tela foi fingida.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_sdd_completeness.py` | `sdd-completeness: PASS (spec_dirs=2 gaps=0 baselined=0 strict_from=88)` | PASS |
| 2 | `check_task_id_uniqueness.py --root .` | `task-id-uniqueness: PASS (tasks_files=2 duplicates=0 baselined=0)` | PASS |
| 2 | `check_converge_append_only.py --root .` | `converge-append-only: PASS (files=2 baselined=2)` | PASS |
| 2 | `check_work_order_dag.py --self-test` | `self-test: PASS (7/7)` | PASS |
| 3 | `grep -c "Veredito: go" decide.md` | `2` (cabeçalho restrito ao spike + corpo) | PASS |
| 4 | leitura da tabela de `decide.md` | Uma decisão primária por proposta na prioridade do operador (Dolphin ADAPT; Nautilus/Nemo/Caja ADAPT; Thunar/PCManFM ADAPT-fallback; Windows DEFER com 3a AVOID/3b REJECT; macOS DEFER com 4a ADAPT-futuro/4b REJECT; Android ADAPT; iOS REJECT com 6b DEFER-spike) — corrigido após ACR rodada 1 | PASS |
| 5 | `git status --short` | Somente `.specify/assessments/overlay-integrations/` e `.specify/validations/overlay-integrations/` (untracked, antes do commit) | PASS |
| 6/7 | CI remota `verify.sh` | `[NV]` até o run no head exato do PR (observado via `gh pr checks` antes de qualquer merge) | PENDENTE no remoto |

## Estado remoto observado na abertura

- `gh pr list --state open` → `[]` (zero PRs para `dev/` e `main/`) `[EV]`
- PR #273 (`dev → main`, ciclo 053): `MERGED`, checks `SUCCESS` (runs 47659999623/47659964221) — promoção encerrada pelo SWE `[EV]`
- `origin/main` **não** é ancestral de `origin/dev` (`rev-list` main...dev = `1 0` na abertura; o merge commit do #273 é `bac634b`, filho de `d7486a8`): reconciliação `main → dev` pendente, em PR próprio após este `[EV]`
- Preservadas intocadas: branch local `pr181`, remota `revert-156-feature/015-rc-client` `[EV]`
