# Evidência — registro da aprovação R4-1 (SWE)

| Passo | Ação | Saída observada | PASS/FAIL |
|---|---|---|---|
| 1 | `git diff --name-only` (worktree) | apenas ` .specify/validations/rclone-desktop-integration/validate.md` e artefatos desta validação | PASS `[EV]` |
| 2 | inspeção do bloco append-only | contém `confirmo R4-1` como origem `[TRANS]`, ressalva p95 2.15s/n=10 (2.10s/n=12), cauda 5.89s, e limites fora do R4-1; cabeçalho marca "R4 completo pendente" | PASS `[EV]` |
| 3 | CI PR | `[NV]` até checks remotos observados | `[NV]` |
