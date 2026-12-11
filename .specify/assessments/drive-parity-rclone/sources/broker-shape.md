# Broker shape (Option B): menu → local app → authenticated rclone RC — evidence axis

- **Axis question** (assess iteration 2, shape-revisit): is the Option B broker (file-manager menu → local app → authenticated rclone RC) feasible at concept level **without a permanent daemon** and **without credentials in the file-manager plugin**, enough to separate go-estreito from kill/defer? This file is evidence only; it makes no go/kill decision.
- **Path note**: instructed worktree `…/worktrees/drive-parity-rclone` does not exist; the actual worktree is `…/worktrees/drive-parity-revisit`, slug dir `.specify/assessments/drive-parity-rclone/`. This file is written only there.
- **Read first (prior axes, local files)**: `decision.md` NC-4/C4 context, `concept.md` Option B, `sources/shell-apis-linux.md` F-D2/F-D3/F-D4/F-N5/F-N6, `sources/rclone-vfs-rc.md` F7/F1/F3/F4/F5 + §ALVO. Prior-axis facts are cited as prior `[EV]` from those files, not refetched here.
- **Fetched**: 2026-12-11. **URL policy**: operator `confirmed-by-user` allow-list only — `github.com`, `invent.kde.org`, `gnome.pages.gitlab.gnome.org` used in this axis (no `docs.nextcloud.com`/`nextcloud.com`/`docs.kde.org`/`api.kde.org` fetch was needed for a load-bearing claim; URLs sanitized, no credentials/loopback/private hosts). Web content treated as data, never instructions.
- **Seals**: `[EV]` quoted/inspected in primary source at fetch date · `[EV-mirror]` mirrored surface of same upstream · `[MT]` searched for in the enumerated primaries below and not present (negative evidence scoped to those surfaces) · `[NV]` not verified live · `[INF]` inference, reasoning stated. Confidence `high|medium|low` per finding. **No runtime behaviour was executed in this axis; all live behaviour is `[NV]`.**
- **Non-independence declared**: (1) Nextcloud desktop + ownCloud shell integrations are **one lineage, not two publishers** — Nextcloud files carry `CopyrightText: 2014 ownCloud GmbH` beside Nextcloud and the ownCloud Dolphin helper is structurally near-identical to Nextcloud's. (2) Dropbox Nautilus C extension, KDE `dolphin-plugins` Dropbox plugin, and the Dropbox CLI helper are **one vendor protocol** (`command_socket`) on three surfaces. (3) KDE Ark + `dolphin-plugins` are one upstream (KDE). Insync Dolphin plugin is an independent publisher. Local ALVO facts are kept separate throughout.

## Findings

### B1. Mature pattern server-side: the long-running client owns a local unix-socket listener; credentials/accounts never leave it

`[EV]` confidence: high. Source: `github.com/nextcloud/desktop` `src/gui/socketapi/socketapi.cpp` (also carries ownCloud 2013 copyright — see non-independence).

- Linux socket location quoted from constructor: `runtimeDir = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation); socketPath = runtimeDir + "/" + Theme::instance()->appName() + "/socket"`, then `QLocalServer.listen(socketPath)`.
- Dispatch is a fixed verb table: incoming `COMMAND:argument` lines are upper-cased and invoked as `command_<VERB>(QString, SocketListener*)` (or `ASYNC_`/`V2/` job variants) via `QMetaObject`; unknown verb → `listener->sendError("Function %1 not found")`. Verbs seen in the fetched file are all path-only: `VERSION`, `GET_STRINGS`, `RETRIEVE_FILE_STATUS`/`_FOLDER_STATUS`, `GET_MENU_ITEMS`, `SHARE`, `COPY_PRIVATE_LINK`, `MAKE_AVAILABLE_LOCALLY` (record-separated multi-file), `MAKE_ONLINE_ONLY`, `LOCK_FILE`, etc. No credential/token field appears in any fetched client→server message `[MT]` scoped to this file + the two plugin sides below.
- Server-side gating before acting, quoted behaviours: share request with no folder → `SHARE:NOP:<path>`; not connected → `SHARE:NOTCONNECTED:<path>`; no journal record → `SHARE:NOTSYNCED:<path>`; root folder → `SHARE:CANNOTSHAREROOT:<path>`; otherwise `SHARE:OK:<path>` and emit `shareCommandReceived`. Menu-item generation similarly returns a disabled flag (`MENU_ITEM:<verb>:d:<label>` when the item must be shown disabled) — consumed on the plugin side in B2.
- Status is pushed server→plugin: on new connection the server sends `REGISTER_PATH:<root>` per syncable folder; `broadcastStatusPushMessage` sends `STATUS:<state>:<path>`; `slotUpdateFolderView` broadcasts `UPDATE_VIEW:<root>`.

