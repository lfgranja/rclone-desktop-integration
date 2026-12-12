# Evidence — parity-commands (ciclo 127, T007)

Base: `origin/dev@98ad90e` (+ merge de reconciliação `dd9910d` incorporado antes do PR).
Execução local na worktree da branch em 2026-12-12T20:24–21:02Z (antes do push;
CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --check` (raiz e crate Tauri) + clippy `-D warnings` (dois workspaces) | limpos (após corrigir accessors por valor→`&self`, `.await` faltantes nos wrappers e `unused_async`/`missing_errors_doc`; 7 fakes de teste do crate completados) | PASS | terminal (sem UI) |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | **240 passed, 3 skipped** | PASS | terminal |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | todas as suítes `ok` (0 failed) | PASS | terminal |
| 4 | `npm --prefix apps/desktop run check` | `svelte-check found 0 errors and 0 warnings` (após trocar `<section role=dialog>` por `<div>`) | PASS | terminal |
| 5 | `vitest run src/lib/api/tests/parity.spec.ts` | **7 passed** (validação nos dois sentidos; stop vazio não invoca) | PASS | terminal |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6`), exit 0 | PASS | terminal |
| 7 | registro triplo por grep | 6 comandos em handler + `build.rs` + capabilities | PASS | terminal |
| 8 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Drenagem prévia neste ciclo: reconciliação #486 (`main → dev`) mergeada como
`dd9910d` em 2026-12-12T20:56:13Z — diff 3-dot vazio, merge-tree ≡ árvore de `dev`,
CI GREEN nos dois runs do head exato (49021885399/49022020976), ACR
`correct-with-findings` só procedimentais (evidência comentada no PR #486).

Superfície de usuário: o modal existe no código mas está dormente até T008/T009
emitirem o item de menu; nenhum caminho exercitável nesta fatia faz IPC no mock.
Capturas: `N/A — sem superfície de usuário` exercitável (Anexo B). CI remoto no
head exato: `[NV]` até observação ao vivo pós-push.
