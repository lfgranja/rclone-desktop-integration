# Test roadmap — parity-actions-sdd (ciclo 124)

Escopo: pacote SDD da spec 006 (specify→clarify→plan→checklist→tasks→analyze da
fatia Linux ADAPT da Option B do assess `max-parity-experience-rclone`) + stubs
`validate`/`release` no slug casado + issues R6. Sem código de produto, sem
superfície de usuário — `N/A — sem superfície de usuário`. Automatizável = sim.

Pré-condições: worktree própria a partir de `origin/dev`; R1 = `Verdict: go` em
`.specify/assessments/max-parity-experience-rclone/decision.md` (já em `dev` via #463).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` no head da branch | 4 gates PASS (spec_dirs=6, gaps=0), exit 0 | sim |
| 2 | R1: `grep 'Verdict: go' decision.md` do assess | presente na linha do campo canônico | sim |
| 3 | Arquivos da spec 006 presentes e não-vazios | spec, clarify, plan, tasks, analyze + checklists/*.md | sim |
| 4 | Tasks: contagem e estado | T001..T012, todas `[ ]` (specify não marca conclusão) | sim |
| 5 | Honestidade: FR-007/FR-009 presentes (Parar≠pausar; expiração só provada) | âncoras presentes; nenhum FR oferece pausa/pin/evict | sim |
| 6 | R6: issues `006-T###` criadas no GitHub | 12 issues com chave `<spec>-T###`, URLs no corpo do PR | sim |
| 7 | Slug casado spec↔assessment↔validate↔release | `max-parity-experience-rclone` nos 4 troncos | sim |
| 8 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (docs-only; issues R6 ficam como registro, sem código dependente).
