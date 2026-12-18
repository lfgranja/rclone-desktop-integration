# Contract: setup diagnostics & daemon actions

**Commands** (modo pré-flight e pronto): `setup_diagnostics`, `setup_provision_binary`, `setup_generate_credential`, `setup_start_daemon`, `setup_stop_daemon`, `resolve_close_decision`.

## `setup_diagnostics() -> SetupDiagnosticsDto`

Acréscimo de contrato (compatível, check novo na lista fechada):

```json
{ "id": "systemd", "status": "ok" }
```

- `systemd: unavailable` ⇒ a UI mostra a causa e o caminho manual (comando copiável), e a ação de subir daemon não é ofertada.
- A sonda é a mesma do adapter (`systemctl --user show-environment`), sem novo comando IPC.

## `setup_start_daemon() -> SetupActionDto`

- Pré-condições: endpoint+credencial válidos; porta não aceitando (senão `adopted`); systemd disponível (senão `systemd_unavailable`).
- Sucesso: `{ ok: true, code: "started" }` e marca `started_this_session`.
- Falha: código fechado, string fixa secret-free.

## `setup_stop_daemon() -> SetupActionDto`

- Se a flag de sessão está marcada: para e devolve `{ ok: true, code: "stopped" }` ou código de falha.
- Se não está marcada: se a porta **não** aceita ⇒ `{ ok: true, code: "not_running" }`; se systemd inacessível e a porta aceita ⇒ `{ ok: false, code: "systemd_unavailable" }` (nunca falso sucesso).
- Daemon adotado nunca é morto.

## `resolve_close_decision({ keepDaemon: boolean }) -> { stopped: boolean }`

- Registrado nos **dois** modos (o daemon pode ser iniciado no pré-flight).
- `keepDaemon=false` ⇒ para o daemon da sessão (`stopped=true`) e fecha; `keepDaemon=true` ⇒ limpa a flag, mantém o daemon, `stopped=false`, e fecha.
- Nunca habilita a unit no login; não grava preferência.

## Registrações obrigatórias

1. `generate_handler!` em `apps/desktop/src-tauri/src/main.rs` (modo correto).
2. Lista do `AppManifest` em `apps/desktop/src-tauri/build.rs`.
3. `allow-*` em `apps/desktop/src-tauri/capabilities/default.json`.
4. Guardião de paridade de handlers atualizado (lista fechada por modo).
