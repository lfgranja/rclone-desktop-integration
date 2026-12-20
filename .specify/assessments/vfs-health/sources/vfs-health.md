# Sources — eixo: saúde do cache VFS + disco por mount

- **Pergunta decisória**: o que separa `go` de `defer/kill` para expor `vfs/stats`/`core/du` num painel por mount?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = confirmado no código/docs citados ou em execução local (`rclone v1.76.1`); `[NV]` = não confirmado ao vivo.

## Resposta decisória

`go` para um painel **read-only por mount** de saúde do cache: `vfs/stats` existe no upstream v1.76 (a árvore do fork também o tem, mas o **binário pinado é `[NV]` até sonda ao vivo**), `core/du` e `mount/listmounts` existem no RC padrão, os três são `NoAuth`, e o app já é dono do daemon `rcd` onde os mounts são criados. `defer` para atribuição por mount quando houver **mais de um VFS para o mesmo fs** (o RC não endereça nenhum dos dois) e para números em tempo real (`bytesUsed` defasa). `kill` para usar `outOfSpace` como alarme de disco cheio ou `bytesUsed` como uso real de disco.

## (1) JSON do `vfs/stats` `[EV]` (v1.76.1 ao vivo; mesmos campos no v1.76.0)

```json
{
  "fs": "/path/remote:path",          // fs.ConfigString - mesma string de mount/listmounts
  "inUse": 1,                        // refcount do VFS
  "metadataCache": { "dirs": 1, "files": 0 },
  "opt": { "CacheMode": 2, "CacheMaxSize": 1073741824, /* valor de EXEMPLO com --vfs-cache-max-size=1G; default = -1 (sem limite) */
           "CacheMinFreeSpace": -1,
           "CacheMaxAge": 3600000000000, "CachePollInterval": 60000000000,
           "WriteBack": 5000000000, "WriteWait": 1000000000 /* ... demais Options */ },
  "diskCache": {                     // SÓ existe se CacheMode > off
    "path": "~/.cache/rclone/vfs/<remote>/<path>",
    "pathMeta": "~/.cache/rclone/vfsMeta/<remote>/<path>",
    "hashType": 1, "files": 1, "erroredFiles": 0, "bytesUsed": 0,
    "outOfSpace": false, "uploadsInProgress": 0, "uploadsQueued": 1
  }
}
```

Complementos: `vfs/queue` (`{queue:[{name,id,size,expiry,tries,delay,uploading}]}`), `vfs/list` (`{vfses:[...]}`).

## (2) Com `vfs-cache-mode=off` `[EV]`

`vfs/stats` responde **sem `diskCache`** (`fs`, `inUse`, `metadataCache`, `opt`), `opt.CacheMode = 0`, e `vfs/queue` devolve `{}` (`vfs.cache == nil`).

## (3) Associação mount → VFS `[EV]`

`mount/listmounts` → `{mountPoints:[{Fs,MountPoint,MountedOn}]}`; `vfs/list` → nomes; `vfs/stats fs=<nome>`; a junção é `Fs == nome em vfses`.

Armadilhas medidas:
- Mesmo fs + mesmas opções = **um VFS compartilhado** (2 mounts, 1 nome, mesmas estatísticas).
- Mesmo fs + opções diferentes = 2 VFS, mas `vfs/stats fs=<fs>` erra `more than one VFS active` e `fs=<fs>[0]` erra `no VFS found` → **não endereçável**.
- `mount/listmounts` só vê mounts do **mesmo processo** rclone.
- `MountedOn` existe no RC, mas o `MountEntry` do domínio guarda só `fs` + `mount_point`.

## (4) Cenários de painel sustentados