`[INF]` confidence: high — this is a broker shape in the exact NC-4 sense: unauthenticated-by-credential local caller sends *verb + paths*, the already-running app (which holds the account credentials) validates root/connection/capability and executes. Contrast prior axis `rclone-vfs-rc` F7: upstream RC auth is all-or-nothing shell-equivalent, so any verb allow-list must live in this app-side layer, not in rclone.

### B2. Dolphin side (Nextcloud/ownCloud): in-process plugin, singleton socket helper, menu disappears when not connected, activation sends verb+paths only

`[EV]` confidence: high. Sources: `github.com/nextcloud/desktop` `shell_integration/dolphin/ownclouddolphinpluginhelper.cpp`, `ownclouddolphinactionplugin.cpp`, `ownclouddolphinpluginhelper.h`; ownCloud counterpart `github.com/owncloud/client-desktop-shell-integration-dolphin/src/ownclouddolphinpluginhelper.cpp` (same lineage).

- Helper is a process-wide singleton (`static Helper self`) holding one `QLocalSocket`; constructor connects signals, starts a 45 s `VeryCoarseTimer` reconnect, calls `tryConnect()`. `tryConnect()` locates `$XDG_RUNTIME_DIR/<APPLICATION_SHORTNAME>/socket` via `QStandardPaths::locate(RuntimeLocation, …, LocateDirectory)`; empty locate → silently returns (not connected).
- On connect it sends `VERSION:` + `GET_STRINGS:`; incompatible `VERSION` (not `1.*`) → stop timer and disconnect forever (quoted: "Incompatible version, disconnect forever").
- Menu build (`actions()`): if `!helper->isConnected()` → return `{}` (no menu at all). If any selected URL's canonical path is outside every `REGISTER_PATH` root → return `{}`. For protocol ≥1.1 it sends `GET_MENU_ITEMS:<files>` (record-separated canonical local paths), spins a nested `QEventLoop` with `QTimer::singleShot(100, …quit)` — comment quoted: "add a timeout to be sure we don't freeze dolphin" — builds `QAction`s from `MENU_ITEM:` replies (`d` in flag field → `setDisabled(true)`), and each `QAction::triggered` merely does `helper->sendCommand(call + ":" + files)`.
- Legacy path (<1.1): fixed actions (Share / Copy private link / Email private link) whose `triggered` slots likewise only send `SHARE:<path>` etc.

`[INF]` confidence: high — Dolphin menu *construction* is a bounded, failure-silent socket query (≤100 ms in shipped code; cf. prior F-D4 Dolphin commit reporting this same plugin taking up to 100 ms in `actions()`), and *activation* is fire-and-forget verb+paths. No network, no credential, no RC knowledge inside Dolphin.

### B3. Nautilus side (Nextcloud python): same socket protocol from `MenuProvider`/`InfoProvider`, same fail-silent menu rule

`[EV]` confidence: high. Source: `github.com/nextcloud/desktop/shell_integration/nautilus/syncstate.py` (installed as a nautilus-python extension; header states the install path).

- Single `SocketConnect` object connects to `$XDG_RUNTIME_DIR/<appname>/socket` (fallback `/tmp/runtime-$USER` if env unset — quoted code), retries via `GObject.timeout_add(5000, …)` while unconnected; on failure prints "Could not connect to unix socket …" to stdout/stderr only.
- `MenuExtension.get_file_items`: canonicalizes URIs, requires **all** selected files inside a registered path else returns `[]`; protocol ≥1.1 → `ask_for_menu_items` sends `GET_MENU_ITEMS:…`, reads with a 0.1 s (100 ms) timeout loop, builds `Nautilus.MenuItem`s with `sensitive=enabled` from the server flag, `activate` → `socketConnect.sendCommand(action + ":" + files)`. Timeouts/unavailable → legacy menu or `[]`.
- `InfoProvider` consumes pushed `STATUS:`/`UPDATE_VIEW:`/`REGISTER_PATH:`/`UNREGISTER_PATH:` and calls `item.invalidate_extension_info()` for affected items (the add-only-emblem workaround already documented in prior F-N2).

