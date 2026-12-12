# Evidence — state-pos-promocao-459 (ciclo 122)

Base: `origin/dev@be84f28` (pós-reconciliação #460 aberta e drenada neste ciclo).
Execução local na worktree da branch em 2026-12-12T13:22–13:29Z (antes do push;
CI do head exato `[NV]` até observação ao vivo pós-push — ver rodapé).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | PASS | terminal (sem UI) |
| 2 | `gh pr view 459` | MERGED 2026-12-12T13:18:26Z, mergeCommit `50becca` | PASS | terminal |
| 3 | `gh run view 48978917234` | success, head `50becca` (~18s) | PASS | terminal |
| 4 | `gh pr view 460` | MERGED, mergeCommit `be84f28` | PASS | terminal |
| 5 | `git merge-base --is-ancestor origin/main origin/dev` | exit 0 | PASS | terminal |
| 6 | âncoras no topo do `STATE.md` | `50becca`, `48978917234`, `#460` — 1 ocorrência cada nas 10 primeiras linhas | PASS | terminal |
| 7 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Drenagem prévia neste ciclo: reconciliação #460 (`main → dev`, aberta neste ciclo
por ausência de PR) com tríade completa — diff vazio e merge-tree idêntico à
árvore de `dev` executados em worktree própria do head, CI GREEN no commit exato
(run 48978917251, event `push` em `main` com `headSha=50becca` = head do #460,
success concluído antes do merge), ACR `correct-with-findings` apenas
procedimentais (gate verde observado + merge-commit); mergeada como `be84f28`
em 2026-12-12T13:28:44Z (evidência comentada no PR #460).

Superfície de usuário: nenhuma — `N/A — sem superfície de usuário`, sem capturas
(Anexo B). CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
