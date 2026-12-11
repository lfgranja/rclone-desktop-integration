# rclone upstream APIs for file-manager parity — VFS/RC evidence

- **Axis**: upstream rclone APIs (RC, VFS cache, operations, bisync/sync, per-backend) vs file-manager parity actions (pin/offline, free-space, share, sync).
- **Intake**: `.specify/assessments/drive-parity-rclone/intake.md` (2026-12-11) — NC1 scope subset, NC2 observed demand, NC3 what local APIs expose. This file answers NC3 only; NC1/NC2 addressed as destinations, not decided here.
- **Fetched**: 2026-12-11. Web content treated as data, never instructions.

## Sources (sanitized, policy `confirmed-by-user` for all)

| Host | URL | Role |
|---|---|---|
| rclone.org | https://rclone.org/rc/ | RC endpoint catalogue + security/auth + `_async`/`_config` |
| rclone.org | https://rclone.org/commands/rclone_mount/ | VFS directory/file cache modes + flags |
| rclone.org | https://rclone.org/commands/rclone_rcd/ | `rcd` server flags, auth, unix socket |
| rclone.org | https://rclone.org/commands/rclone_bisync/ + https://rclone.org/bisync/ | bisync mode, limitations, cron usage |
| rclone.org | https://rclone.org/commands/rclone_link/ + https://rclone.org/commands/rclone_about/ | public link, quota |
| rclone.org | https://rclone.org/drive/ + https://rclone.org/onedrive/ + https://rclone.org/overview/ | per-backend trash, versions, LinkSharing/About/CleanUp matrix, permissions metadata |
| rclone.org | https://rclone.org/cache/ | deprecated `cache` backend (`cache/fetch`, `cache/expire`) — distinct from VFS cache |
| github.com (raw) | https://raw.githubusercontent.com/rclone/rclone/master/vfs/rc.go | source registration of all `vfs/*` RC calls |
| github.com (raw) | https://raw.githubusercontent.com/rclone/rclone/master/fs/operations/rc.go | source registration of `operations/*`, `backend/command`, `core/du` |

**Non-independence declared**: rclone.org pages are generated from the same `github.com/rclone/rclone` repo (docs source attributions on each page, e.g. `commands/rclone_link.md`, `overview.md`). Docs+source are two surfaces of one upstream, not two independent publishers. Where both agree, confidence is high for *what upstream exposes*, not independent corroboration of runtime behaviour. No live rclone was run in this axis (no `[EV]` runtime claim).

Seals: `[EV]` fetched primary quoted · `[EV-mirror]` same fact on docs+source surfaces · `[MT]` missing/not found in enumerated upstream surface · `[NV]` not verified · `[INF]` inference from quoted facts. Confidence `high|medium|low`.

---

## Findings

### F1 — Upstream RC `vfs/*` surface is exactly 7 calls; no per-file status, pin, download, or evict [EV-mirror · high]

Docs catalogue (`/rc/`, "Supported commands") and source `vfs/rc.go` `init()` registrations agree verbatim:

- `vfs/forget` — "Forget files or directories in the directory cache." Params: optional `fs`; `file=*`/`dir=*` keys (any key starting `file`/`dir`); no paths = forget all. Source: `root.ForgetPath(path, fs.EntryObject|fs.EntryDirectory)` / `ForgetAll()`. This forgets **directory-cache metadata**, causing re-read from remote on next access. It does not delete VFS disk-cache file data.
- `vfs/refresh` — "Refresh the directory cache." Params: optional `fs`, `dir=*`, `recursive=true` (uses `--fast-list` if enabled); no paths = root only. Source: `readDir()` / `readDirTree()`.
- `vfs/list` — lists active VFS names under `vfses`. Source: `NoAuth: true`.
- `vfs/stats` — `diskCache{bytesUsed, files, uploadsInProgress, uploadsQueued, path, pathMeta, outOfSpace, erroredFiles}`, `metadataCache{dirs, files}`, `fs`, `inUse`, `opt`. Aggregate only; no per-file listing. Source: `NoAuth: true`.
- `vfs/queue` — upload-queue items `{name, id, size, expiry, tries, delay, uploading}`; "only useful if `--vfs-cache-mode` > off". Source: `NoAuth: true`.
- `vfs/queue-set-expiry` — params `fs` (opt), `id` (from `vfs/queue`), `expiry` (float seconds from now; large negative = ASAP), `relative` (opt bool). Errors with cache-mode off / unknown id.
- `vfs/poll-interval` — get status, or set `interval=duration` (+ opt `timeout=duration`, default wait-indefinitely per docs; source default `getTimeout` 10s when param handled in code path — docs/source wording differs slightly, flagged `[NV]` on exact default semantics) ; `interval=0` disables. Errors "poll-interval is not supported by this remote" when `pollChan == nil`.