1. Cartão por mount: `bytesUsed` vs `opt.CacheMaxSize`, `files`, `uploadsQueued/InProgress`.
2. Disco do cache: `core/du {dir: diskCache.path}` → `Available/Free/Total` (crítico: max-size/min-free são off por default).
3. Fila de upload com "sincronizado" quando ambos 0 (definição do ncw).
4. `erroredFiles > 0` como alerta.
5. Estado honesto sem cache (`CacheMode = 0` → "sem cache em disco", ainda mostra `metadataCache`).
6. Inventário de mounts com marcação de VFS compartilhado/ambíguo.
7. Aviso antes de desmontar com uploads pendentes.
8. Crescimento do cache de metadados (`metadataCache`, `inUse`).
9. Diagnóstico de "cache cheio": `outOfSpace` + `erroredFiles` + `Available` baixo + `uploadsQueued` alto juntos.

## (5) Riscos e limites `[EV]`

- Atribuição ambígua com 2+ VFS do mesmo fs (mostrar "ambíguo", nunca adivinhar).
- `bytesUsed` não é tempo real nem uso de disco: `updateUsed()` só no cleaner (padrão 60 s); modo full usa arquivos esparsos; outros processos dividem a partição → cruzar com `core/du`.
- `outOfSpace` é flag transitória de pressão do cleaner, não medidor de disco cheio.
- Quotas podem ser ultrapassadas (checagem por intervalo; arquivos abertos não evictáveis).
- `metadataCache` é O(n) por chamada → cuidado com polling agressivo.
- `CacheMinFreeSpace` mede o `--cache-dir` global, não o cache root de cada VFS.
- Dois rclone no mesmo cache-dir com remotes sobrepostos (cache > off) podem corromper dados.
- Deriva de versão dos campos → validar payload.
- `[NV]`: comportamento do binário fork pinado; `outOfSpace` sob ENOSPC real; mounts de outro processo; Windows case-insensitive.

## O que o repo já expõe (read-only)

`/mount/listmounts`, `/core/stats`, `/operations/about` (quota do remote), `/operations/fsinfo`, `/vfs/refresh`, `/mount/mount`, `/mount/unmount` em `libs/infra/src/rc/http_client.rs`. **Não há** `vfs/stats` nem `core/du`. Domínio: `MountEntry {fs, mount_point}` (`model.rs`), porta `list_mounts` (`ports.rs`), projeção Connected/Disconnected (`remote_lifecycle.rs`).

## (6) Fontes (acesso 2026-12-20)

| # | Título | URL |
|---|--------|-----|
| rc | rclone RC — vfs/stats, core/du, mount/listmounts | https://rclone.org/rc/ |
| mnt | rclone mount — vfs-cache-mode, max-size, min-free-space, cache-dir | https://rclone.org/commands/rclone_mount/ |
| src | Código rclone v1.76.0: `vfs/rc.go`, `vfs/vfs.go`, `vfs/vfscache/cache.go`, `cmd/mountlib/rc.go`, `fs/operations/rc.go`, `lib/diskusage/diskusage_unix.go` | https://github.com/rclone/rclone/tree/v1.76.0 |
| 5816 | Issue #5816 — origem do vfs/stats (ncw) | https://github.com/rclone/rclone/issues/5816 |
| 31138 | Fórum — "Rclone rc vfs/stats - show file path" | https://forum.rclone.org/t/rclone-rc-vfs-stats-show-file-path/31138 |
| 4442 | Issue #4442 — disco cheio e cache VFS | https://github.com/rclone/rclone/issues/4442 |
| 6005 | Issue #6005 — limitar FUSE com cache cheio | https://github.com/rclone/rclone/issues/6005 |
| 8779 | Issue #8779 — status de cache por arquivo via RC | https://github.com/rclone/rclone/issues/8779 |
| 1909 | Issue #1909 — flush do cache VFS na saída | https://github.com/rclone/rclone/issues/1909 |
| fork | Fork MDMV (vfs/stats presente em `vfs/rc.go`) | https://github.com/lfgranja/rclone |
| repo | Repo local (somente leitura; raiz do checkout) | `.` |
| live | Execução local própria (`rclone rcd` + `rclone rc`, v1.76.1, 2026-12-20) | ambiente local |
