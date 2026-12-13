# Test roadmap — reconcile-524-state (ciclo 160, pós-merge #524)

Escopo: fechamento herdado do babysitter (ciclo 159) — verificação do run
de release `0.0.5-alpha` no merge do #524, reconciliação `main → dev`
(PR #525, parte 1 do ciclo) e delta factual no topo do `STATE.md` (este PR).
Sem código de produto. Superfície de usuário: nenhuma —
`N/A — sem superfície de usuário`.

Pré-condições: `dev@a642d80` (reconciliação já mergeada), `main@84bd91b` ancestral.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `gh release view v0.0.5-alpha` + asset | pré-release publicada, target `84bd91b`, `.deb` presente | sim |
| 2 | `sh scripts/ci/docs_gates.sh` na worktree | 4 gates PASS, exit 0 (STATE/prepend não quebra completude SDD) | sim |
| 3 | Leitura do diff: só o bloco novo no topo do STATE; histórico abaixo intacto | STATE com prepend puro de 7 linhas + 2 arquivos de validation (3 no total) | sim |
| 4 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |
| 5 | CI remota no head exato do PR | GREEN antes do merge | sim |

Rollback: reverter o merge do PR (STATE volta ao bloco do ciclo 144; reconciliação #525 permanece).
