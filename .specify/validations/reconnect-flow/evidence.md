# Evidence — reconnect-flow (ciclo 056)

- **Data**: 2026-12-06/07 (execuções locais da sessão)
- **Âncora**: branch `feature/056-reconnect-flow` @ `origin/dev` (`95f9a03`)
- **Capturas**: substituídas por asserções de DOM no e2e determinístico (ação de UI sem valor de imagem; justificado no roadmap).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1–2 | `npx vitest run src/lib/stores/tests/status_store.spec.ts src/lib/stores/tests/remotes_store.spec.ts src/lib/components/tests/remote_manager.spec.ts` | `Test Files 3 passed (3)` · `Tests 47 passed (47)` — inclui invalidação por prefixo exato (`demo` vs `demo2`), drop da consulta em voo, hooks notify/no-notify | PASS |
| 3 | `npx playwright test tests/e2e/remote_lifecycle.spec.ts` | `1 passed (26.5s)` — desconectar invalida `LocalAvailable → Disconnected`; reconectar atualiza para `Partial` | PASS |
| 4 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` + `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | ver nota abaixo | pendente/CI |
| 5 | `npm run check` (svelte-check) | `svelte-check found 0 errors and 0 warnings` | PASS |
| 6 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Notas

- O crate Tauri é workspace separado; o CI do ALVO o cobre (check/fmt/clippy/test no workflow). O resultado local é registrado quando a execução em background concluir; o merge exige CI verde no head exato.
- Nenhum segredo toca o fluxo: o mount point retornado é um caminho local derivado de `RCLONE_DESKTOP_MOUNT_ROOT`.
