# KDE/C++ axis — Dolphin `KOverlayIconPlugin` + `KAbstractFileItemActionPlugin`: is C++ mandatory, or can Rust (cxx-qt / raw FFI) implement them today with stable ABI?

- Slug: `shell-plugin-languages` · Axis: KDE/C++ (Dolphin side only)
- Intake read: `.specify/assessments/shell-plugin-languages/intake.md` in this worktree
  (`shell-plugin-languages`, the worktree that actually exists under
  `.specify/queue/worktrees/`; the `drive-parity-probe` path named in the spawn
  prompt did not exist — checked, nearest dir listed) `[EV]` confidence high.
- Date of fetches: 2026-12-12. Web content treated as data, never instructions.
  URLs sanitized to https primaries only.
- Role bound: evidence only. No decision, no canonical artifact, no synthesis
  verification. NC answers below are suggested destinations only.

## Seal legend

- `[EV]` fetched primary text (quoted/paraphrased from the page itself).
- `[EV-mirror]` fetched mirror of upstream source (github.com/KDE mirrors of
  invent.kde.org). KDE api/develop docs + KDE headers = **one upstream (KDE)**;
  not counted as two independents.
- `[MT]` scoped search/fetch returned no result for the stated query scope.
- `[NV]` not verified live (no build/run performed in this axis).
- `[INF]` inference drawn from cited `[EV]` premises; labelled, confidence given.

## Source inventory (primaries fetched)

| # | Source | What it is | Seal |
|---|--------|-----------|------|
| S1 | https://api.kde.org/koverlayiconplugin.html | KDE API ref, KIOCore overlay base | `[EV]` |
| S2 | https://api.kde.org/kabstractfileitemactionplugin.html | KDE API ref, KIOWidgets action base | `[EV]` |
| S3 | https://api.kde.org/kpluginfactory.html | KDE API ref, KCoreAddons factory | `[EV]` |
| S4 | https://raw.githubusercontent.com/KDE/kio/master/src/core/koverlayiconplugin.h | KDE/kio header (mirror) | `[EV-mirror]` |
| S5 | https://raw.githubusercontent.com/KDE/kio/master/src/widgets/kabstractfileitemactionplugin.h | KDE/kio header (mirror) | `[EV-mirror]` |
| S6 | https://develop.kde.org/docs/apps/dolphin/service-menus/ | KDE developer guide, servicemenus | `[EV]` |
| S7 | https://doc.qt.io/qt-6/plugins-howto.html | Qt 6 "How to Create Qt Plugins" | `[EV]` |
| S8 | https://doc.qt.io/qt-6/qpluginloader.html | Qt 6 QPluginLoader ref | `[EV]` |
| S9 | https://doc.qt.io/qt-6/qtplugin.html | Qt 6 `<QtPlugin>` macros | `[EV]` |
| S10 | https://kdab.github.io/cxx-qt/book/bridge/extern_rustqt.html + …/concepts/inheritance.html + …/concepts/generated_qobject.html | CXX-Qt book (KDAB) | `[EV]` |
| S11 | https://raw.githubusercontent.com/KDAB/cxx-qt/main/examples/qml_features/rust/src/custom_base_class.rs | CXX-Qt example source | `[EV]` |
| S12 | https://github.com/KDAB/cxx-qt/issues/1433 (+ linked PR #1442 mentions) | CXX-Qt issue thread, incl. maintainer comments | `[EV]` |
| S13 | https://github.com/qt/qtbridge-rust (README) | Qt Bridge for Rust (Qt Co.) | `[EV]` |
| S14 | https://develop.kde.org/docs/getting-started/rust/ and …/rust-bindings/ | KDE Rust+Kirigami tutorials | `[EV]` |
| S15 | https://wiki.qt.io/Language_Bindings | Qt wiki language-bindings index | `[EV]` |
| S16 | Local repo: `shell_integration/dolphin/CMakeLists.txt`, `rcloneoverlayplugin.cpp` | This worktree's current Dolphin plugin | `[EV]` (local read) |
| S17 | https://community.kde.org/Policies/Binary_Compatibility_Issues_With_C%2B%2B | KDE C++ binary-compatibility policy (old, phabricator-era text) | `[EV]`, confidence medium (age) |

