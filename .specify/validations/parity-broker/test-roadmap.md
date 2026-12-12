# Test roadmap — parity-broker (ciclo 126, fatia T006 broker/download-copy)

Escopo: verbo `DOWNLOAD_COPY` do broker (estaciona seleção, responde
`PICKER_REQUIRED`), serviço app-side `request/pending/confirm/cancel_download_copy`
com destino validado só no app, cache de capacidades estendido (`Copy` primado via
`fsinfo`), método `download_copy` na porta `OverlayActionBroker`. Sem emitir o item
de menu nos shells (T008/T009), sem comandos Tauri/picker (T007). Superfície de
usuário observável nova: nenhuma (protocolo interno) — `N/A — sem superfície de
usuário` além dos labs existentes. Automatizável = sim.

Pré-condições: worktree própria a partir de `origin/dev`; fakes loopback (sem `rcd` real).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets --locked -- -D warnings` | limpo | sim |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | todos verdes (incl. 3 testes novos do broker) | sim |
| 3 | Fluxo pendente: request → pending Some → confirm copia (dstFs `/`, job id) → pending consumido | PASS por asserção no fake | sim |
| 4 | Rejeições: raiz de mount, destino sob mount, destino relativo, confirm sem pendente, cancel | `InvalidRequest` pré-RPC; pendente preservado após destino inválido | sim |
| 5 | Dispatch: `DOWNLOAD_COPY` 1 path → `PICKER_REQUIRED`; 2 paths/raiz → `ERR invalid` | PASS por asserção direta em `dispatch_line` | sim |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | sim |
| 7 | Tasks do spec 006 | T006 `[x]`; T001/T007+ seguem `[ ]` | sim |
| 8 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (verbo novo dormente some; nenhum plugin emitido o consome ainda).