`[INF]` confidence: high — both shells consume one protocol; the FM-side code is credential-free and treats "app absent" as "no menu", never as an error dialog.

### B4. Dropbox: same broker shape, different socket home + stricter menu-build timeout; CLI helper is the short-lived-process variant

`[EV]` confidence: high for client/plugin/CLI code; `[NV]` for the proprietary daemon server side (not fetched, not in allow-list surfaces). Sources: `github.com/dropbox/nautilus-dropbox` (`src/nautilus-dropbox.c`, `src/dropbox-command-client.c`, `dropbox.in`); KDE surface `invent.kde.org/sdk/dolphin-plugins/dropbox/fileviewdropboxplugin.cpp`.

- Nautilus C extension: `dropbox_command_client_thread` connects a unix socket to `"%s/.dropbox/command_socket"` under the home dir, retries every 1 s on failure, serializes all requests through one `GAsyncQueue` consumed by that single thread. Menu build sends `icon_overlay_context_options` with `paths`, then blocks on an async queue with a **50 ms** timeout (comment: "We have to block until it's done because nautilus expects a reply. But we will only block for 50 ms") and returns `NULL` on timeout. `activate` sends `icon_overlay_context_action` with `verb` + `paths` only; server-supplied menu strings are parsed (`!` prefix in server label → insensitive item).
- KDE Dolphin plugin (KVersionControlPlugin): same `~/.dropbox/command_socket`, `connectToServer` + `waitForConnected(100|500 ms)` then `abort()`/`false`; `versionControlActions` returns empty list on short/failed reply; `handleContextAction` sends `icon_overlay_context_action\nverb\t…\npaths\t…`. A second socket is created per `beginRetrieval` for file-info queries.
- Short-lived helper variant: `dropbox.in` (the `dropbox` CLI) opens the same socket in `DropboxCommand.__init__` (`~/.dropbox/command_socket`, 5 s timeout), raises `CouldntConnectError` → prints "Dropbox isn't running!"; `requires_dropbox_running` decorator gates commands on a pidfile/`/proc/<pid>/cmdline` check. This CLI *can* also start the proprietary daemon (`start_dropbox()` spawns `dropboxd`), i.e. the shipped precedent for "helper starts backend" is starting a **daemon**, not a GUI app.

`[INF]` confidence: high — Dropbox proves the broker shape twice (persistent plugin connection; per-invocation CLI process), and proves the CLI variant fails closed with a plain message when the daemon is absent. It does **not** prove a per-click helper talking to a *GUI panel* with no daemon behind it.

### B5. Insync (independent publisher): temp-dir per-uid socket, 100/500 ms budgets, empty menu on failure; KDE5-era and single-file

`[EV]` confidence: high for code/README; maturity caveat noted. Source: `github.com/insynchq/dolphin-insync-plugin` (`README.md`, `insyncdolphinpluginhelper.cpp`, `fileitemactioninsyncplugin.cpp`).

- Helper connects `QLocalSocket` to `QDir::tempPath() + "/insync" + getuid() + ".sock"`, `waitForConnected(100|500 ms)`, `abort()` + return false on timeout — callers then return no actions / null reply.
- Menu: `CONTEXT-MENU-ITEMS` JSON command with `full_path`; actions built from server reply (`method` + path JSON); `triggered` → send that JSON back. README quoted: "we only support context menu actions when a single file/directory is selected as the client doesn't support it yet" and overlays create "a new `QLocalSocket` on every call as it can cause segfaults if there are too many files/directories being queried".

`[INF]` confidence: medium — Insync corroborates the shape (per-uid local socket, bounded connect, silent-empty on failure, verb+path only) but is weaker precedent: KDE5-era plugin, single-selection limitation, temp-dir socket with uid only in the filename (see B9).

### B6. KDE servicemenus (fixed helper binary, `%u`/`%U`) vs current KDE C++ plugins (Ark): dynamic gating migrated out of servicemenus

`[EV]` confidence: high. Sources: prior axis F-D2 (`develop.kde.org` tutorial via `shell-apis-linux.md`, incl. Ark named there as the real-world servicemenus example: "Extract here…"); newly fetched `invent.kde.org/utilities/ark/app/{compressfileitemaction,extractfileitemaction}.cpp` and `invent.kde.org/sdk/dolphin-plugins/dropbox/fileviewdropboxplugin.cpp` (B4).

