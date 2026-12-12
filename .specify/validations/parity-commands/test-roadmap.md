# Test roadmap — parity-commands (ciclo 127, fatia T007 comandos + picker)

Escopo: comandos Tauri do spec 006 (pending/confirm/cancel copy, list_transfers,
stop_transfer, remote_quota) com os três registros (handler, `build.rs`,
capabilities), DTOs sanitizados, erasure no `ErasedRcClient`, serviço do broker
retido no `AppState`, cliente de API validado no frontend e modal-picker de
destino no app (poll 2 s fora do mock). Sem lojas/painéis de transferências e
cota (T010), sem itens de menu nos shells (T008/T009), sem plugin de diálogo novo.

Superfície de usuário: o modal do picker é superfície nova, mas **dormente**
até os shells emitirem o item (T008/T009) — nenhum teste de UI real nesta fatia;
capturas: `N/A — sem superfície de usuário` exercitável (mock nunca chama IPC).
Automatizável = sim em todos os passos executáveis abaixo.

Pré-condições: worktree própria a partir de `origin/dev`; fakes loopback; mock
`?mock=1` continua determinístico (picker nunca faz poll no mock).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --check` (raiz + crate Tauri) e clippy `-D warnings` nos dois workspaces | limpos | sim |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | todos verdes | sim |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | todas as suítes ok (fakes de teste completados com os 3 métodos novos da erasure) | sim |
| 4 | `npm --prefix apps/desktop run check` (svelte-check) | 0 erros, 0 warnings | sim |
| 5 | `npm --prefix apps/desktop run test:unit -- src/lib/api/tests/parity.spec.ts` | 7 testes verdes (validação de payloads nos dois sentidos) | sim |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | sim |
| 7 | Registro triplo conferido por grep (handler/build/capabilities ×6) | 6/6 comandos nos três lugares | sim |
| 8 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (comandos somem dos três registros juntos; modal some com o poll).
