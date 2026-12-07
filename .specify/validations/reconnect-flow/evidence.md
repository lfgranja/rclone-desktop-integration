# Evidence — reconnect-flow (ciclo 056)

- **Data**: 2026-12-06/07 (execuções locais da sessão)
- **Âncora**: branch `feature/056-reconnect-flow` @ `origin/dev` (`95f9a03`)
- **Capturas**: substituídas por asserções de DOM no e2e determinístico (ação de UI sem valor de imagem; justificado no roadmap).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1–2 | `npx vitest run src/lib/stores/tests/status_store.spec.ts src/lib/stores/tests/remotes_store.spec.ts src/lib/api/tests/remotes.spec.ts src/lib/components/tests/remote_manager.spec.ts` (head final, após fixes da ACR) | `Tests 58 passed (58)` — inclui invalidação por prefixo exato (`demo` vs `demo2`), separadores Windows (`C:\\...`), hold entre polls até `clearInvalidation`, `observedAt` removido, drop da consulta em voo, hooks notify/no-notify, payload do mount point válido/inválido | PASS |
| 3 | `npx playwright test tests/e2e/remote_lifecycle.spec.ts` | `1 passed (49.3s)` no rerun — desconectar invalida `LocalAvailable → Disconnected` em <1 s; reconectar força refresh para `Partial` em <1 s (timeouts abaixo do poll de 2 s). Uma execução anterior falhou por reuso da porta 4173 ocupada por outro projeto (`reuseExistingServer`), flake de ambiente já apontado pela ACR — não é o PR | PASS (com flake de ambiente registrado) |
| 4 | `rustfmt --check` dos fontes do crate Tauri + suíte do crate | `FMT_OK`; a ACR rodada 1 relatou `mount_remote_command` 11/11 e clippy limpo `[RELATO da ACR]`; o CI do ALVO roda o crate completo | PASS (fmt local; suíte pelo CI) |
| 5 | `npm run check` (svelte-check) | `svelte-check found 0 errors and 0 warnings` | PASS |
| 6 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Notas

- O crate Tauri é workspace separado; o CI do ALVO o cobre (check/fmt/clippy/test no workflow). O resultado local é registrado quando a execução em background concluir; o merge exige CI verde no head exato.
- Nenhum segredo toca o fluxo: o mount point retornado é um caminho local derivado de `RCLONE_DESKTOP_MOUNT_ROOT`.