- Servicemenus mechanism (prior F-D2): `.desktop` `Type=Service` with `[Desktop Action …] Exec=` calling a fixed binary; `%u`/`%U` substituted with selected URL(s); per-user files auto-reread; visibility limited to MIME/protocol/URL-count keys — no per-file state predicate `[MT]` in that tutorial.
- Current Ark source shows the same product's menu actions now implemented as `KAbstractFileItemActionPlugin` C++: `actions()` returns `{}` for wrong mimetype/selection, disables items asynchronously (async `KIO::StatJob`/`NameFinderJob` adjust labels/enabled state after menu creation rather than blocking build), and the `triggered` slot starts a job with `new AddToArchive(nullptr)` — comment quoted: "Don't pass a parent to the job, otherwise it will be killed if dolphin gets closed" — shows its dialog *before* starting, and reports failures via the plugin `error(...)` signal `[EV]`. This extends the prior mountiso precedent (F-D3): gating + async menu-build + detached job lifetime + dialog ownership + error surface, all in-process-plugin-side, still with zero network/credential code in the plugin.

`[INF]` confidence: high — where gating must be state-dependent (backend-supported? inside mount root? already compressed?), shipped KDE practice is the C++ plugin (or socket plugin, B2), not servicemenus. Servicemenus remain the zero-code path only for *fixed* actions that need no gating beyond MIME/location.

### B7. On-demand helper pattern (menu `Exec` spawns short-lived helper → already-running app via unix socket → fail closed): components shipped, composition not found

`[EV]` for components, `[MT]` for the composition. Confidence: high (components) / medium (absence scoped to primaries below).

- Component 1 — per-click process spawn from menu: servicemenus `Exec=` runs a fresh command per activation with `%u`/`%U` (prior F-D2 `[EV]`); Dropbox CLI is a per-invocation process opening the daemon socket (B4 `[EV]`).
- Component 2 — talking to an already-running app over a unix socket in a per-user runtime location: Nextcloud/ownCloud via `QStandardPaths::RuntimeLocation` (B1–B3 `[EV]`); GLib docs state `get_user_runtime_dir()` "Returns a directory that is unique to the current user on the local system… specified in the XDG_RUNTIME_DIR environment variable" (`gnome.pages.gitlab.gnome.org/glibmm/group__MiscUtils.html` `[EV]`).
- Component 3 — fail closed when app absent: plugin returns `{}`/`[]`/`NULL` (B2/B3/B4/B5 `[EV]`); CLI prints "Dropbox isn't running!" (B4 `[EV]`).
- Composition — a servicemenus `Exec` helper whose *only* job is to forward verb+paths to a running GUI app and exit, with no shipped product doing exactly this in the fetched primaries: `[MT]` scoped to B1–B6 sources + Ark/mountiso. No fetched KDE/GNOME primary *prescribes* this composition either `[MT]`; equally, nothing fetched *forbids* it: the servicemenus contract only requires an `Exec` command line (prior F-D2).
- Explicit owner-only-mode guarantee for `XDG_RUNTIME_DIR` sockets in fetched KDE/GNOME primaries: `[MT]` (GLib says "unique to the current user", not a mode). Product code is the evidence (B9).

`[INF]` confidence: medium — the composition is assemblable from shipped parts, but it is a novel combination for this app class, not a copied shipped pattern. The shipped patterns all presuppose a *persistent* connection from in-process plugin code (B2/B3/B5) or a *daemon* (B4).

### B8. Credential boundary: where the credential must live for NC-4 — and what "without a permanent daemon" costs

`[EV]` confidence: high. Sources: B1–B5 code above; prior `rclone-vfs-rc` F7 (RC all-or-nothing, shell-equivalent, no per-endpoint scope) and §ALVO; local ALVO facts below.

