# Evidence — sonda ao vivo do fork pinado (condição comum dos 10 decisions)

- **Data**: 2026-12-20
- **Fork**: `v1.76.0-beta.10544.45a804510.001-vfs-file-status` (SHA-256 `7248173a…`, `libs/infra/src/rc/provision.rs`), host local, `rcd` em loopback com auth.
- **Script reproduzível**: `probe.sh` neste diretório.

## Resultados `[EV]`

- **`core/version`**: `v1.76.0-beta.10544.45a804510.001-vfs-file-status`.
- **`rc/list`**: **98 métodos**. Dos 34 métodos que interessam aos 10 decisions, **todos presentes**: `vfs/stats`, `vfs/queue`, `vfs/queue-set-expiry`, `vfs/list`, `vfs/forget`, `core/du`, `core/bwlimit`, `core/transferred`, `core/stats-reset`, `options/info`, `config/providers`, `operations/{size,check,hashsum,hashsumfile,list,stat,mkdir,movefile,deletefile,rmdir,purge,fsinfo,copyurl,cleanup}`, `sync/{copy,sync,move}`, `job/{status,stop,list}`, `mount/{types,unmountall}`, `rc/list`.
- **`mount/mount` com `vfsOpt:{"CacheMode":"writes"}`** (FieldName Go): aceito; `vfs/stats` mostra `opt.CacheMode = 2` e `diskCache` presente (`bytesUsed`, `erroredFiles`, `files`, `hashType`, `outOfSpace`, `path`, `pathMeta`, `uploadsInProgress`, `uploadsQueued`) → a regra "FieldName no aninhado" vale também no fork.
- **`vfs/list`**: `{ "mountPoints": { "<fs>": "<mountPoint>" }, "vfses": ["<fs>"] }`.
- **`vfs/stats`**: `inUse`, `metadataCache {dirs,files}`, `opt` (Options inteiro), `diskCache` (só com cache > off).
- **`core/du`**: `{ dir, info { Free, Available, Total } }` para um diretório local.
- **`core/bwlimit`**: consulta → `rate: "off"`, todos `-1`; aplicado `1M:100k` → `rate: "1Mi:100Ki"`, `bytesPerSecondTx: 1048576`, `bytesPerSecondRx: 102400`.
- **`config/providers`**: **69 providers, 972 options** no fork (upstream 1.76.1: 71/1007) → o schema do fork difere do upstream; sempre ler em runtime.
- **`options/info blocks=vfs,mount`**: `{ "mount": 22 opções, "vfs": 33 }`, cada opção com `Name`, `FieldName`, `Type`, `Default`, `Advanced`, `Sensitive`, `IsPassword`, `Hide`, etc.
- **`operations/fsinfo fs=probe:`**: topo `Features`, `Hashes`, `MetadataInfo`, `Name`, `Precision`, `Root`, `String`; **`Features` capitalizado** com 52 chaves, 21 true → o bug de casing do parser do app (`http_client.rs` procura `features`) se aplica ao daemon servido.

## Limites

- Um mount local; nenhum backend de nuvem nesta sonda (a escrita em nuvem foi provada em outra evidência).
- O `vfs/file-status` (método do fork) não foi exercitado aqui; já tem evidência própria.
- Escrita confinada a `/var/tmp` e ao cache VFS do rclone em `~/.cache/rclone` (criado pelo mount temporário, desmontado ao final).