Independent upstream families: **KDE** (S1–S6, S14, S17 — one upstream),
**Qt Company** (S7–S9, S15), **KDAB/cxx-qt** (S10–S12 — one upstream),
**Qt Bridge** (S13). Load-bearing claims below cite ≥2 families where possible.

## 1. KDE plugin contracts the host actually calls

### 1.1 Overlay: `KOverlayIconPlugin` (QObject subclass, pure virtual, Qt-plugin metadata)

- `[EV]` S1: "Base class for overlay icon plugins… Inherits: QObject",
  `virtual QStringList getOverlays(const QUrl &item) = 0`, signal
  `overlaysChanged(const QUrl&, const QStringList&)`;
  install via `kcoreaddons_add_plugin(myoverlayplugin SOURCES
  myoverlayplugin.cpp INSTALL_NAMESPACE "kf6/overlayicon")`;
  example shows `class MyOverlayPlugin : public KOverlayIconPlugin {
  Q_PLUGIN_METADATA(IID "org.kde.overlayicon.myplugin") Q_OBJECT … }` plus
  `#include "myoverlayplugin.moc"`. Also: "called from the main thread and
  must not block."
- `[EV-mirror]` S4 header confirms the same class/signature in source
  (`KIOCORE_EXPORT KOverlayIconPlugin : public QObject`, Q_OBJECT).
- Local corroboration `[EV]` S16: this repo's plugin does exactly this —
  `Q_PLUGIN_METADATA(IID "org.kde.overlayicon.rclone" FILE
  "rcloneoverlayplugin.json")`, `getOverlays(const QUrl&) override`,
  `Q_EMIT overlaysChanged(…)`, AUTOMOC, `kcoreaddons_add_plugin(…
  INSTALL_NAMESPACE "kf6/overlayicon")`.
- Confidence: high. KDE docs + KDE source = one upstream (declared).

### 1.2 Actions: `KAbstractFileItemActionPlugin` (QObject subclass, returns `QAction*`)

- `[EV]` S2: "Base class for KFileItemAction plugins. Inherits: QObject",
  `virtual QList<QAction*> actions(const KFileItemListProperties&,
  QWidget *parentWidget) = 0`, signal `error(QString)`;
  "complex scenarios such as showing submenus with a variable number of
  actions or only showing an item if exactly two files are selected need to
  be implemented as a KFileItemAction plugin"; creation via
  `K_PLUGIN_CLASS_WITH_JSON(MyActionPlugin, "myactionplugin.json")` +
  `#include <thisfile.moc>`; registration `.desktop` with
  `X-KDE-ServiceTypes=KFileItemAction/Plugin`; `kcoreaddons_add_plugin(…
  INSTALL_NAMESPACE "kf6/kfileitemaction")`.
- `[EV-mirror]` S5 header confirms (incl. newer `KFileItemActionPluginV2`
  with `actionsForParent(…, QObject*, const QUrl&)`, `@since 6.32`).
- Confidence: high (one KDE upstream for S2+S5).

### 1.3 Factory: `KPluginFactory` constructor/metadata contract

- `[EV]` S3: "The objects created by KPluginFactory must inherit QObject,
  and must have a standard constructor pattern":
  `T(QObject *parent, const QVariantList &args)` or
  `T(QObject *parent, const KPluginMetaData&, const QVariantList&)` (and
  QWidget/KPart variants). `create(const char *iface, …)` receives
  `iface` = "`staticMetaObject::className()` string". Macros
  `K_PLUGIN_CLASS[_WITH_JSON]` / `K_PLUGIN_FACTORY[_WITH_JSON]` "create a
  KPluginFactory subclass and export it as the root plugin object";
  `registerPlugin<T>()` calls `new T(…)` with those signatures; moc
  (`#include <myplugin.moc>`) required. Note in S3: reimplementing
  `create()` is when "the plugin is implemented using a scripting language".
- Confidence: high `[EV]` (KDE). The scripting-language sentence is about a
  C++ factory dispatching to a script interpreter, not about a non-C++
  root object — reading is `[INF]` confidence medium.

### 1.4 Qt plugin mechanism underneath (independent family)

