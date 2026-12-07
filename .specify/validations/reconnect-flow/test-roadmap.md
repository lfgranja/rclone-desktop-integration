# Test Roadmap — reconnect-flow (ciclo 056)

- **Slug**: reconnect-flow
- **Tipo**: IMPLEMENTAÇÃO (FR-018; T031/T032 parciais)
- **Âncora**: branch `feature/056-reconnect-flow` @ `origin/dev` (`95f9a03`)
- **Superfície**: UI real (painel Svelte em modo mock via Playwright) + Rust (comando Tauri). Capturas: e2e determinístico no lugar de screenshot (ação de UI verificada por asserção de DOM).

## Passos

1. **Invalidação no painel (Vitest)** — `invalidateUnder('/mnt/rclone/demo')` troca só os statuses sob o prefixo por `Disconnected` (sem percentual nem `observedAt` antigo), preserva irmãos com prefixo textual parecido (`demo2`), normaliza separadores Windows, mantém a apresentação entre polls até `clearInvalidation`, ignora prefixo vazio e descarta uma consulta em voo iniciada antes.
2. **Hooks de mount (Vitest)** — desconectar retorna o mount point e chama `onDisconnected`; falha não notifica; reconectar chama `onConnected`.
3. **e2e (Playwright, mock)** — remote conectado + status local → desconectar → linha vira `Disconnected` (nunca o valor antigo) → reconectar com novo status → linha atualiza sem esperar o próximo poll.
4. **Tauri (Rust)** — `unmount_remote_impl` retorna o mount point derivado; testes existentes de trim/escape/erro permanecem verdes.
5. **svelte-check** — 0 erros/0 warnings.
6. **CI remota** — `verify.sh` verde no head exato + ACR independente antes do merge.

## Rollback

Reverter o PR: o comando volta a retornar `()` e o painel volta a não invalidar. Nenhum dado persistido é afetado.

## Automatizável?

Sim, todos os passos.
