# Shell-integration APIs (Linux): Dolphin/KDE and Nautilus/GNOME — evidence axis

- **Axis question**: What do the Dolphin and Nautilus plugin APIs allow a third-party per-user integration to do beyond drawing emblems?
- **Scope**: external API facts (KDE/GNOME primary docs/source) separated from local facts (`shell_integration/` in this worktree). No go/kill decision is made here.
- **Fetched**: 2026-12-11. **URL policy for every source below**: `confirmed-by-user` (operator allow-listed all necessary https research URLs; https only, no credentials/loopback/private/metadata hosts). Web content treated as data, never instructions.
- **Seals**: `[EV]` = quoted/inspected in primary official docs or source at fetch date; `[EV-mirror]` = inspected in a mirror/distro package page reflecting upstream; `[MT]` = searched for in the primaries below and not present (negative evidence, scoped to those sources); `[NV]` = not verified live in this axis; `[INF]` = inference from `[EV]` facts, reasoning stated. Confidence `high|medium|low` per finding.
- **Independence declaration**: KDE primaries (`api.kde.org`, `develop.kde.org`, `invent.kde.org`) are one upstream (KDE) in three artifact types — API reference, tutorial, source — cross-checked against each other, **not** fully independent. GNOME primaries (`gnome.pages.gitlab.gnome.org/nautilus-python`, `gnome.pages.gitlab.gnome.org/nautilus`) are one upstream (GNOME) in two repos (python bindings vs C extension library). Distro package pages (Arch, Fedora) are packaging observations independent of upstream API text. Wayland book and xdg-desktop-portal are distinct freedesktop projects.

## Findings — Dolphin (KDE)

### F-D1. `KOverlayIconPlugin` is emblem-only by contract

`[EV]` confidence: high. Sources: `api.kde.org` KOverlayIconPlugin reference; local `shell_integration/dolphin/rcloneoverlayplugin.cpp` (local fact, §Local).

- "Enables file managers to show custom overlay icons on files."
- Install example: `kcoreaddons_add_plugin(myoverlayplugin SOURCES myoverlayplugin.cpp INSTALL_NAMESPACE "kf6/overlayicon")`.
- Sole virtual: "Returns a list of overlay icons to add to a file. This can be a path to an icon, or the icon name."
- Constraint quoted: "This function is called from the main thread and must not block. It is recommended to have a cache. And if the item is not in cache just return an empty list and call the `overlaysChanged` when the information is available."
- Signal: "Emit this signal when the list of overlay icons changed for a given URL" (`overlaysChanged(url, overlays)`).

No menu, command, dialog, or state-writing surface exists in this class. Menu actions require the separate mechanisms in F-D2/F-D3.

### F-D2. `.desktop` service menus add context-menu actions that run arbitrary commands (per-user, no code)

`[EV]` confidence: high. Sources: `develop.kde.org` "Creating Dolphin service menus" (tutorial) cross-checked with `api.kde.org` KFileItemActions (enum `Services`/`Plugins`/`All`).

- Definition quoted: "In KDE-speak a 'servicemenu' is a special entry that appears in a context menu … for a file (or for directory), depending on the type of files that are selected."
- Location quoted: files "found in the `kio/servicemenus` directory in the generic data locations"; default order `~/.local/share/kio/servicemenus` then `/usr/share/kio/servicemenus` (via `qtpaths --locate-dirs GenericDataLocation kio/servicemenus`).
- Per-user authorization quoted: "you need to mark the desktop file as executable for it to be considered authorized, because the location is not a standard location that is authorized by default" (`chmod +x`).
- Required shape: `[Desktop Entry]` `Type=Service`, `MimeType=…`, `Actions=…`; one `[Desktop Action <name>]` section per action with `Name=`, `Icon=`, `Exec=`.
- Command execution quoted: "The Exec line defines what is run when the user selects the action from the menu. We can put any command we want there. The placeholder "%u" gets replaced with the URL of the image file before the command is run. If our command can accept more than one file at a time we can use "%U" instead." Shell form also documented: `Exec=/bin/sh -c ";<YOUR COMMANDS HERE>"`.
- Submenus/placement quoted: `X-KDE-Submenu=…` creates a submenu; "`X-KDE-Priority=TopLevel`" puts items top-level, else "they are most likely to be shown in the 'Actions' submenu".
- Reload quoted: "We didn't even have to restart Dolphin, since it automatically rereads the file when it changes!"
- Visibility controls enumerated in "Advanced Properties": `X-KDE-Protocol`, `X-KDE-Protocols`, `X-KDE-RequiredNumberOfUrls`, `X-KDE-MinNumberOfUrls`, `X-KDE-MaxNumberOfUrls` — plus `MimeType`. No per-file state predicate (e.g. "only if pinned") is documented `[MT]` in this tutorial + the KFileItemActions reference; dynamic per-file menu construction is explicitly deferred by the tutorial: "If you need more dynamic options please check out KAbstractFileItemActionPlugin" (F-D3).

