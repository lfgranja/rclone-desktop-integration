# Test Roadmap — overlay-integrations assess (herdado)

- **Slug**: overlay-integrations
- **Tipo**: GOVERNANÇA/documental (drenagem de herança pré-ciclo 054; nenhum comportamento de produto muda)
- **Âncora**: branch `docs/overlay-integrations-assess` @ `e17decb`; base `dev`
- **Superfície**: CLI/docs (sem UI; captura de tela dispensada por ausência de efeito visual — justificativa registrada no `evidence.md`)

## Escopo e IDs

- Artefatos: `.specify/assessments/overlay-integrations/{intake,research,define,shape,decide}.md`
- Requisitos relacionados (sem alteração): FR-001, FR-004–FR-007, FR-012–FR-015, FR-020–FR-021; SC-001–SC-003, SC-007
- Fora de escopo: código de produto, tarefas T020–T026/T033–T036, R4/R7, release, reconciliação `main → dev` (PR próprio subsequente)

## Passos

1. **SDD completeness** — `python3 scripts/ci/check_sdd_completeness.py --json` → `ok:true`, sem regressões/stale.
2. **Gates documentais baratos** — `check_work_order_dag.py --self-test` (ou execução normal), `check_task_id_uniqueness.py --root .`, `check_converge_append_only.py --root .` → todos exit 0.
3. **Portaria R1 do assess** — `grep -n "Veredito: go" .specify/assessments/overlay-integrations/decide.md` → exatamente o veredito restrito ao spike (1 ocorrência no cabeçalho + 1 no corpo).
4. **Decisões por proposta** — conferir em `decide.md` uma linha por plataforma na prioridade do operador (Dolphin, Linux demais, Windows, macOS, Android, iOS) com verbo ADOPT/ADAPT/DEFER/AVOID/REJECT.
5. **Escopo do diff** — `git diff --stat origin/dev...HEAD` (após commit) / `git status --short` → somente `.specify/assessments/overlay-integrations/` e `.specify/validations/overlay-integrations/`; nenhum path de código.
6. **Segredos** — varredura completa fica no `verify.sh` da CI (`check_secrets.sh`); localmente, nenhum token/credencial foi lido ou transcrito para os artefatos.
7. **CI remota** — após abrir o PR para `dev`, contexto `verify.sh (MDMV satellite gate)` verde no head exato antes de qualquer merge.

## Rollback

Reverter o PR do assess (docs-only, aditivo): `git revert <merge-sha>`. Nenhum dado de usuário, config ou release é afetado.

## Automatizável?

Sim — todos os passos são determinísticos por CLI (1–6) ou pelo gate remoto (7). Nenhum passo exige UI real.
