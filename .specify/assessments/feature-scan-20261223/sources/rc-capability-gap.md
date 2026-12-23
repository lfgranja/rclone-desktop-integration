# Fonte primária — gap de capacidade RC (2026-12-23)

- **Método**: `rclone rcd` autenticado em loopback (ports 55741/55742) com config
  temporária `[mem] type = memory`; `rc/list` de cada binário; métodos usados pelo
  app extraídos de `libs/infra/src/rc/*.rs`.
- **Binários**: upstream `rclone v1.76.1` (`/usr/bin/rclone`) e fork pinado
  `v1.76.0-beta.10544.45a804510.001-vfs-file-status` (SHA do zip `7248173a…`).

## Números `[EV]`

- Upstream: **97** métodos RC. Fork: **98**.
- Delta do fork: **exatamente 1** método — `vfs/file-status`.
- O app usa **38** métodos (inclui `vfs/file-status`, `mount/*`, `operations/*`,
  `config/*`, `core/stats|bwlimit|du|transferred`, `job/status|stop`, `vfs/*`).

## Métodos do upstream que o app NÃO usa (relevantes ao produto)

- **Controle de cache VFS**: `vfs/forget`, `vfs/poll-interval` (o app já usa
  `vfs/queue-set-expiry`, `vfs/stats`, `vfs/queue`, `vfs/refresh`, `vfs/list`).
- **Config do rclone**: `config/paths`, `config/setpath`, `config/get`, `config/dump`,
  `config/unlock`, `config/password`, `config/unset`.
- **Operações de arquivo/dir**: `operations/cleanup`, `operations/rmdir`, `operations/rmdirs`,
  `operations/purge`, `operations/deletefile`, `operations/copyurl`, `operations/getfile`,
  `operations/uploadfile`, `operations/settier`, `operations/settierfile`, `operations/hashsumfile`.
- **Runtime do daemon**: `core/disks`, `core/gc`, `core/memstats`, `core/pid`, `core/version`,
  `core/quit`, `core/stats-delete`, `core/group-list`, `job/batch`, `job/stopgroup`, `mount/types`,
  `options/get|set|blocks|local`, `core/command`.

## Leitura

- O delta fork/upstream é mínimo: qualquer feature nova que dependa de status por
  arquivo continua presa ao fork; o resto pode ser construído sobre o upstream.
- As lacunas com maior aderência às dores já documentadas: **controle do cache VFS**
  (`vfs/forget`/`vfs/poll-interval`; dor "cache sem controle"), **config do rclone**
  (path/encrypted config) e **operações destrutivas confirmadas** no navegador de remote
  (o app já tem mkdir/delete/movefile; faltam purge/rmdir/cleanup).
- `core/command`, `config/dump` e `operations/purge` são equivalentes a shell/segredo:
  só com confirmação explícita e sem exibir valores.
- `job/list` foi deliberadamente evitado (teste fixa zero requests) e não deve voltar.
