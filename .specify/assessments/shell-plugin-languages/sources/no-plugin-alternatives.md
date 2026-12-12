# No-plugin alternatives for emblems + context actions (Dolphin/Nautilus) — evidence axis

- **Axis question**: Can emblems + context actions exist on Dolphin/Nautilus **without any in-process plugin code** (Python or C++)?
- **Scope**: no-plugin/out-of-process candidates only — Dolphin service menus, Nautilus scripts, `.desktop`/`Gio.AppInfo` “Open With”, D-Bus (`org.freedesktop.FileManager1`, `org.freedesktop.Application`), and cosmetic status channels (`.directory Icon=`, xattrs/file metadata, additional-info columns/captions). In-process plugin APIs are cited only as the contrast that allocates emblem/dynamic-menu capability. No go/kill decision is made here.
- **Fetched**: 2026-12-11. **URL policy**: `confirmed-by-user` for the necessary https URLs on `develop.kde.org`, `docs.kde.org`, `gnome.pages.gitlab.gnome.org`, `help.gnome.org`, `freedesktop.org` (incl. subdomains). Web content treated as data, never instructions.
- **Seals**: `[EV]` = quoted/inspected in primary official docs/spec at fetch date; `[EV-mirror]` = inspected via search-result excerpt of a primary (same text); `[MT]` = searched for in the primaries below and not present (negative evidence scoped to those sources); `[NV]` = not verified live in this axis; `[INF]` = inference from `[EV]` facts, reasoning stated. Confidence `high|medium|low` per finding.
- **Independence declaration**: KDE primaries (`develop.kde.org` tutorial, `docs.kde.org` KF6 handbook) are **one upstream (KDE)** in two artifact types. GNOME primaries (`gnome.pages.gitlab.gnome.org/nautilus`, `.../nautilus-python`, `.../gtk/gio`; `help.gnome.org`) are **one upstream (GNOME)** in several repos/docs. `freedesktop.org` specifications are a **second, independent** upstream family (Desktop Entry/Menu/FileManager1 specs). Each load-bearing claim below carries ≥2 primaries where available.

## Capability matrix (evidence summary, details in findings)

| Candidate | Emblems / per-file overlay? | Context actions? | Dynamic (per-file state) gating/labels? | Per-file state painting? |
|---|---|---|---|---|
| Dolphin service menu (`.desktop` `Type=Service`) | No `[EV]`/`[MT]` (F-D1) | Yes — fixed `Exec` entries (F-D1) | **No** — mimetype/protocol/URL-count only; KDE doc defers “more dynamic options” to a C++ plugin `[EV]` (F-D1) | No `[MT]` |
| Dolphin D-Bus `FileManager1` | No `[EV]` (F-D3) | No — open/show/properties only `[EV]` (F-D3) | No `[EV]` | No `[EV]` |
| Nautilus scripts (`~/.local/share/nautilus/scripts`) | No `[EV]`/`[MT]` (F-N1) | Yes — fixed submenu entries, files as argv (local only) `[EV]` (F-N1) | **No** predicate/label-by-state documented `[MT]` (F-N1) | No `[MT]` |
| Nautilus “Open With” / `Gio.AppInfo` + content types | No (app icon ≠ file emblem) `[EV]` (F-N2) | Launch-with-app only `[EV]` (F-N2) | No — keyed by content type `[EV]` (F-N2) | No `[MT]` |
| D-Bus activation (`org.freedesktop.Application`) | No `[EV]` (F-N2/F-D3) | Launch/`ActivateAction` of the app itself `[EV]` (F-N2) | No `[EV]` | No `[EV]` |
| `.directory Icon=` / xattr / metadata / captions | Whole-folder icon at most; per-file overlay **not documented** in primaries `[MT]`/`[NV]` (F-X1) | No `[MT]` | No (static file written by an external writer) `[INF]` (F-X1) | Static substitution only `[INF]` (F-X1) |

`[INF]` confidence: high — read literally, no row above provides **both** (a) dynamically painted per-file emblems and (b) state-dependent context actions on **both** families; each row provides at most one of the two, and only in fixed/type-keyed form. Live rendering in any distro build is `[NV]` in this axis.

## Findings — Dolphin (KDE)