`[INF]` confidence: medium — a service menu therefore suits fixed actions keyed by mimetype/location ("Always keep…"/"Free up space" on any file under a mount would need `MimeType` matching all files, e.g. documented `application/octet-stream` "for all files" or `inode/directory` for directories; path-scoping to a mount root is not a documented servicemenus key, so the `Exec` helper must itself reject out-of-root paths). Live Dolphin rendering of such a menu is `[NV]` in this axis.

### F-D3. `KAbstractFileItemActionPlugin` (C++) adds dynamic context-menu actions; Dolphin consumes both services and plugins

`[EV]` confidence: high. Sources: `api.kde.org` KAbstractFileItemActionPlugin + KFileItemActionPluginV2 + KFileItemActions; `invent.kde.org/system/dolphin` `dolphincontextmenu.cpp`; `invent.kde.org/sdk/dolphin-plugins` mountisoaction source.

- Purpose quoted: "KFileItemAction plugins allow dynamic features to be added to the context menus for files and directories when browsing." … "complex scenarios such as showing submenus with a variable number of actions or only showing an item if exactly two files are selected need to be implemented as a KFileItemAction plugin." Preferred simple path quoted: "Most filetype-based popup menu items can be implemented using servicemenus linked to MIME types, and that should be the preferred way of doing this."
- Interface quoted: pure virtual `actions(const KFileItemListProperties &fileItemInfos, QWidget *parentWidget)` — "Returns a list of actions to be added to a contextual menu for the file items"; `error(QString)` signal: "Emits an error which will be displayed to the user".
- Registration quoted: `.desktop` with `Type=Service`, `X-KDE-ServiceTypes=KFileItemAction/Plugin`, `MimeType=…`; CMake `kcoreaddons_add_plugin(… INSTALL_NAMESPACE "kf6/kfileitemaction")`; note text still says kf5 in one sentence ("installed in the "kf5/kfileitemaction" subfolder of $QT_PLUGIN_PATH") while the KF6 CMake example uses `kf6/kfileitemaction` — doc-internal inconsistency, treat namespace as version-dependent `[EV]` for the inconsistency itself.
- V2 (since 6.32) quoted: `actionsForParent(fileItemInfos, parent, currentWorkingDirectory)`; parent "Never null"; `currentWorkingDirectory` "Lets a plugin tell whether fileItemInfos refers to this folder itself or to item(s) within it, and present different actions accordingly."
- Dolphin consumption (source) quoted/paraphrased from `DolphinContextMenu::addAdditionalActions`: `m_fileItemActions->addActionsTo(this, KFileItemActions::MenuActionSource::All, additionalActions)`; enum values `Services 0x1` ("user defined actions and servicemenu actions"), `Plugins 0x2` ("actions implemented by plugins"), `All = Services | Plugins`. Called for both item context (`addItemContextMenu` → `addAdditionalActions(selectedItemsProps)`) and viewport/background context (`addViewportContextMenu` → `addAdditionalActions(baseUrlProperties)`). A separate Dolphin-internal channel also exists: `view->versionControlActions(m_selectedItems)` appended when non-empty (handbook names Bazaar/Mercurial/Git/SVN plugins with "commit, update, add, remove" entries).
- Real upstream example (mountisoaction, in-process code calling a privileged service): `actions()` returns `{}` unless exactly one local file of an image mimetype; otherwise creates a `QAction` whose `triggered` slot calls `mount(file)`/`unmount(device)`, which speak the UDisks2 D-Bus API (`LoopSetup`/`Delete`). This proves an in-process Dolphin plugin can, on activation, invoke external system services — not merely draw UI `[EV]`.
- Dialogs: KFileItemActions API quoted: `setParentWidget` — "Set the parent widget for any dialogs being shown. This should normally be your mainwindow, not a popup menu, so that it still exists even after the popup is closed (e.g. error message from KRun)". Dolphin source (commit 3c476f3f) calls `m_fileItemActions->setParentWidget(this)`. `[INF]` confidence: medium — a plugin receiving a valid `parentWidget` can parent its own Qt dialogs/errors to the Dolphin main window; the docs do not explicitly say "show a QDialog", so the dialog claim is inference from the parent-widget contract, not a quoted permission.

