# Evidence — reconcile-524-state (ciclo 160)

Parte 1 (reconciliação, PR #525): mergeada como `a642d80` em
2026-12-13T21:27:10Z após CI verde no head exato `84bd91b` (runs
49164671285 + 49164947561, heavy e satellite) e ACR independente
`correct-with-findings` (trees idênticas `9422ba4`, `changedFiles: 0`).
`main` ancestral de `dev` reconferido (exit 0).

Release verificada neste ciclo: run 49164671261 success; `gh release view
v0.0.5-alpha` → pré-release publicada 2026-12-13T21:19:07Z, target
`84bd91b`, asset `.deb` de 3.693.162 B.

Issue #478 (006-T012) fechada neste ciclo com comentário de evidência
(PR #521 mergeou sem keyword de fechamento; labs PASS nos dois managers
conforme `.specify/validations/parity-copy-labs/evidence.md`).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `gh release view v0.0.5-alpha` (+ assets) | tag/target/asset conferem (acima) | PASS | terminal |
| 2 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | PASS | terminal |
| 3 | diff do PR | só prepend de 7 linhas no topo do STATE + validation nova; histórico intacto | PASS | terminal |
| 4 | ACR independente | registrada no corpo do PR | pendente no commit inicial | n/a |
| 5 | CI remota no head exato | `[NV]` até observação pós-push | pendente | n/a |

Superfície de usuário: nenhuma — `N/A — sem superfície de usuário`.