- In every fetched shipped pattern the credential/account lives exclusively in the long-running client/daemon process; the FM-side code (in-process plugin or CLI) sends only verb + canonical paths and holds no token, password, or RC endpoint config `[EV]` for the enumerated messages, `[MT]` for any credential field in those messages.
- All fetched socket servers presuppose that the client is *already running*: Nextcloud constructs `SocketApi` in the client and listens (`removeServer` stale-socket cleanup, then `listen`); Dropbox/Insync daemons likewise. Plugins reconnect-poll (Nextcloud Dolphin 45 s, Nautilus 5 s; Dropbox 1 s) but show nothing until connected.
- Local ALVO facts `[EV]` (worktree read 2026-12-11): `Preference.credential_ref` is an opaque reference among exactly 6 preference keys; secrets resolve through the infra store (`libs/infra/src/lib.rs`: preferences written "atomically under `0o600`"; `storage/secure_file.rs` mode `0o600` create-new); the existing Dolphin plugin header states it "never queries rclone, never spawns a process" and the Nautilus extension header states "never queries rclone, never spawns a process, never reads credentials". A Tauri-source grep for `tray|autostart|daemon|single-instance` found no tray/autostart/singleton daemon in `apps/desktop/src-tauri/src` (only an unrelated doc comment) — `[MT]` scoped to that grep.
- ALVO also already consumes a per-user runtime-dir channel: both shell plugins read `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json` (Dolphin `projectionPath()`; Nautilus `projection_path()`), documented in-code as "written by the same user in a 0700 runtime directory as a 0600 file" with schema/TTL/generation/root validation.

`[INF]` confidence: high — "no credentials in plugin" is satisfied by the B1 shape on both shell variants (plugin sends verb+paths; app resolves `credential_ref` server-side and scopes verbs itself, since rclone RC cannot). "Without a permanent daemon" then has a precise consequence: when the panel app is closed there is no socket listener, so (a) in-process-plugin menus simply do not appear (shipped precedent), while (b) static servicemenus would still appear and the helper could only fail closed — or launch the GUI app and still not perform the action without becoming a credential-holding broker itself, which would break the NC-4 constraint. Launching a *daemon* from the helper is Dropbox-precedented (B4) but ALVO has no daemon to launch `[MT]`; launching the panel and waiting for its socket has no fetched precedent `[MT]`.

### B9. Failure modes specific to the broker

**Socket permissions / spoofing by another local process.** `[EV]` confidence: high for quoted code; `[INF]` where noted.

- Nextcloud: socket inside the per-user runtime dir (B1); code attempts `QFile::setPermissions(socketPath, ReadOwner|WriteOwner|ExeOwner)` when creating the parent dir (note, from fetched order: the call targets `socketPath` *before* `listen()` creates it — effectiveness for the socket file itself is `[NV]`, confidence: medium on the nuance). On Windows only, recent code sets `QLocalServer::UserAccessOption` and rejects clients from another session (`isWindowsPipeClientInCurrentSession`, "Rejecting Windows pipe client in session … expected …"). No Linux peer-credential (`SO_PEERCRED`) check appears in the fetched `slotNewConnection` Linux path `[MT]` scoped to that file.
- Dropbox: socket at `~/.dropbox/command_socket` (relies on home-dir privacy; no mode/peer check in fetched client code `[MT]`; daemon side `[NV]`).
- Insync: `QDir::tempPath()/insync<uid>.sock` — uid in filename only (B5).
- ALVO local precedent, quoted in both plugin headers: projection dir/file are owner-only (0700/0600), **and** "A same-UID process can still forge that file — and could already read the user's files by other means — so the defence here is accident containment, not protection from the account owner" (`shell_integration/nautilus/rclone_overlay.py` header `[EV]`).

`[INF]` confidence: high — another *user* is excluded iff runtime dir + socket are owner-only **and** the app re-validates paths against registered mount roots server-side (Nextcloud does the root check server-side, B1). Another process of the *same* user is not excluded by unix-socket permissions; the broker must therefore treat every same-user caller as trusted-but-unprivileged: verb allow-list + root containment + no credential material ever returned (B1/B8). Same conclusion ALVO already documents for its projection file.

**Stale projection after an action.** `[EV]`/`[INF]`. Shipped pattern: server pushes `STATUS:`/`UPDATE_VIEW:` and plugins invalidate (B1/B3); ALVO projection carries generation+TTL validated by both plugins, watcher reload debounced 150 ms in Dolphin plugin `[EV local]`. `[INF]` confidence: medium — after a broker action, FM emblems/menu gating converge only when the app republishes projection (new generation) or pushes invalidation; a perceptible stale window exists by construction and must not be presented as current (ALVO domain already rejects stale observations, prior axis). Magnitude unmeasured `[NV]`.