### F-D4. Dolphin-side costs: menu-build queries run plugin code in-process, sequentially, on the UI path

`[EV]` confidence: high. Source: `invent.kde.org/system/dolphin` commit 3cf955f1 ("freeze KFileItemActions while a context menu is open", BUG 519624).

- Quoted: "KFileItemAction plugins are queried one after another while the menu is built, and some spin the event loop in actions(); the one from the Nextcloud desktop client runs one for up to 100 ms."
- Quoted failure mode: plugins that "take items().first() without checking it, so Dolphin segfaults inside the plugin."
- Corollary quoted in diff comments: "Building the menu queries KFileItemAction plugins, which are free to spin the event loop".

`[INF]` confidence: high — any per-menu network/RC query inside `actions()` (or a slow `getOverlays()`, F-D1) stalls or crashes the file manager; actions must answer from a cache and defer work to activation, exactly as mountisoaction defers D-Bus work to the `triggered` slot.

### F-D5. Dolphin user control and reload behaviour is version-dependent

`[EV]` confidence: high for the quoted texts; medium for applicability to any given user's Dolphin build (`[NV]` live per distro).

- Handbook (Configuring Dolphin → Context Menu) quoted: settings offer "a selection of services and built-in Dolphin actions that can be shown in Dolphin's context menu"; "Using the Download Services... button you can fetch additional services for the context menu"; VCS plugins listed when installed; and "Dolphin has to be restarted to activate the changes for some of these settings."
- Newer source (commit 3c476f3f, Jan 2026): "Reload the context menu plugins … so it stays up-to-date as the user changes the service menu settings. This uses a KConfigWatcher to trigger settings reload on "kservicemenurc" changes … Remove the obsolete restart prompt in ContextMenuSettingsPage since changes are now applied instantly."
- Service-menu files themselves auto-reread (F-D2). C++ plugin *code* replacement presumably still needs a Dolphin restart to dlopen the new `.so` `[INF]` confidence: medium (no loading-reload statement found in the primaries `[MT]` for that specific claim).

## Findings — Nautilus (GNOME)

### F-N1. Provider surface: Info, Menu, Column, PropertiesModel (python) / same interfaces (C)

`[EV]` confidence: high. Sources: `gnome.pages.gitlab.gnome.org/nautilus-python` overview + provider references; `gnome.pages.gitlab.gnome.org/nautilus` (API 4.1) index/interface pages. Two GNOME repos, cross-checked.

- Python overview quoted: "creates a class which is derived from a `GObject.GObject` and one or more of the Nautilus module's abstract classes. When an extension derives a class, it becomes a "provider""; provider list: `ColumnProvider`, `InfoProvider`, `MenuProvider`, `PropertiesModelProvider`.
- C API 4.1 index lists the same interfaces (`ColumnProvider`, `FileInfo`, `InfoProvider`, `MenuProvider`, `PropertiesModelProvider`) plus extension entry points `module_initialize` ("Called when the extension is begin loaded to register the types it exports"), `module_list_types`, `module_shutdown` ("Called when the extension is being unloaded") — i.e. a C extension is an alternative to python with the same provider model `[EV]`.

### F-N2. Emblem/attribute API is add-only; removal is whole-info invalidation

`[EV]` confidence: high (enumerated interface in two primaries; absence scoped to them). Sources: nautilus-python `Nautilus.FileInfo` reference (synopsis enumerates `add_emblem`, `add_string_attribute`, `get_string_attribute`, `invalidate_extension_info`, getters, `can_write`); C API 4.1 `iface.FileInfo` (same method list, no `remove_emblem`/`remove_string_attribute`) `[MT]`.