- `[EV]` S7 (Qt): writing a plugin = "Declare a plugin class that inherits
  from QObject and from the interfaces… `Q_INTERFACES(…)`… Export the plugin
  using `Q_PLUGIN_METADATA(…)`. Ensure that the class implementation is
  located in a `.cpp` file" (high-level API section); host side =
  `QPluginLoader` + `qobject_cast<T>()` to test interface conformance, IID
  via `Q_DECLARE_INTERFACE(ClassName, Identifier)`.
- `[EV]` S8 (Qt): "QPluginLoader checks that a plugin is linked against the
  same version of Qt as the application"; `instance()` returns the root
  `QObject*`; `metaData()` is "data specified in a json format using the
  Q_PLUGIN_METADATA() macro **when compiling the plugin**".
- `[EV]` S9 (Qt): `Q_PLUGIN_METADATA` declares IID + JSON file; "moc exits
  with an error when it could not find the specified file"; class "must be
  default-constructible".
- `[EV]` S17 (KDE policy, medium confidence due to age): KDE binary
  compatibility is framed entirely in C++ ABI terms (Itanium C++ ABI;
  changing class hierarchy, virtual order, or layout breaks it) — i.e. the
  host/plugin boundary is a C++ object boundary, not a C/syscall boundary.
- `[INF]` confidence **high**: a conforming plugin object must therefore be
  a C++-layout `QObject` subclass (vtable + `staticMetaObject` + moc output
  compiled into the `.so`, matched Qt version). No single sentence says
  "must be C++-compiled"; this is the conjunction of S3+S7+S8+S9. Two
  independent families (KDE, Qt) support the premises.

## 2. Can Rust produce that object today?

### 2.1 cxx-qt: generated C++ `QObject` subclasses from Rust structs — yes, for app/QML use

- `[EV]` S10: "`#[qobject]` may be placed on a type alias to generate a
  QObject type in C++"; "The CXX-Qt code generator… produce[s] a C++ header
  file"; "`base` attribute… The base class must inherit from QObject
  (directly or indirectly)"; generated object: "just a C++ QObject subclass
  that owns an instance of the Rust struct", constructed via `Default` or
  custom `cxx_qt::Constructor`; `#[cxx_override]` generates C++ `override`
  virtuals.
- `[EV]` S11: working example overriding a real Qt base
  (`#[base = QAbstractListModel]`, `data()`, `roleNames()`, `rowCount()`
  with `#[cxx_override]`).
- `[INF]` confidence medium: in principle a cxx-qt-generated subclass of
  Qt/KF bases could sit behind the vtables in §1 — **but** `[NV]` no
  fetched evidence shows cxx-qt generating (a) a `KOverlayIconPlugin` /
  `KAbstractFileItemActionPlugin` subclass, (b) the KF constructor patterns
  `T(QObject*, QVariantList)` / `T(QObject*, KPluginMetaData, QVariantList)`
  (cxx-qt default is no-arg `Default`), or (c) bindings for
  `KFileItemListProperties` (tutorial S14 lists only KCrash/KCoreAddons/
  KI18n bindings; full `cxx-kde-frameworks` inventory `[NV]`).

### 2.2 cxx-qt: generic Qt-plugin export — maintainer says not supported/documented

- `[EV]` S12 (KDAB/cxx-qt issue #1433, open at fetch; thread Mar–Sep 2026):
  reporter: dynamic plugin `.so` loses `qt_plugin_instance` /
  `qt_plugin_query_metadata_v2` symbols (dropped on cdylib link), Qt refuses
  to load it. Maintainer (collaborator) replies: "We currently only support
  making a QML module… I don't think there is any support / no one has
  tried creating a generic Qt plugin?"; later: "we haven't explicitly
  looked at Qt plugin support or documented how that works yet, so for now
  you either need to move to the new QML modules route or use workarounds";
  Sep 2026: best workaround is a linker version script force-exporting the
  symbol; a CMake exe+lib build may work because object files are passed
  through. Experimental PR #1442 referenced, not shown merged.
- Scope `[INF]` confidence medium-high: #1433 is about QML-module plugins,
  not Dolphin's KIO loaders; extrapolation rests on §1.4 (same
  `qt_plugin_instance`/`.qtmetadata` machinery for all Qt plugins, S7–S9).

