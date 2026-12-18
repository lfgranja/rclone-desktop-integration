# Test roadmap — ponte de bytes Go + openDocument no device (230)

**Escopo**: `GomobileStatusBridge` (StatusBridge sobre `GomobileRpc`: remotes/status/filhos via RcloneStatusBridge; `size` por `operations/list`; `read` por `operations/getfile`), `fs()` aceitando connection-strings já qualificadas (`name:`, `:local:/path`), provider ligado ao engine Go no `onCreate` (fallback honesto sem lib nativa) e gate do `openDocument` sem exigir status VFS (decisão `android-open-document-data-path` linha 68), com fail-closed por size/read ausentes.

**Não-escopo**: status por arquivo no Android (defer com gatilho, decisão C3); DocumentsUI interativa `[NV]`.

| ID | Passo | Esperado | Estado |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` (JDK 21) | PASS | PASS [EV] 2026-12-18 |
| S2 | `./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a` em 2201117TY | 5/5 PASS | PASS [EV] 2026-12-18 (2 rodadas) |
| S3 | Host: sequência memory nomeado + copyfile + list/getfile via `rclone rcd` | Size/getfile corretos | PASS [EV] 2026-12-18 |

Detalhes e saídas em `evidence.md`.