### F-D1. Service menus: fixed `Exec` actions, visibility = mimetype/protocol/URL-count; no emblems, no per-file state predicate

`[EV]` confidence: high. Sources: `develop.kde.org` “Creating Dolphin service menus” (KDE tutorial) **and** `specifications.freedesktop.org` Desktop Entry “Additional applications actions” (freedesktop, independent).

- Definition quoted: “In KDE-speak a ‘servicemenu’ is a special entry that appears in a context menu … for a file (or for directory), depending on the type of files that are selected.” Files live in `kio/servicemenus` generic data locations (`~/.local/share/kio/servicemenus`, `/usr/share/kio/servicemenus`); pre-5.85 `kservices5` location marked deprecated.
- Required shape quoted: `[Desktop Entry]` `Type=Service`, `MimeType=…`, `Actions=…`; one `[Desktop Action <name>]` per action with `Name=`, `Icon=`, `Exec=`. Freedesktop spec corroborates the static shape: an action is an identifier + action group; supported keys are only `Name`, `Icon`, `Exec`; “[Desktop Action] Icon: Icon to be shown **together with the action**” — i.e. the icon decorates the menu entry, not the file.
- Execution quoted: “The Exec line defines what is run when the user selects the action from the menu. We can put any command we want there. The placeholder ‘%u’ gets replaced with the URL … '%U' …” (shell form `Exec=/bin/sh -c "…"` also documented). So an **out-of-process helper can be invoked with the selected paths** — the limit is presentation, not execution `[INF]` high.
- Placement quoted: `X-KDE-Submenu=` groups actions; `X-KDE-Priority=TopLevel` promotes them; otherwise “most likely to be shown in the ‘Actions’ submenu”.
- Visibility controls enumerated (“Advanced Properties”): `X-KDE-Protocol`, `X-KDE-Protocols`, `X-KDE-RequiredNumberOfUrls`, `X-KDE-MinNumberOfUrls` (since 5.76), `X-KDE-MaxNumberOfUrls` (since 5.76) — plus `MimeType` (typeglobs allowed, e.g. `image/*`; `inode/directory` for folders; `application/octet-stream` “for all files”). **No per-file state predicate is documented** `[MT]` in this tutorial + the freedesktop action-key table.
- Load-bearing deferral quoted verbatim: “If you need more dynamic options please check out `KAbstractFileItemActionPlugin` on how to write such plugins in C++.”
- Reload quoted: “We didn't even have to restart Dolphin, since it automatically rereads the file when it changes!”; per-user file must be `chmod +x` to be considered authorized.

`[INF]` confidence: high — both-state actions cannot be expressed as one dynamic entry: “Pin” and “Unpin” would be two fixed entries shown for every matching mimetype, and any state check can only happen **inside** the `Exec` helper **after** the click (no-op/error), because visibility/labels are fixed at `.desktop` parse time. A helper rejecting out-of-mount paths post-click is possible `[INF]` medium, but path-scoping is not a documented visibility key `[MT]`.

### F-D2. Emblems/overlays on Dolphin are allocated to in-process plugins, not service menus

`[EV]` confidence: high for the quoted handbook text; medium as a universal (“no other channel exists”) claim. Sources: `docs.kde.org` Dolphin Handbook, Configuring Dolphin → Context Menu (KDE, second artifact) cross-checked with F-D1’s icon semantics.

- Handbook quoted: “If you have installed Dolphin's plugins for Bazaar, Mercurial, Git or Subversion from the dolphin-plugins package … If these plugins are enabled and you enter a folder which is under version control, **the version state … is indicated by icons and you have additional entries in the context menu** like commit, update, add, remove etc.” Icon-state **and** context entries are both produced by the installed **plugin**, gated on actually entering a version-controlled folder.
- `[MT]`: neither the service-menu tutorial (F-D1) nor the handbook Context Menu section documents a service-menu key that paints an overlay/emblem on the file icon, an `overlaysChanged`-style signal, or per-file icon substitution. The only `Icon=` semantics documented for actions are menu-entry icons (F-D1).

