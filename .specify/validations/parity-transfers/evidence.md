# Evidence — parity-transfers (ciclo 142, T010)

Base: `origin/dev@fadbf7b`. Execução local na worktree da branch em
2026-12-13T10:07–10:10Z (antes do push; CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal (sem UI) |
| 2 | `npm --prefix apps/desktop run test:unit` (completa) | **21 files, 132 tests passed** — incl. `transfers_store.spec.ts` (7, após a rodada de correções ACR) e `parity.spec.ts` (7) | PASS | terminal |
| 3 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6`), exit 0 | PASS | terminal |
| 4 | comportamento do store (testes): single-flight, falha limpa snapshot+quotas (a asserção de que o polling não alterna `refreshing` foi adicionada no ciclo 143/T011), conjunto de nomes igual não recarrega, stop delega e atualiza | PASS por asserção | PASS | terminal |
| 5 | poll do picker (resíduo ACR 127): troca de pendente sem `null` limpa destino/checkbox/erro; erro transitório preserva o picker | PASS por leitura do diff + suíte completa verde | PASS | terminal |
| 6 | tasks do spec 006 | T010 `[x]`; T011/T012 seguem `[ ]` | PASS | terminal |
| 7 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Drenagem prévia neste ciclo: nenhum PR aberto herdado — a sessão externa do
operador já havia mergeado #493/#494/#495 e limpo as próprias worktrees
(`origin/dev@fadbf7b`, `main` ancestral, exit 0 verificados na abertura).

Superfície de usuário: painel exercitável via mock no navegador, mas nenhuma
captura é evidência de produto nesta fatia (sem PNG commitado, Anexo B);
sessão real de janela segue `[NV]` até o smoke da CI-heavy sobre este head.
CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
