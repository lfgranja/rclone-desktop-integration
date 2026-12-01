# Evidence — remote-lifecycle-panel

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 218 FILES 0 ERRORS 0 WARNINGS | PASS [EV] | bg_4 |
| 2 | `npm --prefix apps/desktop run test:unit` | 4 files passed, 11 tests passed (remote_manager 4) | PASS [EV] | bg_4 |
| 3 | `npm --prefix apps/desktop run test:e2e` | Bloqueado localmente: load average ~31–40 na máquina compartilhada; dev server não fica pronto em 60s; porta 4173 ocupada por Flora. | [NV] | bg_5/bg_6 |
| 4 | CI remoto | Pendente | [NV] | - |
| 5 | Rust gates | Não aplicável: diff apenas frontend + validação; nenhum arquivo Rust alterado | N/A [EV] | `git status` |