`fs` resolution (all): if omitted and exactly one VFS active, that one; if >1, `fs` required (source `getVFS`).

**Absent upstream** `[MT · high for the enumerated surfaces]`: `vfs/file-status`, `vfs/dir-status` (as endpoints), `vfs/pin`, `vfs/download`, `vfs/evict`, `vfs/free`, `vfs/cache-*` per-file calls. None appear in the `/rc/` catalogue nor in `vfs/rc.go`. The ALVO's `/vfs/file-status` (see §ALVO) is therefore **not an upstream endpoint** on these surfaces.

> NC3 → define/shape. Parity "refresh listing" maps to `vfs/refresh|forget`; "pin/evict per file" has no RC mapping.

### F2 — VFS cache modes provide automatic caching/eviction, not a pin contract [EV-mirror · high]

From `rclone mount` docs (VFS File Caching), quoted flags/defaults:

```
--vfs-cache-mode CacheMode             Cache mode off|minimal|writes|full (default off)
--vfs-cache-max-age duration           Max time since last access (default 1h0m0s)
--vfs-cache-max-size SizeSuffix        Max total size (default off)
--vfs-cache-min-free-space SizeSuffix  Target minimum free space on cache disk (default off)
--vfs-cache-poll-interval duration     Interval to poll cache for stale objects (default 1m0s)
--vfs-write-back duration              Time to writeback after last use (default 5s)
--dir-cache-time duration              Time to cache directory entries (default 5m0s)
--poll-interval duration               Must be < dir-cache-time; only supported remotes; 0 disables (default 1m)
```

- `off` (default): read/write directly, no disk cache; no read+write open, no seek-on-write, no retry.
- `minimal`: like `off` except read+write files buffered to disk.
- `writes`: read-only streams direct; write/read-write buffered to disk; supports normal FS ops; failed uploads retried.
- `full`: all reads+writes buffered to disk as **sparse files**; rclone tracks downloaded ranges (`--buffer-size` in RAM + `--vfs-read-ahead` on disk). Reads download on demand, chunked (default `--vfs-read-chunk-size 128M`).

Eviction semantics (quoted): checked every `--vfs-cache-poll-interval`; **open files cannot be evicted**; excess evicts **least-recently-accessed first**; `--vfs-cache-max-age` evicts by time-since-last-access (access resets timer). Docs warn: do not run two rclone copies on same VFS cache with overlapping remotes when mode > off (possible corruption; use separate `--cache-dir`).

**No pin flag/RC found** `[MT · high]`: no `--vfs-cache-*pin*`, no RC to exempt a file from eviction or guarantee offline retention. Reading a file in `full` mode populates sparse ranges incidentally; that is demand-fetch, not "make available offline" with retention guarantee. "Free up space" per file likewise absent: only automatic age/size pressure, or deleting cache-dir files outside the API (not an RC contract). `[INF · medium]` building pin/free-space on top would need rclone-side support or fragile cache-dir manipulation, with the multi-instance corruption caveat above.

Directory-cache timing separate from file cache: `--dir-cache-time` (default `5m0s`) + `--poll-interval` (default `1m0s`, supported remotes only). External changes seen after dir-cache expiry or within poll interval. `SIGHUP` flushes all directory caches (mount docs).

> NC3 → define. A narrowed scope could expose "download now" as *read-through* (open/read) or `operations/copyfile` to local (F3), but cannot promise pin retention semantics upstream.

### F3 — `operations/*` covers remote-DATA actions, not VFS-cache actions [EV-mirror · high]