- Quoted (`add_emblem`): "the name of an emblem to add".
- Quoted (`add_string_attribute`, C docs): "Set's the attributes value or replacing the existing value (if one exists)" — string attributes are replaceable; emblems have no documented replace/remove `[EV]` for the asymmetry, `[MT]` for any removal method.
- Quoted (`invalidate_extension_info`): "Invalidates the information Nautilus has about this file, which causes it to request new information from its `Nautilus.InfoProvider` providers."
- Quoted (InfoProvider description): "Nautilus will call update_file_info(_full) to notify extensions of which files are being viewed by the user. This gives extensions an opportunity to invoke actions on the files, or to add emblems or attributes."
- Blocking quoted: the `_full` variant exists because plain `update_file_info` "blocked Nautilus when the method required a lot of computation time"; async form returns `OperationResult.IN_PROGRESS` and later calls `info_provider_update_complete_invoke`; `cancel_update` is called when the update is no longer required.

`[INF]` confidence: high — changing/removing an emblem requires `invalidate_extension_info()` and a full provider re-query for that file (local code does exactly this; §Local), not a targeted un-paint.

### F-N3. MenuProvider adds file/background menu items with submenus and an `activate` callback (python); this is `Nautilus.Menu`, not `Gio.Menu`

`[EV]` confidence: high. Sources: nautilus-python MenuProvider/Menu/MenuItem references + simple-extension example; C API 4.1 MenuProvider/Menu/MenuItem; GLib `Gio.Menu` reference (`docs.gtk.org`).

- Quoted (MenuProvider): "Nautilus will request a list of `Nautilus.MenuItem` objects, which are then attached to various menus"; methods `get_file_items(files)` / `get_background_items(folder)` (+ `_full` variants) return `List[Nautilus.MenuItem]`; active method `menu_provider_emit_items_updated_signal(provider)` emits `items-updated` ("whenever the extension modifies the list of menu items", C docs).
- Quoted (example): top item `Nautilus.MenuItem(name="ExampleMenuProvider::Foo", label="Foo")`, `submenu = Nautilus.Menu()`, `top_menuitem.set_submenu(submenu)`, `submenu.append_item(sub_menuitem)`.
- Quoted (MenuItem properties, python): `label` ("The label to display to the user"), `menu`, `name` ("identifier of the item"), `sensitive` ("Whether or not the menu item is sensitive"); signal `activate` — "callback(item, user_param1, ...)". Simple-extension example connects it: `item.connect("activate", self.menu_activate_cb, file)` where the callback receives `(menu, file)` `[EV]`.
- C API 4.1 narrows this: properties `icon`, `priority`, `tip` are each marked "This property has no effect. deprecated: 4.1" `[EV]` — no menu icons/tips/priority in current Nautilus python extensions.
- `Gio.Menu` distinction `[EV]`: GLib docs define `Gio.Menu` as "a simple implementation of `GMenuModel`. You populate a `GMenu` by adding `GMenuItem` instances to it" — a general GLib menu *model* type. No fetched Nautilus provider signature returns `Gio.Menu`/`GMenuItem`; both Nautilus primaries return `Nautilus.MenuItem`/`Nautilus.Menu` `[MT]` for a Gio.Menu-based extension return type in those docs. Any design assuming `Gio.Menu` items from MenuProvider is unsupported by these primaries.

### F-N4. Beyond menus: columns and properties are model-only, text-only; no embedded custom widgets since 4.0

`[EV]` confidence: high. Sources: nautilus-python ColumnProvider/PropertiesModelProvider references; migration-to-4.0 page.

- ColumnProvider quoted: `get_columns()` returns columns "displayed when the user is in `List` mode"; "will almost always want to sub-class `Nautilus.InfoProvider` as well"; example sets `file.add_string_attribute("block_size", …)`.
- PropertiesModelProvider quoted: `get_models(files)` returns models "that should appear when a user opens the Properties dialog"; "called in the main thread before a properties model is shown, so it should return quickly."
- Migration quoted: "Nautilus 43 no longer allows extensions to directly manipulate GTK widgets – all UI changes now need to happen through model objects."
- `LocationWidgetProvider` quoted: "was removed without replacement."
- `PropertyPageProvider` quoted: replaced by `PropertiesModelProvider`; "Unlike the previous unrestricted property pages that could contain any GTK widget, the new model-based interface currently only supports a pre-defined layout. Scripts can add pages, each of which can display a list of text properties."

