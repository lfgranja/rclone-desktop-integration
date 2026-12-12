# Evidence — state-pos-promocao-455 (ciclo 121)

Base: `origin/dev@3e4a071` (pós-reconciliação #457 drenada neste ciclo).
Execução local na worktree da branch em 2026-12-12T12:42–12:53Z (antes do push;
CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | PASS | terminal (sem UI) |
| 2 | `gh pr view 455` | MERGED 2026-12-12T12:41:38Z, mergeCommit `9ccaf3d` | PASS | terminal |
| 3 | `gh run view 48975470770` | success, head `9ccaf3d` (~10s) | PASS | terminal |
| 4 | `gh pr view 457` | MERGED, mergeCommit `3e4a071` | PASS | terminal |
| 5 | `git merge-base --is-ancestor origin/main origin/dev` | exit 0 | PASS | terminal |
| 6 | âncoras no topo do `STATE.md` | `9ccaf3d`, `48975470770`, `#457` — 1 ocorrência cada nas 10 primeiras linhas | PASS | terminal |
| 7 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Drenagem prévia neste ciclo: PR #457 (reconciliação) com tríade completa —
diff vazio e merge-tree idêntico à árvore de `dev` executados em worktree própria
do head, CI GREEN no head exato (run 48975506804), ACR `correct`; mergeado como
`3e4a071` em 2026-12-12T12:52:15Z (evidência comentada no PR #457).

Superfície de usuário: nenhuma — `N/A — sem superfície de usuário`, sem capturas
(Anexo B). CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
