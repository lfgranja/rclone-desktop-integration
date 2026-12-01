# Roteiro de testes — remote-manager-readonly

## Escopo
- Fatia read-only da UI de remotes (T030 parcial): store Svelte 5, componente RemoteManager, wiring em App, mock de teste.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 errors | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | 4 files/10 tests PASS | sim |
| 3 | `npm --prefix apps/desktop run test:e2e` (porta 4174 por colisão 4173 com Flora) | 5/5 PASS | sim |
| 4 | `bash verify.sh` | `verify: PASS` | sim |
| 5 | CI remoto PR head exato | GREEN | sim |