### F-N5. Running commands / dialogs from a Nautilus python extension: external program is the documented path; in-process arbitrary code is `[INF]`

`[EV]` confidence: high for the quoted migration text; `[INF]` confidence: medium for subprocess/RC reachability.

- Quoted (migration, "Direct use of GTK and other libraries"): for dialogs, "The other option is moving the window and dialogues into a separate program and having the extension just launch it." Alternative: upgrade own GTK use to GTK 4 ("it is not possible to use multiple versions of GTK in the same process").
- No fetched primary explicitly grants/denies `subprocess`/sockets from an `activate` callback `[MT]`; the callback is ordinary python running in the Nautilus process (example callback body is user code) `[EV]` for the callback shape, `[INF]` medium that it can spawn processes or call an RC/helper — the "just launch it" sentence presupposes launching is possible.

### F-N6. Load/packaging: python extensions need the separate nautilus-python loader, a typelib import, and a Nautilus restart

`[EV]` confidence: high. Sources: nautilus-python overview + example; Arch and Fedora package pages `[EV-mirror]`.

- Install paths quoted: script to "one of the paths nautilus-python looks for extensions to … `nautilus-python/extensions` subdirectory of" `$XDG_DATA_HOME` (fallback `$HOME/.local/share`), the configured `datadir`, or any `$XDG_DATA_DIRS` path.
- Restart quoted: "After that, you will need to (re)start Nautilus, which will loads the nautilus-python C extension, which in turn will load all python extensions it can find." Example: "To run, simply restart Nautilus."
- Shape quoted: "a python extension must import the Nautilus module from gi.repository, create a class derived from a nautilus *Provider and a gobject.GObject".
- Separate package (Arch) `[EV-mirror]`: `nautilus-python 4.2.0-1`, "Python bindings for the Nautilus Extension API", depends on `libnautilus-extension`, `nautilus`, `python-gobject`; file list contains `usr/lib/nautilus/extensions-4/libnautilus-python.so` and upstream `examples/` (`open-terminal.py`, `submenu.py`, MD5-properties example…). "Required By" includes real cloud clients as *optional* dependents (`nextcloud-client`, `owncloud-client`, `kdeconnect`…) — packaging precedent, not API proof.
- Separate package (Fedora 45) `[EV-mirror]`: `nautilus-python-4.1.0-12.fc45`, `Provides: libnautilus-python.so()(64bit)`, file `usr/lib64/nautilus/extensions-4/libnautilus-python.so`.
- `[INF]` confidence: medium — without the distro's nautilus-python package (name varies by distro; the Debian name `python3-nautilus` was **not** fetched successfully in this axis — package page returned a challenge — so that specific name is `[NV]` here), no C loader exists to import the `.py` file and the extension silently never loads. The "silently" part is inference: no fetched doc describes a user-visible error for its absence `[MT]`.

### F-N7. Wayland vs X11: in-process emblems/menus are host-surface content; global screen surfaces/capture are not available to clients

`[EV]` confidence: high for the quoted Wayland/portal texts; `[INF]` confidence: medium for the file-manager consequence; live Wayland rendering of either plugin is `[NV]` in this axis (local READMEs also record Wayland as `[NV]`; §Local).