Docs catalogue + `fs/operations/rc.go` source agree. Load-bearing subset (params quoted):

| Endpoint | Params (quoted) | Parity relevance |
|---|---|---|
| `operations/list` | `fs`, `remote`, `opt{recurse, noModTime, showEncrypted, showOrigIDs, showHash, noMimeType, dirsOnly, filesOnly, metadata, hashTypes}` → `list` (lsjson shape) | browse remote directly (bypasses mount path) |
| `operations/stat` | `fs`, `remote`, `opt` (as list) → `item` (null if not found) | single-item remote info |
| `operations/about` | `fs` → as `rclone about --json` | quota/used/free/trashed **iff backend About feature**; source errors `"%v doesn't support about"` otherwise |
| `operations/copyfile` | `srcFs`, `srcRemote`, `dstFs`, `dstRemote` | copy one file remote↔local/remote (download = dstFs local `/`) |
| `operations/movefile` | same | move/rename one file |
| `operations/delete` / `deletefile` | `fs` (+`remote` for deletefile) | remove files (backend trash semantics, F5) |
| `operations/purge` | `fs`, `remote` | remove dir + all contents (destructive) |
| `operations/mkdir`, `rmdir`, `rmdirs{leaveRoot}` | `fs`, `remote` | dir ops |
| `operations/cleanup` | `fs` | "Remove trashed files in the remote or path" — backend CleanUp semantics differ (F5) |
| `operations/publiclink` | `fs`, `remote`, `unlink` (opt), `expire` (opt, e.g. `"1d"`) → `url` | create/remove public link **iff backend PublicLink** (F4) |
| `operations/size` | `fs` → `count`, `bytes` | tree size |
| `operations/fsinfo` | `fs` → `Features{About, CleanUp, Command, Copy, Move, DirMove, PublicLink, Purge, …}` | runtime capability probe per remote |
| `operations/check`, `hashsum`, `hashsumfile`, `getfile` (2MiB cap, `base64` opt), `copyurl`, `uploadfile`, `index`, `settier`/`settierfile` | as docs | integrity/content admin, not file-manager core |

Long ops: docs recommend `_async=true` (or `Prefer: respond-async`) for `sync/sync`, `sync/copy`, `sync/move`, `operations/purge`; job query via `job/status`, `job/list`, `job/stop`, `job/stopgroup`.

`backend/command` (`command`, `fs`, `arg[]`, `opt{}` → `result`) runs a backend-specific command iff `Features().Command`; source errors `"%v: doesn't support backend commands"` otherwise. This is the hook for per-backend extras (F5), not a uniform share API.

> NC3 → shape. Copy/download/share-link/delete/quota actions are implementable via RC **subject to per-backend feature flags probed by `operations/fsinfo`**. None of them pin/evict VFS cache.

### F4 — "Share" upstream = public link only, backend-dependent [EV · high]

- `rclone link` docs: "Create, retrieve or remove a public link"; `--expire` default off (else 100 years per RC/command text), `--unlink` removes; "not all backends support the --expire flag… not all backends support --unlink"; default link is "least constraints — e.g. no expiry, no password protection, accessible without account".
- Overview optional-features matrix (`LinkSharing` column): Drive ✔, OneDrive ✔; Local ✖, S3 ✔, many others ✖/✔ mixed. Definition quoted: "Sets the necessary permissions on a file or folder and prints a link that allows others to access them, even if they don't have an account".
- OneDrive link options (`--onedrive-link-scope` anonymous|organization, `--onedrive-link-type` view|edit|embed (embed Personal only), `--onedrive-link-password`) exist as **backend config**, not RC params on `operations/publiclink` (RC takes only `fs/remote/unlink/expire`).

**No uniform per-user share/permissions-management RC** `[MT · high]`: no `operations/share`, no grant-user/revoke/list-collaborators endpoint in the catalogue. OneDrive/Drive **permissions metadata** exists behind `--*-metadata-permissions` (default `off`) and `operations/list opt.metadata=true` / `-M` copy propagation — e.g. OneDrive permissions JSON `{id, grantedTo/grantedToIdentities, link, roles, shareId}` with read/write/update-role/remove semantics and caveats (extra API calls, owner irremovable, conflicting-permission failures). That is metadata sync plumbing, not a file-manager "Share…" action `[INF · medium]`. Drive page similarly exposes `--drive-metadata-permissions` (default off, Bits read/write/failok) and owner-metadata limits (no owner-set on Shared Drives, email on transfer).

