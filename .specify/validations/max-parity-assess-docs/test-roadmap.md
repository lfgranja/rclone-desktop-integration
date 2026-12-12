# Test roadmap — max-parity-assess-docs (ciclo 123)

Escopo: pouso em `dev` dos artefatos herdados — assess completo
`max-parity-experience-rclone` (intake/research/problem/concept/decision + 6 sources)
e a atualização de `OBJETIVO.md` (§9/§10 + invariante) e `ROADMAP.md` (refresh
2026-12-12). Sem superfície de usuário — `N/A — sem superfície de usuário`.
Automatizável = sim em todos os passos.

Pré-condições: worktree própria a partir de `origin/dev` (`4b2cbff`); PR #462
(`dev → main`) segue aberto/GREEN na fila do SWE e absorve este pouso via `dev`.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` no head da branch | 4 gates PASS, exit 0 | sim |
| 2 | `grep 'Verdict.*go' decision.md` + `Recommended option` no `concept.md` | Verdict go + Option B ≠ none (trava R1) | sim |
| 3 | Destino das NCs no `research.md` | NC-1 e NC-3 respondidas com fonte; NC-2 residual `[NV]` nomeado | sim |
| 4 | Matriz do `decision.md`: contar linhas de disposição | 14 itens (ADOPT 1, ADAPT 5, DEFER 2, AVOID 1, REJECT 5) | sim |
| 5 | `OBJETIVO.md` contém §10 de paridade + invariante 2 com nota de realidade | âncoras presentes | sim |
| 6 | `ROADMAP.md` §1 cita `50becca`/`#462` e data 2026-12-12 | âncoras presentes (foto do momento da escrita) | sim |
| 7 | Culpa de escopo: `git diff --stat origin/dev` | só os paths declarados (2 docs + assess + esta pasta) | sim |
| 8 | ACR independente (§6, contexto limpo, sem autoavaliação) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (docs-only, sem código de produto).
