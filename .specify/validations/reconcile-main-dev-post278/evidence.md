# Evidence — reconcile main → dev pós-PR #278

- **Data**: 2026-12-06T21:41Z (sessão do ciclo 055)
- **Âncora**: branch `docs/reconcile-post278` (merge de `origin/main` @ `d4d53f1` sobre `cd6c356`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main HEAD` | exit 0 após o merge | PASS |
| 1 | `git rev-list --left-right --count origin/main...HEAD` | `0 1` (só o merge commit local) | PASS |
| 2 | `git diff origin/dev...HEAD --stat` | `.specify/memory/STATE.md` (+1 linha no bloco corrente) + `.specify/validations/reconcile-main-dev-post278/` | PASS |
| 3 | SDD/task-id/converge/DAG | `sdd-completeness: PASS`; `task-id-uniqueness: PASS`; `converge-append-only: PASS`; `self-test: PASS (7/7)` | PASS (local) |
| 4 | CI remota `verify.sh` | observada no PR antes do merge | ver PR |
| 5 | ACR independente | rodada(s) registradas no PR | ver PR |

## Contexto

- PR #278 (`dev → main`, ciclo 054) fundido pelo SWE como `d4d53f1` — `main` deixou de ser ancestral de `dev` (`main...dev = 1 0`).
- Babysitter do ciclo 054 encerrado por cumprimento.
