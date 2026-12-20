# Sources — eixo: gate de unmount com fila de uploads

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para bloquear/avisar o unmount enquanto houver uploads pendentes?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selo**: `[EV]` = confirmado nas docs/código-fonte citados; `[NV]` = não confirmado ao vivo.

## Resposta decisória

Existe **observabilidade** (`vfs/stats`, `vfs/queue` expõem a fila de write-back) mas **não existe primitiva de espera/dreno** (o unmount do rclone cancela a fila, não a drena; nenhum endpoint espera). Logo o gate só pode ser **aviso + dreno por polling com escape forçado**, nunca bloqueio rígido, e só tem significado com `--vfs-cache-mode > off` — que **não** é o default do mount deste app.

## 1. Semântica do `vfs/queue` `[EV]`

```json
{ "queue": [ { "name": "file", "id": 123, "size": 79, "expiry": 1.5,
               "tries": 1, "delay": 5.0, "uploading": false } ] }
```

- `expiry` = segundos até o item ser elegível (pode ser negativo); `tries`/`delay` = tentativas e backoff (dobra até 5 min).
- Parâmetro `fs` obrigatório se houver mais de um VFS. Com `--vfs-cache-mode off` retorna **vazio**.
- `vfs/queue-set-expiry` (`fs?`, `id`, `expiry`, `relative?`) adianta/atrasa; erro se cache off ou id inexistente; sem efeito em item já em upload.
- `vfs/stats` expõe `diskCache.uploadsInProgress`, `uploadsQueued` (só com cache on), `files`, `bytesUsed`, `erroredFiles`, `outOfSpace`, `path`.
- A fila só contém arquivos **fechados** (entra no writeback no `Close`). Arquivo aberto para escrita não aparece.

## 2. Esperar/drenar programaticamente? `[EV]` Não como API

- RC do master expõe só `vfs/list`, `vfs/stats`, `vfs/queue`, `vfs/queue-set-expiry`; não há `vfs/sync`/`vfs/wait`.
- Issues abertas pedindo: #7091, #6490; #8767 fechada como duplicata da #6490. Workaround oficial do mantenedor (ncw): consultar o RC antes de desmontar.
- `mount/unmount` **não drena**: `MountPoint.Unmount()` → `defer m.shutdownVFS()` → cancelamento do cache. Uploads em andamento são cancelados; dirty ficam no disco e são retomados no próximo start (`reload` → `Close` → `writeback.Add`).
- `core/quit` apenas encerra o processo.
- Aceleração: `queue-set-expiry` negativo em cada id; teto é `--transfers` × banda.

## 3. O que o app faz hoje `[EV]` (repo, leitura)

- Mount: `POST /mount/mount` só com `{fs, mountPoint}`; daemon supervisionado roda `rclone rcd` sem flags de VFS → `vfs-cache-mode` fica `off`.
- Unmount: `disconnect()` → `unmount_remote` → `POST /mount/unmount {mountPoint}`, **sem confirmação nem checagem de fila**.
- Shutdown: `DaemonClosePrompt` "Parar agora"/"Manter até o logout" → `systemctl --user stop` (**sem consultar a fila**).
- Único sinal de upload integrado: `vfs/file-status` do fork (cobertura de itens apenas enfileirados `[NV]`).

## 4. Opções de design consideradas

A bloquear rígido · B avisar+confirmar com progresso · C drenar por polling e então desmontar · D desmontar já e concluir depois (nativo) · E mesmo gate na parada do daemon · F pré-requisito: tornar a fila observável via `vfsOpt` no mount.

## 5. Riscos `[EV]`

- **Falso "vazio"**: fila zero ≠ dados sincronizados (writers abertos não aparecem).
- **Cache off (default)**: fila vazia/sem diskCache; unmount com arquivo aberto falha EBUSY.
- `MountPoint.Unmount()` desliga o cache mesmo se o unmount falhar (consequência prática no app `[NV]`).
- Espera infinita: backoff até 5 min e erro permanente nunca zeram a fila → precisa timeout, cancelável e assíncrono (nunca na thread de eventos).
- Ambiguidade de `fs` com dois mounts do mesmo remote → `vfs/stats` falha.
- Superfície do fork pinado para `vfs/queue`/`vfs/stats` é `[NV]` até sondar o binário real.
- Corrida final entre a última checagem e o unmount; retomada no próximo run limita a perda com cache persistente.

## 6. Fontes

| # | Título | URL | Data |
|---|---|---|---|
| S1 | Remote controlling rclone with its API | https://rclone.org/rc/ | consultado 2026-12-20 |
| S9 | rclone mount (VFS File Caching) | https://rclone.org/commands/rclone_mount/ | consultado 2026-12-20 |
| S2 | Código rclone master (`cmd/mountlib/*`, `vfs/rc.go`, `vfs/vfscache/*`) | https://github.com/rclone/rclone | master 2026-12-20 |
| S3 | Issue #8767 | https://github.com/rclone/rclone/issues/8767 | aberta 2025-08-21 |
| S4 | Issue #6490 | https://github.com/rclone/rclone/issues/6490 | 2022-10-12 |
| S5 | Issue #7091 | https://github.com/rclone/rclone/issues/7091 | ncw 2023-06-28 |
| S6 | Issue #7309 | https://github.com/rclone/rclone/issues/7309 | 2023-09-15 |
| S7 | Fórum FR: RC VFS command | https://forum.rclone.org/t/fr-rc-vfs-command-to-upload-files-waiting-for-write-back/39343 | 2023-06-28 |
| S8 | Fórum "Does rclone mount flush writes on exit?" | https://forum.rclone.org/t/does-rclone-mount-flush-writes-on-exit/48433 | 2024-10-27 |

Repo (read-only): `libs/infra/src/rc/http_client.rs`, `rc/daemon.rs`, `rc/contract/fork.rs`, `apps/desktop/src-tauri/src/commands/{remotes,setup}.rs`, `src/main.rs`, `src/lib/stores/remotes.svelte.ts`, `lib/components/{RemoteManager,DaemonClosePrompt}.svelte`.
