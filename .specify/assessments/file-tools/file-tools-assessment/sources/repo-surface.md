# Source: repo-surface

Busca read-only no repositório (2026-12-21).

| Operação | Presente onde / ausente |
|---|---|
| `operations/publiclink` (criar) | **Presente** (só broker): `http_client.rs:316-331`, sonda `:304-306`; porta `ports.rs:494-497`; broker `overlays/broker.rs:357-376`, verbo `PUBLICLINK`, gate `:303-319`; plugins `nautilus/rclone_overlay.py:337`, `dolphin/rcloneactionplugin.cpp:134`. **Sem comando Tauri.** |
| `publiclink` com `expire` | **Presente e não ligado**: `http_client.rs:367-389`, recusa sem prova de expiração (`:336-354`); o broker nunca chama. |
| `publiclink` `unlink:true` (revogar) | **Ausente** (grep = 0). |
| `operations/check` | **Ausente** (só em sonda/assessment). |
| `operations/hashsum` | **Ausente**; o `fsinfo` já expõe a lista de hashes (`lib/api/capabilities.ts:19`). |
| `operations/size` | **Ausente**; parente diferente: `core/du` (`http_client.rs:1416`). |
| `operations/copyurl` | **Ausente**. |
| `operations/cleanup` | **Ausente** como operação. |

Specs que já cobrem parte: `005-drive-parity-rclone` (link público via broker, sem promessa de expiração), `006-max-parity-experience-rclone` (cota via `about`, expiração só com prova registrada).

Plumbing reaproveitável: `list_transfers`, `stop_transfer`, `remote_quota` (parity.rs + parity.ts + painel de transferências), histórico de transferências e o padrão de job (`operations/copyfile`, `sync_copy_async`).