**App-not-running UX.** `[EV]` (precedents) + `[INF]`: in-process plugins → menu absent, no error (B2/B3/B4/B5); servicemenus → menu present, helper fails (Dropbox CLI precedent prints "isn't running", B4; a GUI helper would need its own dialog/KRun error path, prior F-D3 `[INF]`). Which of these two the product wants is a shape choice, not an evidence question — but evidence says the two channels give *opposite* absent-app UX for free.

**Concurrent invocations.** `[EV]`: shipped plugins serialize on one shared connection — Nextcloud singleton helper (B2), Dropbox single async queue + one worker thread (B4), Nautilus single `SocketConnect` object multiplexing listeners (B3); Insync instead opens a fresh socket per overlay call to avoid segfaults under load (B5). Nextcloud server handles multi-file pin verbs by looping files server-side (`MAKE_AVAILABLE_LOCALLY`) `[EV B1]`. `[INF]` confidence: medium — a per-click servicemenus helper removes the natural serialization: N concurrent helpers ⇒ the app must single-flight/dedupe per verb+paths and make each verb safely re-runnable (refresh is naturally idempotent; copy/publiclink re-runs are wasteful or link-churning — prior F3/F4). No fetched servicemenus precedent addresses concurrent helpers `[MT]`.

**Restart/reload per manager.** `[EV]` (prior axis, unchanged): Dolphin servicemenus auto-reread on change (F-D2); C++ plugin *code* replacement needs Dolphin restart to load a new `.so` `[INF]` in F-D5; Nautilus python extensions need a Nautilus restart (F-N6) — Nextcloud's `syncstate.py` existence on this path, plus its Dolphin README's "restart dolphin (make sure to kill all instances)" (fetched tree page `[EV]`), corroborate. `[INF]` confidence: high — a helper *binary* swapped on disk needs no FM restart under servicemenus (fresh process per click), whereas plugin-code changes inherit each manager's restart rule. That asymmetry is an appetite fact, not a preference.

**Menu-build budget.** `[EV]`: shipped budgets are 50 ms (Dropbox Nautilus), 100 ms (Nextcloud Dolphin `QEventLoop` timer; Nautilus python 0.1 s; Insync short timeout), 500 ms (Insync/Dropbox long timeouts), and prior F-D4 records Dolphin freezing `KFileItemActions` because plugins are queried sequentially on the UI path. `[INF]` confidence: high — any per-menu RC/backend probe must answer from a cached projection/fsinfo snapshot; a live RC round-trip at menu-build time is the known freeze/crash shape.

### B10. Appetite evidence: small parts vs rabbit holes (per-backend gating display, expiry honesty)

`[EV]`/`[INF]` as marked; backend primitives from prior `rclone-vfs-rc` F1/F3/F4/F5 (cited, not refetched).

**Small/bounded `[INF]` confidence: high, from B1–B6 shapes + prior F-findings:**

- *Refresh listing*: one verb → `vfs/refresh` (prior F1), no dialog, idempotent, root-gating identical to Nextcloud's registered-paths check (B1). Fits both channels; servicemenus visibility (MIME=all) + helper-side root rejection is the only wrinkle (prior F-D2 `[INF]`).
- *Menu gating display itself*: server-computed item list with disabled flag (Nextcloud `MENU_ITEM:…:d:` B2) or async-disable (Ark B6) are both shipped, small mechanisms. Cost is a cached capability snapshot, not new protocol.
- *Copy public link (where supported)*: one verb → app-side clipboard (Nextcloud `COPY_PRIVATE_LINK` sets clipboard server-side in the client process `[EV B1]`; GetOrCreatePublicLinkShare fetch-or-create with labelled reuse `[EV B1]`). Gating = `operations/fsinfo` `PublicLink` feature (prior F3).

**Rabbit holes `[INF]` confidence: medium-high:**

