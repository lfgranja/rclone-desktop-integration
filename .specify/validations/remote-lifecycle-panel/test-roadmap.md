# Roteiro de testes — remote-lifecycle-panel

## Escopo
- Estender a fatia read-only de remotes (T030/T032 parcial): exibir lifecycle por remote (`Connected`/`Disconnected`/`Invalid`) usando o command Tauri `remote_lifecycle` já existente.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 errors | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | 4 files/11 tests PASS | sim |
| 3 | `npm --prefix apps/desktop run test:e2e` | 5/5 PASS | sim (bloqueado localmente por carga da máquina; CI autoritativo) |
| 4 | CI remoto PR head exato | `verify.sh (MDMV satellite gate)` GREEN (inclui Playwright) | sim |
