# Test roadmap — reconcile-530-state (ciclo 166, pós-merge #530)

Escopo: fechamento pós-promotion #530 — verificação da release
`v0.0.6-alpha` (`.deb` + `.rpm`), reconciliação `main → dev` (PR #532,
parte 1 do ciclo) e delta factual no topo do `STATE.md` (este PR).
Sem código de produto. Superfície de usuário: nenhuma —
`N/A — sem superfície de usuário`.

Pré-condições: `dev@40563f7` (reconciliação já mergeada), `main@9b6a46e` ancestral.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `gh release view v0.0.6-alpha` + assets | pré-release publicada, target `9b6a46e`, `.deb` e `.rpm` presentes | sim |
| 2 | `sh scripts/ci/docs_gates.sh` na worktree | 4 gates PASS, exit 0 | sim |
| 3 | Leitura do diff: só o bloco novo no topo do STATE (3 arquivos no total com a validation); histórico abaixo intacto | prepend puro no STATE | sim |
| 4 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |
| 5 | CI remota no head exato do PR | GREEN antes do merge | sim |

Rollback: reverter o merge do PR (STATE volta ao bloco do ciclo 165; reconciliação #532 permanece).
