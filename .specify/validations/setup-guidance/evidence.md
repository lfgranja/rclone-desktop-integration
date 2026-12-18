# Evidence: setup-guidance — incremento 1

Head: `1cb6eb6` · Data: 2026-12-17 · Ambiente: worktree `.specify/queue/worktrees/setup-guidance`, Node 22, dependências via `npm ci`.

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS | terminal (sem UI) |
| 2 | `npx vitest run src/lib/setup/tests/guidance.spec.ts src/lib/components/tests/first_run_setup.spec.ts` | `Test Files 2 passed (2) · Tests 8 passed (8)` | PASS | terminal |
| 3 | `npm run test:unit` | `Test Files 29 passed (29) · Tests 219 passed (219)` | PASS | terminal |
| 4 | Copiar comando na janela real | não executado nesta sessão | `[NV]` | — |
| 5 | Systemd ausente na UI | depende de T003/T007 (Rust) | `[NV]` | — |
| 6 | OAuth `oauth_port_unavailable` / authUrl copiável | depende de T012/T013 | `[NV]` | — |

## Notas

- O `node_modules` compartilhado do checkout principal apresentou `devalue` ausente; o incremento usou `npm ci` próprio na worktree (isolado, sem tocar no alheio).
- Nenhuma mudança de comportamento em runtime foi declarada além do bloco de orientação e do botão de copiar.
