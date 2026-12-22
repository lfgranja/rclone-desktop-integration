# Source: rc-endpoints

Sonda ao vivo `[EV]` 2026-12-21 no fork pinado (`rclone rcd --rc-no-auth`, remote local via `config/create`; `rc/list` confirma os 7 paths).

| Método | Existe | Request (exercitado) | Response keys | Semântica |
|---|---|---|---|---|
| `operations/check` | sim | `srcFs`, `dstFs` | `differ`, `error`, `hashType`, `missingOnDst`, `missingOnSrc`, `status`, `success` | Compara árvores por hash e reporta divergências/faltantes. |
| `operations/hashsum` | sim | `fs`, `hashType` | `hashType`, `hashsum` | Hasheia cada arquivo sob `fs`. |
| `operations/size` | sim | `fs` | `bytes`, `count`, `sizeless` | Totaliza arquivos, bytes e sem-tamanho sob `fs`. |
| `operations/copyurl` | sim | `fs`, `remote`, `url` | `{}` | Transfere a URL para `fs:remote`. |
| `operations/cleanup` | sim | `fs` | envelope `{error,input,path,status}` | GC do backend; o local recusa (`status 500`, "doesn't support cleanup"). |
| `operations/publiclink` | sim | `remote` (+`fs`) | envelope | Provisiona link público; o local recusa (`status 500`). |
| `operations/fsinfo` | sim | `fs` | `Features`, `Hashes`, `MetadataInfo`, `Name`, `Precision`, `Root`, `String` | Capacidades do FS. |

Notas fixáveis:
- `operations/check`: **sem `match`** neste build; `hashType` = md5; `status` = "N differences found"; `success` = false quando há divergência; `differ`/`missingOn*`/`error` são arrays de strings.
- `operations/hashsum`: sem `hashType` é **400**; `hashsum` é **array** de `"<hex>  <relpath>"`, não mapa.
- `operations/size`: ex. `{"bytes":51,"count":4,"sizeless":0}`.
- `operations/copyurl`: `remote` obrigatório mesmo com `autoFilename`; `printFilename` não mudou a resposta.
- `operations/fsinfo`: `Features` é mapa de bool (`PublicLink`, `CleanUp`, `Move`, `PutStream`, `About`…); `Hashes` lista md5, sha1, sha256, sha512, blake3, xxh3, xxh128, quickxor, etc.
- Envelope de erro do RC (comum): `error`, `input`, `path`, `status`.