`[INF]` confidence: medium — within the KDE primaries inspected, “dynamic per-file icon + dynamic menu entries” is exactly the plugin (`KAbstractFileItemActionPlugin`/overlay plugin) job description, and the servicemenu doc itself sends dynamic cases there (F-D1). Whether some undocumented KDE channel exists outside these primaries is `[NV]`.

### F-D3. D-Bus `org.freedesktop.FileManager1` is an open/show interface, in both families

`[EV]` confidence: high. Sources: `www.freedesktop.org` File Manager DBus Interface spec **and** `specifications.freedesktop.org` Desktop Entry §8 D-Bus Activation (both freedesktop, two artifacts).

- Interface quoted in full: only `ShowFolders(URIs,StartupId)`, `ShowItems(URIs,StartupId)`, `ShowItemProperties(URIs,StartupId)`. Semantics quoted: show folder contents / select items in parent / show a properties window. Direction is application → file manager (“Applications sometimes need to interact with the desktop's file manager”).
- Implementations quoted: “Nautilus 3.4 and later”, “Dolphin 15.08 and later”. Page footer: “Last edited Mon May 7 20:57:59 2018” — the spec is old/frozen-looking `[EV]` for the date; current maintenance activity is `[NV]`/`[INF]` medium from that date.
- `[MT]`: the interface contains **no** method/signal to register emblems, overlays, menu items, or per-file attributes, and no callback from the file manager to the caller.
- Companion spec quoted: `org.freedesktop.Application` provides `Activate` / `Open(uris)` / `ActivateAction(action_name)` — launching the application (and its named desktop actions), again with no file-manager decoration registration.

`[INF]` confidence: high — `FileManager1` + D-Bus activation can *open/show* things in the file manager; they cannot *paint* on files or *add* context entries.

## Findings — Nautilus/GNOME

### F-N1. Nautilus scripts: still documented (gnome-51 help), fixed submenu, argv in, no emblems/gating; live-code status unverified

`[EV]` confidence: high for the documented behaviour; `[NV]` for a given distro’s current Nautilus build. Sources: `help.gnome.org` “File manager behavior preferences” (GNOME User Docs, `gnome-51` branch per its edit link) cross-checked with `gnome.pages.gitlab.gnome.org/nautilus-python` overview (GNOME, second repo).

- Quoted: “All scripts in the `~/.local/share/nautilus/scripts` folder will appear in the context menu for a file under the Scripts submenu. When a script is executed from a local folder, all selected files will be pasted to the script as parameters.”
- Quoted limit: “A script will not be passed any parameters when executed from a remote folder such as a folder showing web or ftp content.”
- Execution model is therefore fixed-entry + post-click argv, like F-D1: entry label derives from the script filename; the script itself can branch on its arguments `[INF]` high.
- `[MT]`: the help page documents **no** per-file visibility predicate, no state-dependent label, and no emblem/attribute channel for scripts; the nautilus-python overview likewise lists only the in-process providers (`ColumnProvider`, `InfoProvider`, `MenuProvider`, `PropertiesModelProvider`) as the extension mechanism and mentions no scripts API `[MT]` scoped to these primaries.
- **Removal check**: no removal/deprecation notice for `~/.local/share/nautilus/scripts` was found in the primaries inspected `[MT]`; the current help branch still documents it `[EV]`. Whether a specific current Nautilus release still loads scripts is `[NV]` in this axis (no live run, no Nautilus source fetched under the allowed hosts).

`[INF]` confidence: high — scripts are the GNOME analogue of servicemenus (fixed actions, no painting), with an extra documented weakness: remote/non-local folders get **no parameters at all**, so even post-click state handling is impossible there.

### F-N2. “Open With” / `Gio.AppInfo` / content types and desktop-entry actions: type-keyed launching, not file-context decoration

`[EV]` confidence: high. Sources: `help.gnome.org` “Open files with other applications” + `gnome.pages.gitlab.gnome.org/gtk/gio` `Gio.AppInfo` (GNOME) **and** `specifications.freedesktop.org` Desktop Entry recognised keys/extra-actions (freedesktop, independent).

- Help quoted: “right-click the file and select the application you want from the top of the menu … By default, the file manager only shows applications that are known to handle the file.”; setting a default “changes the default application not just for the selected file, but **for all files with the same type**.”
- `Gio.AppInfo` quoted: “Information about an installed application and methods to launch it (with file arguments)”; `add_supports_type` “Adds a content type … to indicate the application is capable of **opening files** with the given content type”; `launch` “passes files to the launched application as arguments”; `get_supported_types` returns the content types the app “claims to support”; `get_icon` is “the icon for the application”.
- Desktop Entry quoted: `MimeType` = “The MIME type(s) supported by this application”; `Actions` = “Identifiers for application actions … to tell the application to make a specific action”; §11: “Application launchers should expose them … **within the context of the application** (for example, as a submenu) … ‘Quicklists’ or ‘Jumplists’”; `DBusActivatable=true` means “implementations should ignore the Exec key and send a D-Bus message to launch the application” (`Activate`/`Open`/`ActivateAction`, F-D3).
- `[MT]`: none of these primaries documents a desktop action surfacing as a **per-file context-menu command** in Nautilus, a state predicate, or a file emblem. The documented Nautilus surface is the app list at the top of the menu / “Open With…” / Properties → Open With tab.

`[INF]` confidence: high — registering a content type buys “open this type with my app” (including wrong-type pollution if a broad type is claimed), not “Pin/Unpin this file” entries keyed by rclone state, and the app’s icon is not a per-file emblem.

### F-N3. Emblems on Nautilus are allocated to the in-process `InfoProvider`/`FileInfo` API

`[EV]` confidence: high. Sources: `gnome.pages.gitlab.gnome.org/nautilus` API 4.1 `FileInfo.add_emblem`/`MenuProvider` **and** `gnome.pages.gitlab.gnome.org/nautilus-python` `InfoProvider`/`FileInfo` manuals (GNOME, two repos).

- `add_emblem` quoted: `nautilus_file_info_add_emblem(file_info, emblem_name)` — “Add an emblem.” (API 4.1, Library Version 52.alpha, generated 2026).
- `InfoProvider` quoted (python manual): “If subclassed, Nautilus will call `update_file_info(_full)` to notify extensions of which files are being viewed by the user. This gives extensions an opportunity to invoke actions on the files, or **to add emblems or attributes**.”; `update_file_info`: “called by Nautilus for each file or folder that exists under the current directory listing.”
- `MenuProvider` quoted: `get_file_items` “Called whenever the selected files in a view changes” — the dynamic, selection-aware menu hook (in-process).
- Loading quoted (python overview): extensions are python classes deriving from `GObject.GObject` + a `*Provider`, installed under `nautilus-python/extensions`, loaded because “Nautilus … loads the nautilus-python C extension, which in turn will load all python extensions” (restart required). The C API index lists the same providers plus `module_initialize` (“Called when the extension is begin loaded to register the types it exports”).
- `[MT]`: no out-of-process equivalent of `add_emblem`/`update_file_info`/`get_file_items` appears in `help.gnome.org` Files pages or the freedesktop specs inspected; File Properties help lists Name/Type/Contents/Size/… with no custom-emblem writer documented.

`[INF]` confidence: high — on GNOME, per-file emblem painting is documented **only** as a provider callback executed inside Nautilus; scripts/Open-With/D-Bus have no documented path to that callback.

## Findings — cross-cutting cosmetic channels

### F-X1. `.directory Icon=`, xattrs/file metadata, captions/additional-info: static, folder- or attribute-bound substitutes; dynamic per-file rendering not documented

`[EV]` confidence: high for the quoted spec/help semantics; `[MT]`/`[NV]` for any current Dolphin/Nautilus rendering of xattr-driven emblems. Sources: `specifications.freedesktop.org` Menu spec glossary + Desktop Entry recognised keys (freedesktop) **and** `docs.kde.org` Dolphin View “Information in the View” / `help.gnome.org` display-preferences (KDE/GNOME).

- `.directory` quoted (Menu spec glossary): “A directory entry is a file … with `Type=Directory`. It provides a localized name and an icon **for a submenu**.” Desktop Entry quoted: `Icon` = “Icon to display in file manager, menus, etc.” **for that entry**; `Type` defines `Directory` as type 3. File-naming quoted: `.directory` files are `Type=Directory` entries — the spec’s `.directory` is a menu-submenu entry, not a per-file overlay descriptor.
- `[MT]`/`[NV]`: no primary in the allowed set documents current Dolphin or Nautilus honouring a `.directory` **inside a watched folder** as that folder’s icon, nor painting per-file emblems from xattrs (e.g. a `user.*` status attribute) — searches of `docs.kde.org` (Dolphin handbook/view-pages) and `help.gnome.org` (Files properties/display pages) returned no such mechanism. Live behaviour on a given build is `[NV]`.
- Bounded cosmetic substitutes that **are** documented: Dolphin “Show Additional Information” offers a fixed field list (Size, Modified, Created, Accessed, Type, Rating, Tags, Comment; plus indexing-dependent fields) `[EV]`; Nautilus grid captions/list columns show predefined file attributes (“the same as the columns you can use in list view”) `[EV]`. Neither list includes an arbitrary dynamic rclone-state field; a custom column is the in-process `ColumnProvider` (F-N3) `[EV]`.
- Maintenance notes: Menu/Desktop-Entry specs are current-versioned on `specifications.freedesktop.org` (`© 2026`) `[EV]`; Dolphin handbook is KF6 (`stable_kf6`/`trunk_kf6`) `[EV]`; GNOME help fetched from the `gnome-51` branch `[EV]`; Nautilus API docs are 4.1/52.alpha generated 2026 `[EV]`. KDE service menus: current tutorial, old `kservices5` location explicitly deprecated `[EV]` (F-D1).

`[INF]` confidence: medium-high — even where a whole-folder static icon substitution works in practice `[NV]`, it differs from a per-file emblem in four structural ways: (1) it replaces the folder’s own icon rather than overlaying many files independently; (2) it requires an external writer to create/modify a file (polluting the watched/mounted tree, potentially read-only) for every state change, with no documented change-notification contract between writer and file manager; (3) it cannot express multi-emblem or percentage states without minting icon files per state; (4) fixed info columns/captions can only display attributes the file manager already knows. Dynamic sync (state change → repaint without manual refresh) is `[MT]` in the primaries for all no-plugin channels.

## Evidence Against the Idea (no-plugin emblems + dynamic actions on both families)

- **Dolphin menu dynamics are explicitly out of scope for service menus**: the KDE tutorial’s own closing guidance sends “more dynamic options” to `KAbstractFileItemActionPlugin` in C++ `[EV]` (F-D1). Fixed `Exec` entries can be shown for a mimetype, but cannot appear/disappear or relabel per file state; any state logic runs post-click inside the helper `[INF]` high.
- **Dolphin emblems are allocated to plugins in the handbook’s own example**: version-state icons + context entries come from installed `dolphin-plugins`, gated on entering a controlled folder `[EV]` (F-D2). No service-menu key paints file icons `[MT]`.
- **Nautilus emblems are allocated to `InfoProvider`**: `add_emblem` is a callback on `NautilusFileInfo` delivered to in-process providers (python or C via `module_initialize`), called per file in the current listing `[EV]` (F-N3). Scripts have no documented route to it `[MT]`, and get no parameters at all from remote folders `[EV]` (F-N1).
- **“Open With” is type-keyed launching**: content-type registration and default-handler changes apply to all files of a type, and the icon involved is the application’s `[EV]` (F-N2) — it neither paints per-file state nor offers state-keyed commands.
- **D-Bus goes the wrong way**: `FileManager1` (`ShowFolders`/`ShowItems`/`ShowItemProperties`, both families since very old versions, spec last edited 2018) and `org.freedesktop.Application` activation let an app ask the file manager to open/show/launch — the interface as quoted has no registration/painting methods `[EV]`/`[MT]` (F-D3).
- **Cosmetic channels are static and coarse**: `.directory` is specified as a submenu entry; xattr-driven per-file rendering is undocumented in current primaries `[MT]`/`[NV]`; documented info fields are fixed lists on both desktops `[EV]` (F-X1). Substituting them loses per-file granularity, multi-state/%-progress expression `[INF]`, and any documented live-repaint contract `[MT]`.

## NC-3 mapping (suggested destination only)

Intake `NC-3` source: `.specify/assessments/shell-plugin-languages/intake.md` line 38 — “existe alternativa sem plugin in-process (servicemenus, scripts, D-Bus) que cubra emblemas+ações nas duas famílias sem Python nem C++?”

| NC | Findings bearing on it | Suggested destination (evidence only) |
|---|---|---|
| NC-3 | F-D1 + F-N1: **fixed** out-of-process actions exist on both families (Dolphin `.desktop` `Exec` servicemenus; Nautilus scripts) with post-click helper logic only. F-D2 + F-N3: **emblems / dynamic menu construction are documented only via in-process plugins** (KDE `dolphin-plugins` example + tutorial deferral to C++; GNOME `InfoProvider.add_emblem`/`MenuProvider`). F-D3/F-N2: D-Bus `FileManager1`, D-Bus activation and “Open With”/`Gio.AppInfo` are launch/show surfaces, no painting or per-file commands `[EV]`. F-X1: `.directory`/xattr/captions are static cosmetics, per-file dynamic rendering `[MT]`/`[NV]`. | `research.md` synthesis → `decision.md` (NC-3 entry) |

## Gaps / not verified in this axis

- No live Dolphin/Nautilus run (service menu, script, Open-With registration, `.directory`/xattr icon) on KDE/GNOME, X11 or Wayland: all runtime behaviour is docs/spec-level `[NV]`.
- Whether current Nautilus builds still load `~/.local/share/nautilus/scripts` (help documents it, API docs don’t mention it) `[NV]`; whether current Dolphin builds honour an in-folder `.directory` icon `[NV]`.
- Legacy channels outside the allowed primaries (e.g. GVfs `metadata::custom-icon`, KDE/KIO workers, Nemo/Caja-specific APIs) were not investigated `[MT]` for this axis — they are outside the Dolphin/Nautilus question as scoped.
- `gnome-user-share` and similar GNOME shares are file-sharing services, with no emblem/menu-extension surface found in the primaries `[MT]` scoped to this axis.

## Sources (all https, policy `confirmed-by-user`)

- **develop.kde.org** — Creating Dolphin service menus: https://develop.kde.org/docs/apps/dolphin/service-menus/
- **docs.kde.org** — Configuring Dolphin (Context Menu; plugin icons + entries): https://docs.kde.org/stable_kf6/en/dolphin/dolphin/configuring-dolphin.html
- **docs.kde.org** — The Dolphin View (Additional Information fields): https://docs.kde.org/trunk_kf6/en/dolphin/dolphin/dolphin-view.html
- **gnome.pages.gitlab.gnome.org** — Nautilus InfoProvider (python): https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-info-provider.html
- **gnome.pages.gitlab.gnome.org** — nautilus-python overview (providers, loading): https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview.html
- **gnome.pages.gitlab.gnome.org** — Nautilus MenuProvider 4.1: https://gnome.pages.gitlab.gnome.org/nautilus/iface.MenuProvider.html
- **gnome.pages.gitlab.gnome.org** — Nautilus FileInfo.add_emblem 4.1: https://gnome.pages.gitlab.gnome.org/nautilus/method.FileInfo.add_emblem.html
- **gnome.pages.gitlab.gnome.org** — Gio.AppInfo: https://gnome.pages.gitlab.gnome.org/gtk/gio/iface.AppInfo.html
- **help.gnome.org** — File manager behavior preferences (scripts): https://help.gnome.org/gnome-help/nautilus-behavior.html
- **help.gnome.org** — Open files with other applications: https://help.gnome.org/gnome-help/files-open.html
- **help.gnome.org** — File manager display preferences (captions/columns): https://help.gnome.org/gnome-help/nautilus-display.html
- **freedesktop.org** — File Manager DBus Interface: https://www.freedesktop.org/wiki/Specifications/file-manager-interface/
- **specifications.freedesktop.org** — Desktop Entry, recognised keys: https://specifications.freedesktop.org/desktop-entry/latest/recognized-keys.html
- **specifications.freedesktop.org** — Desktop Entry, additional application actions: https://specifications.freedesktop.org/desktop-entry/latest/extra-actions.html
- **specifications.freedesktop.org** — Desktop Entry, D-Bus activation: https://specifications.freedesktop.org/desktop-entry/latest/dbus.html
- **specifications.freedesktop.org** — Desktop Menu, glossary (`.directory`): https://specifications.freedesktop.org/menu/latest/go01.html