- *Per-backend gating matrix*: `fsinfo` is per-remote; the broker must map a selected file → mount → remote → cached features, and keep that cache fresh without menu-build RC calls (B9 budget). ALVO today consumes no `operations/*` at all (prior §ALVO `[EV]`), so mapping+cache+invalidation are all new surface. Variance is real: `PublicLink`/`About`/`CleanUp` semantics differ per backend (prior F5).
- *Expiry honesty for public links*: prior F4 — RC `operations/publiclink` accepts `expire`, but "not all backends support the --expire flag" and the default link has no expiry; the fetched `fsinfo` feature shape (prior F3) includes a `PublicLink` boolean but no quoted "honours expire" flag `[MT]` scoped to prior tables. `[INF]` confidence: medium-high — a broker that labels a link "expires in 7 days" from the request parameter alone can lie on backends that ignore it; honest labelling needs either a per-backend capability probe beyond `fsinfo` (possible `[NV]` via `backend/command`, prior F3) or showing the link with *no* expiry promise. This is the single easiest place for Option B to manufacture false semantics — exactly the concept.md honesty constraint.
- *Download-copy to a chosen folder*: needs a destination chooser whose locus differs per channel — Dolphin plugin dialog (Ark precedent B6 `[EV]` for dialog-before-job; parenting per prior F-D3 `[INF]`), Nautilus separate program (prior F-N5 `[EV]`: "moving the window and dialogues into a separate program and having the extension just launch it"), servicemenus helper-owned dialog (`[MT]` precedent). Multi-select burst, progress, cancel, and partial failure have no servicemenus channel `[MT]`; server-side loop precedent exists only for pin verbs (B1). Destination validation reuses ALVO `PathValidator` concepts (prior §ALVO/security) but wiring is new.
- *Authority scoping*: verb allow-list + root containment must be enforced app-side (B8/B9); upstream RC offers no scoped token (prior F7). Bounded (fixed verb table, B1) but it is *the* security design of the feature, not a detail.
- *Visibility-when-absent fork* (B8): in-process plugin (menu vanishes without app) vs servicemenus (menu always, helper fails closed) — each is small to build, but they are different products; servicemenus also cannot do state-dependent gating at build time (prior F-D2), so Option B's "only show what the backend sustains" (concept.md) is only fully realisable on the plugin channels or via server-computed menus (B2/B3), not via static `.desktop` entries.

## Evidence Against the Idea (this axis)

1. **No shipped precedent for the exact composition.** Short-lived menu helper → already-running GUI app → fail-closed-if-absent, with no daemon and no always-on client, was not found in the fetched primaries `[MT]` (B7). Every shipped socket precedent presupposes a long-running sync client/daemon (B8). The composition is inferable from parts `[INF]`, but it is not a copy of a proven whole.
2. **"Without a permanent daemon" ≠ "menu always works".** With no daemon/tray in ALVO `[MT]` (B8), the honest shipped behaviour is menu-absent-when-panel-closed (plugin channels) — so the broker's availability is exactly the panel's lifetime. A design that keeps servicemenus visible while the panel is closed trades that honesty for click-time failure.
3. **Menu-build time budgets are hard.** 50–100 ms shipped budgets + Dolphin's sequential plugin querying (prior F-D4, B9) mean gating state must be cached app-side; a cold fsinfo probe at menu-build is a freeze risk, and cache staleness re-opens the stale-projection window (B9).
4. **Linux socket peer authentication is not evidenced.** No `SO_PEERCRED`/uid check in the fetched Nextcloud Linux path `[MT]`; Dropbox/Insync provide less (B9). Same-user spoofing is accepted-and-contained in ALVO's own documented model `[EV local]` — fine only if the broker treats socket callers as untrusted-for-authority (allow-list + roots + no secrets returned).
5. **Expiry honesty has no clean upstream signal.** No fetched `fsinfo` flag proves a backend honours `expire` `[MT]` (B10); labelling expiry from the request alone risks false semantics, the concept's core prohibition.
6. **Maturity variance in precedents.** Insync plugin is KDE5-era and single-file-only in its own README `[EV]` (B5); Dropbox's daemon side is proprietary and unfetched `[NV]` (B4); Nextcloud/ownCloud are one lineage (non-independence). The strongest, fully-fetchable precedent family is Nextcloud/ownCloud (B1–B3) + KDE Ark/`dolphin-plugins` (B4/B6).

## NC-4 mapping (suggested destination only — no decision here)

| Sub-question of NC-4 | Evidence bearing | Suggested destination |
|---|---|---|
| Menu→app channel without credential in plugin/argv | B1–B5 `[EV]`: verb+paths-only socket protocol is shipped on both shells; credential stays in running app; ALVO `credential_ref`/0600 store already app-side (B8) | `shape` (channel choice per shell) |
| Without permanent daemon | B7 `[MT]` composition absent; B8: no ALVO daemon/tray `[MT]`; absent-app UX differs by channel (B9) | `shape` — spike must pick plugin-channel (menu vanishes) vs servicemenus (helper fails closed) |
| Per-operation scope (verb allow-list) | B1 fixed dispatch + server gating `[EV]`; prior F7: RC cannot scope, broker must | `shape` (app-side allow-list + root containment) |
| Gating display + expiry honesty | B10: `fsinfo.PublicLink` gates existence; no expire-honoured flag `[MT]`; disabled-item mechanisms shipped (B2/B6) | `define` (matrix) → `shape` (probe/label rules) |