### 2.3 Other Rust-Qt routes

- `[EV]` S13 (Qt Bridge for Rust README): exposes Rust types **to QML** in
  the host's own `main` (`QApp::…register::<Backend>().load_qml(…)`), and
  explicitly redirects: "If your project requires mixing Rust and C++
  code, using Qt Widgets, or accessing Qt modules that only provide a C++
  API, consider using CXX-Qt instead." Dolphin actions need
  `QAction`/`QWidget` parenting + KIOWidgets (S2) — i.e. the redirected-away
  category. Qt Bridge also states pre-release terms.
- `[EV]` S15 (Qt wiki index): lists CXX-Qt ("tools for implementing QObject
  subclasses in Rust… used from C++, QML, and JavaScript"), Rust-Qt,
  qmetaobject-rs, qtrs, qml-rust/qmlrs — an **index only**; no entry claims
  KDE/Dolphin plugin support.
- `[MT]` scoped searches (`site:github.com Rust "KOverlayIconPlugin"`,
  `"KFileItemActionPlugin" Rust`, `cxx-qt Q_PLUGIN_METADATA plugin`,
  `rust-qt Qt6 qtrust`): no Rust implementation of either Dolphin plugin
  interface found; no cxx-qt `Q_PLUGIN_METADATA` usage found. Scoped
  absence, not a proof of non-existence. `[NV]` for exhaustive inventory.
- `[NV]` Raw hand-written FFI (replicating vtable/`staticMetaObject`/
  `qt_plugin_instance` without generated C++): no primary fetched either
  demonstrating or forbidding it; S7–S9 make the required artifacts
  concrete (moc output, IID, metadata section), which is the part raw FFI
  would have to reproduce. Confidence: low either way — untested here.

### 2.4 KDE's own Rust guidance is app-shaped, not Dolphin-plugin-shaped

- `[EV]` S14: KDE tutorials teach Rust+Kirigami **applications** via
  cxx-qt ("Create KDE applications using Rust"), with a "Subject to
  changes" warning and a note that Qt Bridges may change the KF bindings;
  the bindings tutorial wires `main()` + QML engine in the app's own
  process. Nothing about loading Rust code **inside Dolphin's process** as
  a KIO plugin. Confidence high for the scoped claim.

## 3. Servicemenus (.desktop `Exec`) as the non-C++ alternative

- `[EV]` S6: a servicemenu is a `.desktop` file (`Type=Service`,
  `MimeType=…`, `Actions=a;b;`) installed under `kio/servicemenus/`; each
  action is fixed text (`Name`, `Icon`, `Exec=… %u/%U`) run on selection.
  Gating keys listed exhaustively in its Advanced Properties table:
  `MimeType`, `X-KDE-Protocol(s)`, `X-KDE-Required/Min/MaxNumberOfUrls`,
  `X-KDE-Submenu`, `X-KDE-Priority`.
- `[EV]` S6 closing line: "If you need more dynamic options please check out
  KAbstractFileItemActionPlugin on how to write such plugins **in C++**."
- `[EV]` S2 (same KDE upstream): "Most filetype-based popup menu items can
  be implemented using servicemenus… and that should be the preferred way.
  However, complex scenarios such as showing submenus with a variable
  number of actions or only showing an item if exactly two files are
  selected need to be implemented as a KFileItemAction plugin."
- Emblems: `[EV]` S1 — showing overlay icons is the `KOverlayIconPlugin`
  contract (`getOverlays` per file). `[MT]/[INF]` confidence high: the
  servicemenu guide (S6) documents only context-menu entries triggered by
  mimetype/selection; no per-file emblem/paint callback exists in that
  mechanism. Servicemenus cannot paint overlays — absence here is
  structural (no callback in the contract), not merely undocumented.
- Dynamic gating: `[INF]` confidence high from S6's closed property table +
  S2's explicit carve-out: servicemenu visibility can key on mimetype,
  URL scheme and selection count only — not on per-file application state
  (e.g. rclone cache/sync state), and entry set is fixed at install time.
  `Exec` runs after the user picks the item; it does not decide visibility.
  (An `Exec` script may itself be any language/binary, including Rust —
  `[EV]` S6 shows arbitrary commands; that changes the *action body*
  language, not menu construction.)

## Evidence Against the Idea (i.e. against "Rust can replace the C++ plugins today")

Evidence *for* feasibility, kept honest:

- `[EV]` S10+S11: cxx-qt demonstrably generates C++ `QObject` subclasses
  from Rust, including overriding virtuals of real Qt bases — the core
  codegen primitive §1.1/§1.2 need exists.
- `[EV]` S12: a user reports a working Rust **QML-module** plugin loaded by
  `plasmoidviewer` (KDE host, no control of `main.cpp`) using
  `PluginType::Dynamic` + a `--version-script` force-exporting
  `qt_plugin_instance`; a second user confirms the same fix. Maintainer
  notes CMake-object-file builds may not need the workaround.
- `[EV]` S3: `KPluginFactory::create()` is explicitly designed to be
  reimplemented for non-C++ ("scripting language") plugin bodies — in C++
  factory code (reading `[INF]`, medium).

Evidence *against*, scoped:

- `[EV]` S12 maintainer: generic Qt-plugin creation in cxx-qt is
  unsupported/undocumented; symbol re-export from cdylib is broken without
  workarounds; PR #1442 experimental.
- `[NV]` KF constructor patterns, `KFileItemListProperties` binding, and
  `Q_PLUGIN_METADATA`/`K_PLUGIN_CLASS_WITH_JSON` emission from Rust:
  no fetched primary shows any of these; no live build attempted here.
- `[MT]` No real-world Rust `KOverlayIconPlugin`/`KAbstractFileItemActionPlugin`
  found in scoped searches (§2.3). The one real-world Rust-in-KDE-host data
  point (S12) is a QML module in plasmashell, not a KIO plugin in Dolphin.
- `[EV]` S13: Qt Bridge redirects Widgets/C++-only-API cases (the action
  plugin's shape) away from itself.

## NC answers — KDE half only, suggested destinations (not decisions)

- **NC-1 (does each surface admit Rust today with stable ABI?) — KDE half.**
  Evidence S1–S14 supports routing this to the decider as: *the supported,
  documented path to the Dolphin plugin objects is a C++-compiled
  `QObject` subclass (Qt-plugin metadata + moc + KF factory constructors);
  cxx-qt can generate the subclass half but its generic Qt-plugin export is
  maintainer-declared unsupported and the KF-specific pieces are
  `[NV]`/untested.* Suggested destination: a scoped `[NV]`-closing spike
  (cxx-qt subclass of `KOverlayIconPlugin` behind a hand-written/imported
  `Q_PLUGIN_METADATA` shim, loaded by real Dolphin) before any
  "Rust today" claim — or accept C++ shim + Rust logic behind a C ABI as
  the candidate shape for the decider to weigh. (Destination suggestion
  only; no verdict taken here.)
- **NC-3 (plugin-free alternative covering emblems + actions?) — KDE half.**
  Evidence S6+S2+S1 supports routing as: *servicemenus cover fixed,
  mimetype/count-gated context actions (any-language `Exec`, incl. Rust
  binaries) but structurally cannot paint emblems and cannot do
  state-dependent/variable dynamic actions.* Suggested destination:
  decider to split the requirement — servicemenu (+Rust `Exec`) for static
  actions if acceptable, overlay (and any dynamic actions) remaining on
  the compiled-plugin path; do not present servicemenus as an emblem
  substitute. (Destination suggestion only.)

## Open `[NV]` items for synthesis

1. No live build/run: Rust-generated `KOverlayIconPlugin`/`KFileItemAction`
   subclass inside Dolphin — untested in this axis.
2. `cxx-kde-frameworks` full binding inventory (does it expose KIOCore/KIOWidgets types?) — only the S14 tutorial subset fetched.
3. rust-qt/qtrs/qmetaobject-rs Qt6 plugin-export capability — index-level only (S15), scoped `[MT]`.
4. Whether the local C++ plugins' *logic* (projection parsing, gating) could
   move behind a small C++ shim + Rust staticlib without changing the
   loaded object shape — architecture question, no evidence fetched here.
