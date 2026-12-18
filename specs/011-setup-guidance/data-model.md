# Data Model (Phase 1)

**Feature**: setup-guidance-and-daemon-lifecycle · **Date**: 2026-12-17

Nenhum dado é persistido por esta feature. As entidades abaixo são de runtime (memória) e de contrato IPC.

## SetupDiagnosticsDto (estendido)

| Campo | Tipo | Regra |
|---|---|---|
| `rcloneAvailable` / `credentialState` / `endpointState` / `daemonState` / `portState` | existentes | inalterados |
| `systemd` | `ok` \| `unavailable` (novo check) | derivado de `systemctl --user show-environment`; nunca contém caminho de segredo |
| `actions` | lista fechada | a ação de subir daemon só aparece habilitada com `systemd = ok` |

**Invariantes**: sem bytes de segredo; `systemd = unavailable` nunca leva a segunda tentativa automática.

## SetupActionCode (vocabulário fechado)

- Existentes: `ok`, `daemon_not_running`, `systemd_unavailable`, `start_failed`, `stop_failed`, `credential_*`, `binary_*`, `port_blocked`.
- **Novo (OAuth)**: `oauth_port_unavailable` (porta 53682 ocupada/bloqueada), no vocabulário de erro de remote OAuth validado pelo frontend.

## DaemonOwnership (runtime, por processo)

```text
enum DaemonOwnership { Absent, StartedThisSession, Adopted }
```

- `startedThisSession` = `AtomicBool` existente, marcada só após start OK.
- **Invariantes**: pergunta de fechamento ⇔ `StartedThisSession`; `Adopted` nunca é parado nem perguntado; `Absent` não pergunta.

## CloseDecision (IPC)

- Evento do backend: `daemon-close-question` (sem payload secreto).
- Comando: `resolve_close_decision({ keepDaemon: bool })` → `{ stopped: bool }`.
- **Invariantes**: um único diálogo por saída; default = parar; resposta idempotente; nunca `enable` da unit; sem gravação de preferência.

## OAuthFlow (existente, singleton)

- Campos: estado da sessão (`running|stopped`), `authUrl` opcional, nome do remote parcial, porta fixa `53682`.
- **Invariantes**: cleanup (`oauthstop` + remoção do parcial) é idempotente; `authUrl` só aparece como texto copiável quando o browser falha; nenhum token em DTO/UI/log.

## GuidanceMap (frontend)

```text
Record<SetupCode | OAuthCode, { whatHappened: string; nextStep: string }>
```

- **Invariante**: exaustivo sobre a lista exportada de códigos (teste unitário).