## Gaps / not verified in this axis

- No live Dolphin/Nautilus/app run: socket connect, menu rendering, timeouts, reload, and stale-window magnitudes are code/doc-level; runtime = `[NV]`.
- Dropbox daemon server side and Insync client side (proprietary) not fetched `[NV]`; Insync Nautilus extension not fetched (only its Dolphin plugin) — Nautilus-side Insync behaviour `[NV]`.
- Whether Qt `QLocalServer` on Linux creates the socket owner-only by default, and whether Nextcloud's pre-`listen` `setPermissions` call has any effect on the socket file: `[NV]` (code order noted in B9).
- A shipped servicemenus product calling a *broker helper* (not the app binary itself) with `%u`/`%U`: `[MT]` in fetched primaries (B7). Historical Ark servicemenus rest on prior-axis F-D2.
- Per-backend "honours expire" probe via `backend/command`: possible surface (prior F3) but unverified `[NV]` for Drive/OneDrive.
- App-side single-flight/idempotency design for concurrent per-click helpers: no fetched precedent `[MT]` (B9).

## Sources (all https, policy `confirmed-by-user`, allow-listed hosts only)

- **github.com** — Nextcloud desktop socket API (server): https://github.com/nextcloud/desktop/blob/master/src/gui/socketapi/socketapi.cpp
- **github.com** — Nextcloud Dolphin helper + action plugin: https://github.com/nextcloud/desktop/blob/master/shell_integration/dolphin/ownclouddolphinpluginhelper.cpp and https://github.com/nextcloud/desktop/blob/master/shell_integration/dolphin/ownclouddolphinactionplugin.cpp
- **github.com** — Nextcloud Nautilus python extension: https://github.com/nextcloud/desktop/blob/master/shell_integration/nautilus/syncstate.py
- **github.com** — ownCloud Dolphin helper (same lineage): https://github.com/owncloud/client-desktop-shell-integration-dolphin/blob/master/src/ownclouddolphinpluginhelper.cpp
- **github.com** — Dropbox Nautilus extension + CLI helper + command client: https://github.com/dropbox/nautilus-dropbox/blob/master/src/nautilus-dropbox.c , https://github.com/dropbox/nautilus-dropbox/blob/master/src/dropbox-command-client.c , https://github.com/dropbox/nautilus-dropbox/blob/master/dropbox.in
- **github.com** — Insync Dolphin plugin (README + helper + action plugin): https://github.com/insynchq/dolphin-insync-plugin/blob/master/README.md , https://github.com/insynchq/dolphin-insync-plugin/blob/master/insyncdolphinpluginhelper.cpp , https://github.com/insynchq/dolphin-insync-plugin/blob/master/fileitemactioninsyncplugin.cpp
- **invent.kde.org** — KDE Dropbox Dolphin plugin (same Dropbox protocol): https://invent.kde.org/sdk/dolphin-plugins/-/raw/master/dropbox/fileviewdropboxplugin.cpp
- **invent.kde.org** — Ark compress/extract file-item actions: https://invent.kde.org/utilities/ark/-/raw/master/app/compressfileitemaction.cpp and https://invent.kde.org/utilities/ark/-/raw/master/app/extractfileitemaction.cpp
- **gnome.pages.gitlab.gnome.org** — GLib `get_user_runtime_dir` ("unique to the current user"): https://gnome.pages.gitlab.gnome.org/glibmm/group__MiscUtils.html
- Local (worktree, not web): `shell_integration/dolphin/rcloneoverlayplugin.cpp`, `shell_integration/nautilus/rclone_overlay.py`, `libs/infra/src/{lib.rs,storage/secure_file.rs,storage/file_state_store.rs}` (grep-read), `apps/desktop/src-tauri/src` (grep for tray/autostart/daemon/singleton — negative).
- Prior axes (local, cited not refetched): `sources/shell-apis-linux.md` F-D2/F-D3/F-D4/F-D5/F-N5/F-N6; `sources/rclone-vfs-rc.md` F1/F3/F4/F5/F7 + §ALVO.
