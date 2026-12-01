# Evidence — remote-manager-readonly

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 218 FILES 0 ERRORS 0 WARNINGS | PASS [EV] | terminal local |
| 2 | `npm --prefix apps/desktop run test:unit` | 4 files passed, 10 tests passed | PASS [EV] | terminal local |
| 3 | `npm --prefix apps/desktop run test:e2e` com porta 4174 (4173 ocupada por Flora Workspace local, pid 1635380) | 5 passed (18.8s) | PASS [EV, env workaround] | terminal local |
| 4 | `bash verify.sh` (porta 4174 workaround, config revertida após run) | `verify: PASS` (svelte-check 218/0, Vitest 4/10, Playwright 5/5, secrets-hygiene 407/0) | PASS [EV] | bg_58 |
| 5 | CI remoto | Pendente | [NV] | - |
