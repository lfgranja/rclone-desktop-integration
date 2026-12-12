# Evidence — parity-broker (ciclo 126, T006)

Base: `origin/dev@24a8547` (+ merge de reconciliação `32b59ae` incorporado antes do PR).
Execução local na worktree da branch em 2026-12-12T19:16–19:44Z (antes do push;
CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` + clippy workspace `-D warnings` | fmt exit 0; clippy "No issues found" (após corrigir `map_or` no Debug e `then` redundante no cache) | PASS | terminal (sem UI) |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | **240 passed, 3 skipped** (3 testes novos do broker + 3 da rodada de correções ACR: cauda profunda, `..` no destino, fresh-false do cache) | PASS | terminal |
| 3 | fluxo pendente→confirm no fake | cópia posta a `/operations/copyfile` com `dstFs:"/"`, job `9` retornado, pendente consumido | PASS | terminal |
| 4 | rejeições pré-RPC | raiz/destino-sob-mount/relativo/sem-pendente ⇒ `InvalidRequest`; pendente preservado após destino inválido | PASS | terminal |
| 5 | dispatch `DOWNLOAD_COPY` | 1 path ⇒ `PICKER_REQUIRED` + pendente; 2 paths/raiz ⇒ `ERR invalid` | PASS | terminal |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6`), exit 0 | PASS | terminal |
| 7 | tasks do spec 006 | T006 `[x]`; demais abertas inalteradas | PASS | terminal |
| 8 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Drenagem prévia neste ciclo: reconciliação #483 (`main → dev`) mergeada como
`32b59ae` em 2026-12-12T19:42:46Z — diff 3-dot vazio, merge-tree ≡ árvore de `dev`,
CI GREEN nos dois runs do head exato (49014953552/49015050804), ACR
`correct-with-findings` só procedimentais (evidência comentada no PR #483).

Superfície de usuário: nenhuma observável nova (verbo interno sem emissão em
menu nesta fatia) — `N/A — sem superfície de usuário`, sem capturas (Anexo B).
CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
