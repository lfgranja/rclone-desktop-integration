# Evidence — reconcile-530-state (ciclo 166)

Parte 1 (reconciliação, PR #532): mergeada como `40563f7` em
2026-12-14T02:19:59Z após CI verde no head exato `9b6a46e` (runs
49196538946 + 49193798609, heavy e satellite) e ACR independente
**`correct`** (trees idênticas `90684c8`, `changedFiles: 0`, release
conferida). `main` ancestral de `dev` reconferido (exit 0).

Release verificada neste ciclo: run 49193798663 success; `gh release view
v0.0.6-alpha` → pré-release publicada 2026-12-14T01:48:57Z, target
`9b6a46e`, assets `.deb` 3.693.368 B e `.rpm` 3.699.061 B.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `gh release view v0.0.6-alpha` (+ assets) | tag/target/assets conferem (acima) | PASS | terminal |
| 2 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | PASS | terminal |
| 3 | diff do PR | só prepend de 7 linhas no topo do STATE + validation nova (3 arquivos no total); histórico intacto | PASS | terminal |
| 4 | ACR independente | registrada no corpo do PR | pendente no commit inicial | n/a |
| 5 | CI remota no head exato | `[NV]` até observação pós-push | pendente | n/a |

Superfície de usuário: nenhuma — `N/A — sem superfície de usuário`.