- Wayland book quoted (Surfaces): "A surface manages a rectangular grid of pixels that clients create for displaying their content to the screen. Clients don't know the global position of their surfaces, and cannot access other clients' surfaces."
- Portal docs quoted: "the primary way of capturing screens and windows on Wayland desktops is through the ScreenCast portal, and some desktop environments don't even expose other means to capture the screen or windows."
- `[INF]` medium: Dolphin overlays (F-D1 "called from the main thread") and Nautilus emblems/menus (F-N2/F-N3, properties of the host's own file objects) are drawn by the host file manager inside its own windows, so Wayland surface isolation does not remove the mechanism; conversely, any parity feature needing a free-floating screen overlay, reading other applications' windows, or X11-style capture/icon manipulation cannot be done by a client plugin on Wayland and would need a portal/session grant. Whether a *separately launched* dialog/helper window (F-D3/F-N5) parents/positions as under X11 is `[NV]` — no primary fetched covers transient parenting specifics.

## Local facts (worktree, kept separate from external API facts)

`[EV]` confidence: high for file contents as read 2026-12-11; these describe this repo only.

- **Dolphin today**: `shell_integration/dolphin/rcloneoverlayplugin.cpp` — one `KOverlayIconPlugin` subclass implementing only `getOverlays()` + emitting `overlaysChanged`; header comment: "It never queries rclone, never spawns a process and never blocks in getOverlays()"; reads `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json` via `QFileSystemWatcher`, whitelist of 6 badges, TTL/schema/generation/root checks. `CMakeLists.txt` uses `kcoreaddons_add_plugin(rcloneoverlay SOURCES … INSTALL_NAMESPACE "kf6/overlayicon")`. README: spike, "not installed by the app, not packaged"; per-user path `~/.local/share/qt6/plugins/kf6/overlayicon/`; **measured**: "Dolphin only scans `~/.local/share/qt6/plugins` when the session exports `QT_PLUGIN_PATH=$HOME/.local/share/qt6/plugins`; without it the plugin is not loaded" (Fedora 44 / Dolphin 26.08.3, recorded `[NV]` as a packaging gate); CMake project "was not configured on this host `[NV]`", direct `moc`+`g++` build verified.
- **Nautilus today**: `shell_integration/nautilus/rclone_overlay.py` — only an `InfoProvider` (`RcloneOverlayExtension(GObject.GObject, FM.InfoProvider)`, `update_file_info`); **no** `MenuProvider`/`MenuItem` code exists in the file. Namespace selected by process name/install path across Nautilus/Nemo/Caja typelibs with versions `4.1/4.0`, `3.0`, `2.0`. Header: "never queries rclone, never spawns a process, never reads credentials". Removal workaround in code comments: "FileInfo exposes add_emblem only (no per-emblem removal)" → `invalidate_extension_info()`. README: installed payload loaded "on restart (`nautilus -q` / `nemo -q`)"; Caja needs host `python3-caja`, "the app never installs host packages"; PNG emblems required because grid view gates drawing on `GtkIconTheme` resolving the emblem name (validated GNOME 46.4/Nautilus 46/Adwaita); non-default themes and list view `[NV]`.

## Evidence Against the Idea (this axis)

`[EV]`/`[INF]` as marked per bullet; these bound what shell APIs alone can deliver.

1. **Menu actions still need a backend channel.** Dolphin service menus run an `Exec` command as the user (F-D2); C++ action plugins run in Dolphin's process and can call D-Bus (mountiso, F-D3); Nautilus `activate` callbacks are python in Nautilus's process (F-N5). None of the fetched APIs provides rclone RC/VFS operations, pin state, or credentials — a plugin must still talk to rclone/the app helper, and doing so naively puts RC credentials or network calls inside the file-manager process. `[INF]` confidence: high that a privileged/credentialed helper boundary must be designed (backend axis), because the shell APIs expose only menu/command/D-Bus/python-code execution surfaces.
2. **Nautilus emblems are add-only** (F-N2): no per-emblem removal in python or C 4.1 interfaces `[MT]` scoped to those primaries; clearing an emblem costs a full info invalidation/rebuild `[INF]` medium (flicker/perf unmeasured `[NV]`).
3. **Restart/reload friction**: Nautilus python extensions require a full Nautilus restart to load (F-N6) `[EV]`; Dolphin handbook still says "Dolphin has to be restarted to activate the changes for some of these settings" while 2026 source removes the restart prompt for context-menu settings (F-D5) — behaviour depends on shipped version `[NV]` per distro.
4. **Load-path fragility (per-user)**: Dolphin C++ plugins load from a Qt plugin namespace under `$QT_PLUGIN_PATH` (F-D3 note; local measured `~/.local/share/qt6/plugins` ignored without the env export) `[EV]`; Nautilus python needs the separate nautilus-python package + `gi.repository` Nautilus typelib (F-N6) `[EV-mirror]`/`[INF]`. Both fail *silently* (no documented error surface) `[INF]` medium.
5. **Blocking/crash blast radius**: overlay and menu queries run on the host's main/UI path (F-D1, F-D4, F-N2, F-N4: "must not block", "should return quickly", a real cloud plugin taking 100 ms in `actions()` and another shape segfaulting Dolphin). A slow or crashing plugin degrades/crashes the user's file manager, in-process ` [INF]` high.
6. **Limited dynamic menu control**: Dolphin servicemenus visibility is mimetype/protocol/URL-count only (F-D2) `[EV]`/`[MT]`; Nautilus `MenuItem` control is label + `sensitive` boolean, with `icon`/`tip`/`priority` deprecated no-ops in 4.1 (F-N3) `[EV]`. State-dependent labels ("Free up space" only when pinned) need the C++/python dynamic paths, with cost (5).
7. **No rich custom UI in Nautilus ≥43**: no embedded widgets, `LocationWidgetProvider` removed, properties limited to predefined text lists (F-N4) `[EV]`; dialogs must be GTK4-in-process or a separately launched program (F-N5) `[EV]`.
8. **Wayland bounds screen-level surfaces**: clients cannot access other clients' surfaces or know global positions; capture is portal-mediated (F-N7) `[EV]`. Any Windows-parity item relying on global screen overlay/capture is not a plugin-level capability on Wayland `[INF]` medium.

## Mapping to intake NCs (suggested destination only)

Intake `No que …` source: `.specify/assessments/drive-parity-rclone/intake.md` lines 50–53.

| NC | Intake text (short) | Findings bearing on it | Suggested destination (evidence only) |
|---|---|---|---|
| NC1 (scope subset) | shell surfaces only, or also sync engine/account services? | F-D2/F-D3 + F-N3: **both** shells have supported menu-action mechanisms beyond emblems (Dolphin: servicemenus + C++ action plugins; Nautilus: MenuProvider), so a narrowed "manager actions over an existing rclone mount" scope is API-feasible on both shells without the plugin becoming a sync engine. F-N2/F-N4/F-N7 bound emblem/UI richness. Whether pin/share/free-space *operations* exist backend-side is outside this axis. | `define` (per-shell capability split) → `decide` input |
| NC2 (observed demand) | consumer/demand for pin/offline/share actions? | No demand evidence was gathered in this axis `[MT]` for this axis. | customer/demand research (other axis) |
| NC3 (what local APIs expose) | rclone RC/VFS + Dolphin/Nautilus menu providers separating per-platform viability from sync-engine scope | F-D1–F-D5, F-N1–F-N7 + §Local: Dolphin has **two** action channels (`.desktop` Exec; C++ `QAction` plugins) plus overlay-only class; Nautilus has Info/Menu/Column/Properties providers with add-only emblems. Local tree today implements only overlays/emblems on both shells. RC/VFS pin semantics: backend axis. | synthesis capability matrix → `define` |
| NC4 (`[NV]` primary URLs) | integral Microsoft/Google/KDE/GNOME/rclone URLs | This file's source list supplies the KDE/GNOME/Wayland/portal primaries for this axis. Microsoft/Google/rclone URL verification belongs to their axes. | this file (done for this axis) |

## Gaps / not verified in this axis

- No live Dolphin/Nautilus run (emblem, service menu, action plugin, MenuProvider) on KDE/GNOME, X11 or Wayland: all runtime behaviour above is docs/source-level `[NV]`.
- Debian/Ubuntu package name for the python loader (`python3-nautilus`) not fetched (challenge page): `[NV]`; Arch/Fedora names fetched `[EV-mirror]`.
- `git`lab.gnome.org raw example files (e.g. upstream `open-terminal.py`) returned 406 to the fetcher; command-launch claim rests on the migration page + callback shape `[INF]`, not on that example file.
- Dolphin C++ plugin *code* hot-reload and Nautilus C-extension (non-python) packaging paths: `[MT]`/`[NV]` beyond the entry-point quotes in F-N1.
- Whether Dolphin ships the Jan–Aug 2026 reload/freeze behaviour (F-D4/F-D5) in user distros' stable builds: `[NV]`.

## Sources (all https, policy `confirmed-by-user`, host in bold)

- **api.kde.org** — KOverlayIconPlugin: https://api.kde.org/koverlayiconplugin.html
- **api.kde.org** — KAbstractFileItemActionPlugin: https://api.kde.org/kabstractfileitemactionplugin.html
- **api.kde.org** — KFileItemActionPluginV2: https://api.kde.org/kfileitemactionpluginv2.html
- **api.kde.org** — KFileItemActions: https://api.kde.org/kfileitemactions.html
- **develop.kde.org** — Creating Dolphin service menus: https://develop.kde.org/docs/apps/dolphin/service-menus/
- **docs.kde.org** — Configuring Dolphin (Context Menu section): https://docs.kde.org/stable_kf6/en/dolphin/dolphin/configuring-dolphin.html
- **invent.kde.org** — Dolphin context menu source: https://invent.kde.org/system/dolphin/-/raw/master/src/dolphincontextmenu.cpp
- **invent.kde.org** — Dolphin commit (plugin reload on config change): https://invent.kde.org/system/dolphin/-/commit/3c476f3fc8407e6a1eb823f53cbf50bd78cf01dd
- **invent.kde.org** — Dolphin commit (freeze KFileItemActions; Nextcloud 100 ms; segfault): https://invent.kde.org/system/dolphin/-/commit/3cf955f11319f48271221120cbfee6d37e3efd73
- **invent.kde.org** — dolphin-plugins mountisoaction header/source: https://invent.kde.org/sdk/dolphin-plugins/-/raw/master/mountiso/mountisoaction.h and https://invent.kde.org/sdk/dolphin-plugins/-/raw/master/mountiso/mountisoaction.cpp
- **gnome.pages.gitlab.gnome.org** — nautilus-python overview: https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview.html
- **gnome.pages.gitlab.gnome.org** — simple extension example (restart, MenuProvider): https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview-example.html
- **gnome.pages.gitlab.gnome.org** — passive/active methods: https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview-methods.html
- **gnome.pages.gitlab.gnome.org** — migrating to API 4.0 (no GTK widgets, separate dialog program): https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-migrating-to-4.html
- **gnome.pages.gitlab.gnome.org** — InfoProvider: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-info-provider.html
- **gnome.pages.gitlab.gnome.org** — FileInfo (python, add_emblem synopsis): https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-file-info.html
- **gnome.pages.gitlab.gnome.org** — MenuProvider: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-menu-provider.html
- **gnome.pages.gitlab.gnome.org** — MenuItem: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-menu-item.html
- **gnome.pages.gitlab.gnome.org** — Menu: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-menu.html
- **gnome.pages.gitlab.gnome.org** — ColumnProvider: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-column-provider.html
- **gnome.pages.gitlab.gnome.org** — PropertiesModelProvider: https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-properties-model-provider.html
- **gnome.pages.gitlab.gnome.org** — Nautilus 4.1 index: https://gnome.pages.gitlab.gnome.org/nautilus/
- **gnome.pages.gitlab.gnome.org** — FileInfo (C 4.1): https://gnome.pages.gitlab.gnome.org/nautilus/iface.FileInfo.html
- **gnome.pages.gitlab.gnome.org** — MenuProvider (C 4.1): https://gnome.pages.gitlab.gnome.org/nautilus/iface.MenuProvider.html
- **gnome.pages.gitlab.gnome.org** — MenuItem (C 4.1, deprecated icon/tip/priority): https://gnome.pages.gitlab.gnome.org/nautilus/class.MenuItem.html
- **gnome.pages.gitlab.gnome.org** — Menu (C 4.1): https://gnome.pages.gitlab.gnome.org/nautilus/class.Menu.html
- **docs.gtk.org** — Gio.Menu (GMenuModel distinction): https://docs.gtk.org/gio/class.Menu.html
- **wayland.freedesktop.org** — Protocol/Surfaces ("cannot access other clients' surfaces"): https://wayland.freedesktop.org/docs/book/Protocol.html
- **flatpak.github.io** — Reasons to Use Portals (Wayland capture via ScreenCast portal): https://flatpak.github.io/xdg-desktop-portal/docs/reasons-to-use-portals.html
- **archlinux.org** — nautilus-python package + file list `[EV-mirror]`: https://archlinux.org/packages/extra/x86_64/nautilus-python/ and https://archlinux.org/packages/extra/x86_64/nautilus-python/files/
- **packages.fedoraproject.org** — nautilus-python Fedora 45 `[EV-mirror]`: https://packages.fedoraproject.org/pkgs/nautilus-python/nautilus-python/fedora-45.html
- Local (worktree, not web): `shell_integration/dolphin/{README.md,rcloneoverlayplugin.cpp,rcloneoverlayplugin.json,CMakeLists.txt}`, `shell_integration/nautilus/{README.md,rclone_overlay.py}`.
