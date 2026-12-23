# Evidence — contrato upstream real (rclone stock 1.76.1)

- **Data**: 2026-12-23 (host local, Fedora 45, kernel 7.3.9)
- **Venue**: host local; `rclone` upstream instalado (`/usr/bin/rclone`), daemon `rcd`
  autenticado em loopback com config temporária (`[mem] type = memory` — o
  `rclone.conf` do operador nunca é lido), mount FUSE real em memória.
- **Objetivo**: fechar a pergunta "o contrato upstream proposto (`status`,
  `percentage`, `vfs/dir-status`) pode ser verificado contra um daemon upstream
  real?" (issue rclone/rclone#8779; `[NV]` carregado desde a spec 001).

## Superfície VFS do daemon upstream `[EV]`

Comando (script versionado ao lado, reutilizável):

```bash
.specify/validations/upstream-contract-real/probe.sh /usr/bin/rclone 55732
```

Saída observada:

```text
binary: rclone v1.76.1
=== vfs methods exposed by rc/list ===
vfs/forget
vfs/list
vfs/poll-interval
vfs/queue
vfs/queue-set-expiry
vfs/refresh
vfs/stats
=== POST vfs/file-status ===
{
	"error": "couldn't find method \"vfs/file-status\"",
	"input": {},
	"path": "vfs/file-status",
	"status": 404
}

=== POST vfs/dir-status ===
{
	"error": "couldn't find method \"vfs/dir-status\"",
	"input": {},
	"path": "vfs/dir-status",
	"status": 404
}
```

O mount de `mem:` foi criado por `mount/mount` antes das consultas (o script
falha se o daemon não subir; o mount não é obrigatório para o 404, mas garante
um VFS vivo).

## Cliente de produção contra o daemon upstream real `[EV]`

```bash
RCLONE_BIN=/usr/bin/rclone cargo test -p rclone-infra --locked \
  --test real_rcd_integration -- --ignored
```

Resultado:

```text
running 7 tests
test real_rcd_config_crud_roundtrip ... ok
test real_rcd_disconnect_degrades_then_reconnect_recovers ... ok
test real_rcd_failed_copy_appears_as_failed ... ok
test real_rcd_vfs_health_reads_stats_and_disk_for_a_mount ... ok
test real_rcd_transfer_snapshot_tracks_only_real_transfers ... ok
test real_rcd_wrong_password_is_unauthorized ... ok
test real_rcd_completed_copy_appears_as_finished ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.95s
```

## Controle positivo: o mesmo probe contra o fork pinado `[EV]`

O probe também foi rodado contra o binário do fork já pinado em
`libs/infra/src/rc/provision.rs` (zip com SHA-256 `7248173a…58c9`; binário
extraído em `/var/tmp/fork/.../rclone`, SHA-256 do executável
`dc03e811…d1f2`):

```text
binary: rclone v1.76.0-beta.10544.45a804510.001-vfs-file-status
=== vfs methods exposed by rc/list ===
vfs/file-status
vfs/forget
vfs/list
vfs/poll-interval
vfs/queue
vfs/queue-set-expiry
vfs/refresh
vfs/stats
=== POST vfs/file-status ===
{"statuses":[{"error":{"code":"not_found","message":"file does not exist in mount"},
 "path":"/tmp/upstream-vfs-probe.RucKII/mnt/x.txt"}]}
=== POST vfs/dir-status ===
{"error":"couldn't find method \"vfs/dir-status\"","path":"vfs/dir-status","status":404}
```

Ou seja: o probe distingue os dois binários (o fork tem `vfs/file-status` e
responde no formato do contrato fork), e nem o fork expõe `vfs/dir-status` — o
formato upstream proposto é uma proposta da issue, não uma superfície existente.

## Conclusão

- O daemon upstream 1.76.1 **não expõe** `vfs/file-status` nem `vfs/dir-status`;
  expõe `vfs/forget`, `vfs/list`, `vfs/poll-interval`, `vfs/queue`,
  `vfs/queue-set-expiry`, `vfs/refresh` e `vfs/stats`.
- Portanto a verificação ponta a ponta do contrato upstream proposto é
  **bloqueada pelo próprio rclone** até a issue #8779 ser implementada; o
  parser upstream do produto segue coberto apenas pelos fixtures 20/20.
- O que **é** verificável hoje foi verificado: o cliente RC de produção
  (HTTP loopback, auth, CRUD de config, transferências, saúde do VFS) funciona
  contra o daemon upstream real, não só contra o fork.

## Limites

- Um binário (1.76.1, linux/amd64), um mount em memória; backends de nuvem não
  foram exercitados neste probe.
- `vfs/dir-status` foi consultado com `{"dir": ...}`; o 404 é de método
  inexistente, independente do corpo.
- O parse do formato upstream proposto continua sendo validado por fixtures,
  não por daemon real, até o upstream implementar #8779.
