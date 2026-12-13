# Evidence — parity-tests (ciclo 143, T011)

Base: `origin/dev@3a1c5f5`. Execução local na worktree da branch em
2026-12-13T10:45–10:50Z (antes do push; CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo nextest run -p rclone-infra --locked menu_items_never_calls_rc about_feature_does_not_leak` | 2 passed (broker `menu_items_never_calls_rc`, http `about_feature_does_not_leak_across_remotes`) | PASS | terminal |
| 2 | `cargo nextest run --workspace --locked` | **244 passed, 3 skipped** (incl. os 2 novos) | PASS | terminal |
| 3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + `cargo fmt --all -- --check` | clippy limpo (1 `redundant_closure` do teste novo corrigido); fmt exit 0 | PASS | terminal |
| 4 | `npm --prefix apps/desktop run test:unit` (completa) | **22 files, 137 tests passed** — incl. `transfers_panel.spec.ts` (4) e `transfers_store.spec.ts` (8, com a asserção de polling) | PASS | terminal |
| 5 | `npm --prefix apps/desktop run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal |
| 6 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | **Ran 34 tests OK (skipped=1)** — pin do `verify.sh` atualizado 32→34 | PASS | terminal |
| 7 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | PASS | terminal |
| 8 | tasks do spec 006 | T011 `[x]`; T012 segue `[ ]` | PASS | terminal |
| 9 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Evidência de comportamento por teste (não só de execução): o contador do
broker aceita conexões num listener loopback real apontado pelo cliente —
uma RPC síncrona na montagem do menu (cache primado ou frio) deixaria
conexão no backlog e falharia a asserção; o teste cross-remote conta os POSTs ao fake server (fsinfo+about
para um remote, só fsinfo para o outro); o painel SSR prova fixture,
**Parar**, concluídos, números de cota, `indisponível` explícito com outro
remote numérico ao lado, e a ausência de `paus|retomar|resume` e de
`expir|validade` no HTML renderizado; a higiene Python lê os três arquivos
de payload (py + 2 cpp) e nega literais de credencial/endpoint/pausa.

Correções de texto factual nesta fatia: contagem 32→34 no `AGENTS.md`
(três menções) e na pin do `verify.sh`; a frase do evidence do ciclo 142
que afirmava polling silencioso sem asserção agora aponta para a asserção
adicionada aqui.

Superfície de usuário: nenhuma mudança de comportamento — só testes e
texto. `N/A — sem superfície de usuário`.
CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