> NC1/NC3 → define. Narrowed "copy public link" is upstream-supported for Drive/OneDrive; full OneDrive/Drive-style per-person sharing UI is not an RC feature — would be provider-specific construction.

### F5 — Per-backend variance that breaks uniform parity claims [EV · high]

Overview matrix + backend pages (Drive ✔/OneDrive ✔ unless noted):

- **About**: both ✔. Fields `total/used/free/trashed/other` (`rclone about --json`); incomplete/unlimited values omitted; backends without About error (source F3). Mount size derives from About; absent → 1PiB assumed.
- **CleanUp**: both ✔ but **different meaning**: Drive `cleanup` permanently empties trash (async, "minutes to days", no output); OneDrive `cleanup` deletes all but current version per file (slow traversal). Uniform "empty trash" action is therefore false.
- **Trash/delete**: Drive delete → trash by default (`--drive-use-trash=true` default); OneDrive delete → recycle bin; OneDrive page quoted: "Microsoft doesn't provide an API to permanently delete files, nor to empty the trash" (use MS apps/website; `--onedrive-hard-delete` flag exists per advanced options for permanent delete — tension flagged, backend/page-specific). Restore: Drive backend commands list includes `untrash` (via `backend/command`); no equivalent OneDrive backend-command restore found on its page `[MT · medium]`.
- **Versions/revisions**: Drive stores revisions (policy quoted: deleted after 30 days or 100 revisions, don't count quota); OneDrive creates versions on overwrite/modtime-set (count quota; `--onedrive-no-versions` mitigates). **No RC endpoint to list/restore versions** in catalogue `[MT · high]`.
- **Copy/Move/DirMove/Purge**: both ✔ on overview; server-side when supported, else download+upload / copy+delete simulation (overview Copy/Move text). Cross-config server-side needs flags (e.g. `--drive-server-side-across-configs` deprecated→global).
- **Poll/change-notify**: `vfs/poll-interval` only works when backend supports polling (`pollChan != nil`); capability is per-remote runtime, discoverable only by calling it / `operations/fsinfo Features.ChangeNotify` shape `[INF · medium]`.

> NC3 → define/shape. Any parity action must be gated on `operations/fsinfo` features + backend, never assumed uniform Drive≈OneDrive≈local.

### F6 — Sync modes are separate batch engines, not a mount-integrated continuous sync [EV · high]

RC `sync/*` (docs+source surface): `sync/copy{srcFs,dstFs}`, `sync/move{srcFs,dstFs,deleteEmptySrcDirs}`, `sync/sync{srcFs,dstFs}` (mirror: destination deletions propagated), `sync/bisync{path1,path2,dryRun,maxDelete,backupDir1/2,checkAccess,compare,conflictResolve,conflictLoser,conflictSuffix,resync,resyncMode,recover,resilient,…}`. All accept `_config`/`_filter`/`_async` special params (RC docs).

Bisync (full manual): advanced command; retains prior listings in workdir (`~/.cache/rclone/bisync` Linux quoted); each run lists both sides, propagates New/Newer/Older/Deleted, renames conflicts (`<file>.conflict1/2` default `num` loser action); safety: `--max-delete` default 50% abort, `--check-access` `RCLONE_TEST` files, empty-listing abort, lock files (`--max-lock`), `--resilient/--recover/--conflict-resolve newer` recommended for cron set-and-forget. Limitations section stresses data-loss risk if manual not followed. **No daemon/continuous-watch mode described**; examples use cron/systemd-style scheduling. Mount ≠ sync: mount docs contrast — "File systems expect things to be 100% reliable… rclone mount can't use retries in the same way" vs sync/copy retry coping; VFS caching is the mitigation.

`cache/*` RC (`cache/expire{remote,withData}`, `cache/fetch{chunks,file=*}` "Ensure the specified file chunks are cached on disk", `cache/stats`) belongs to the **deprecated cache backend** (Tier 5, "phased out in favour of the VFS caching layer"), not VFS mount cache. `cache/fetch` is chunk prefetch for that backend only `[EV · high]`. Not a VFS pin API.

**Pause/resume**: no sync-pause RC `[MT · medium]`; only job control (`job/stop`, `job/stopgroup`) and process quit (`core/quit`). Selective-folder sync = filters (`_filter`, bisync `--filters-file` with hash-guard requiring `--resync` on change).

> NC1/NC3 → define. "Continuous bidirectional sync with pause UI" = operating bisync/sync as a scheduled batch service + own lifecycle/state, i.e. wrapping/building a sync-engine shell — not flipping a mount flag.

### F7 — RC authentication: all-or-nothing, shell-equivalent; loopback default [EV · high]

RC Security section (quoted substance): "Access to the rc API is equivalent to shell access as the user running rclone"; callers can run OS commands (`core/command`), read/write any reachable file (`operations/*`/`sync/*` on `local`), read stored credentials (`config/dump`), change behaviour (`options/set`), stop process (`core/quit`). "There is currently no per-endpoint capability or scope system: authentication is all-or-nothing."

- Default bind `localhost:5572` (`--rc-addr`, default `"localhost:5572"`); `rcd` doc: "By default it only listens on localhost".
- By default, remote-accessing methods require auth setup; docs example: "`operations/list` is denied… as is `sync/copy`" without auth or `--rc-no-auth`. `--rc-no-auth` warning: anyone reaching port gets whole API; never on network-reachable bind; loopback still means every local user/program. Safer alternative quoted: unix socket in owner-only dir (`--rc-addr unix:///run/user/1000/rclone.sock`).
- Auth mechanisms: `--rc-user`/`--rc-pass`, `--rc-htpasswd`, `--rc-user-from-header` (trusted proxy), client-cert CN (`--rc-client-ca`), TLS via `--rc-cert/--rc-key` + `--rc-min-tls-version` (default `tls1.0` quoted). DNS-rebinding guards: `--rc-allow-host`, `--rc-allow-origin` (CORS off by default).
- **NoAuth exceptions in source**: `vfs/list`, `vfs/stats`, `vfs/queue`, `cache/stats` (and `core/du`) registered `NoAuth: true`. Everything mutating (`vfs/forget`, `vfs/refresh`, `vfs/queue-set-expiry`, `vfs/poll-interval`, all `operations/*`, `sync/*`, `backend/command`) requires auth (or `--rc-no-auth`) per catalogue/source pattern `[EV-mirror · medium-high]` (absence of NoAuth flag + security text).

Implication for file-manager actions: any context-menu action hitting RC mutating endpoints inherits shell-equivalent authority. There is no scoped "only pin/refresh allowed" token upstream. `[INF · high]` — least-privilege action surface would have to be enforced by a local broker in the ALVO, not by rclone auth.

> NC3 → shape/define (security constraint). Narrowed action scope does not shrink RC privilege unless ALVO brokers calls.

---

## ALVO today (separate facts — local code, read-only grep)

Scope: `libs/infra/src/rc/http_client.rs` (+ contract parsers). Out-of-scope trees ignored per repo AGENTS.

Endpoints actually consumed `[EV · high, local grep 2026-12-11]`:

| Path | Use in ALVO |
|---|---|
| `/vfs/file-status` (`DEFAULT_PATH`, POST `{paths:[…]}`) | `query_status` — **fork-specific status contract; not in upstream catalogue (F1)** |
| `/config/listremotes` | `list_remotes` |
| `/mount/listmounts` | `list_mounts` |
| `/config/create`, `/config/update`, `/config/delete` | remote CRUD |
| `/mount/mount`, `/mount/unmount` | mount lifecycle (options left at defaults per code comment) |

Contract parsing (`libs/infra/src/rc/contract/upstream.rs`): accepts upstream-shaped payloads with `cases[].status` and nested `vfs/dir-status` **object keys in the response** — a payload shape, not calls to upstream `vfs/dir-status` endpoints (none exist, F1).

**Not consumed today** `[EV · high, grep for `"/(vfs|config|mount|operations|sync|core|cache)/…"` in `libs/` returned only the 8 paths above]`: no `vfs/forget|refresh|list|stats|queue|poll-interval`, no `operations/*`, no `sync/*`, no `cache/*`, no `backend/command`, no `job/*`. ALVO today is a read/status + config/mount observer; every parity action in F2–F6 would be new consumption (or new upstream work).

Transport note (ALVO policy, not upstream): loopback-only validated before socket, Basic-auth header, 5s timeouts — stricter than upstream defaults (F7). Kept separate from upstream facts above.

---

## Evidence Against the Idea (gaps forcing engine/hack construction)

1. **No pin/offline/free-space VFS API (F1/F2)** `[MT · high]`: "Always keep on this device" / "Free up space" have no RC equivalent, no retention guarantee, no per-file evict. Approximations (read-to-prefetch sparse ranges; `sync/copy`/`copyfile` to a local folder; chmod/cache-dir file deletion) change semantics and hit the documented same-cache multi-instance corruption caveat. True parity here = upstream feature or own download/cache manager.
2. **No per-file upstream status** `[MT · high]`: ALVO's status richness depends on fork `/vfs/file-status`. Stock upstream offers only aggregate `vfs/stats`/`queue` + `core/stats`. Upstream-only parity observation is coarser.
3. **Share is public-link only (F4)** `[EV · high]`: per-person sharing, permission lists, "shared with me" management UI have no uniform RC. OneDrive/Drive permissions-metadata plumbing (opt-in, default off, extra API calls, divergent schemas) is not a share action.
4. **No version/activity/trash-restore parity (F5)** `[MT/EV]`: revisions/versions stored provider-side with no list/restore RC; trash-empty semantics diverge (Drive async purge vs OneDrive version purge vs "no permanent-delete API"); restore is backend-command-specific at best.
5. **Continuous sync is not mount (F6)** `[EV · high]`: bisync/sync are batch, listing-diff engines with resync/conflict/lock safety machinery and documented data-loss footguns. Pausable, selective, always-on sync with error-resolution UI = building/operating a sync service shell (scheduler, state, conflict UX), not exposing mount state.
6. **RC privilege is shell-equivalent, all-or-nothing (F7)** `[EV · high]`: wiring Dolphin/Nautilus actions straight to RC grants full API to any local caller reaching the port (auth permitting). Safe narrowed actions require an ALVO-side broker/enforcement layer.
7. **Polling/change-notify is per-backend optional (F5/F1)** `[EV · medium]`: `vfs/poll-interval` errors on unsupported remotes; directory freshness otherwise bounded by `--dir-cache-time`. Live cross-client change push cannot be assumed.

## NC mapping (suggested destinations only — no decisions here)

- **NC1 (scope subset)**: evidence separates a *narrowed* feasible set — `vfs/refresh|forget` for listing freshness, `operations/about|list|stat|size` (feature-gated), `operations/copyfile|movefile|deletefile|cleanup` (backend-gated), `operations/publiclink` (backend-gated, public only), `vfs/stats|queue` observation — from full parity (pin retention, per-user sharing, versions/activity, continuous sync engine), which upstream does not expose. → `define`.
- **NC2 (observed demand)**: no demand evidence in this axis' sources. → `define` (unanswered by upstream-API evidence).
- **NC3 (what APIs expose)**: F1–F7 + ALVO table above; upstream vs ALVO facts kept separated. → `define`/`shape`.

## Open `[NV]` items (not resolved here)

- Runtime behaviour of `vfs/poll-interval` default timeout wording (docs vs source) and per-backend `ChangeNotify`/poll support for Drive/OneDrive mounts — needs live rclone, not fetched.
- Whether fork `/vfs/file-status` survives upstream rebases — ALVO/fork concern, outside upstream sources.
- OneDrive `--onedrive-hard-delete` vs "no permanent-delete API" page tension — backend-version-specific, needs source/runtime check.
- Any numbers (chunk sizes, timeouts) beyond quoted defaults: treated as `[NV]`; quoted defaults above carry source+config+date (fetched 2026-12-11, `master` docs).
