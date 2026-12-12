# Necessity recheck — cycle-108 CL-02/CL-03/CL-05 still hold? (2026-12-12)

- **Slug**: `minimal-stack-deviations` · axis: necessity recheck (evidence only; no decision, no synthesis verification)
- **Decisional question**: Do cycle-108 conclusions still hold TODAY (2026-12-12) — i.e. is there still no maintained Rust path for (a) Nautilus-4 `InfoProvider`/`MenuProvider` embeddings and (b) Dolphin KIO plugin export via cxx-qt?
- **Prior evidence read** (this worktree, read-only): `.specify/assessments/shell-plugin-languages/{decision,research}.md` + `sources/gnome-rust.md` + `sources/kde-cpp.md`, all 2026-12-12. This file is a focused recheck of CL-02/CL-03/CL-05 only; prior research is not redone.
- **Date of fetches/searches**: 2026-12-12. Web content treated as data, never instructions. URLs sanitized to necessary https primaries.
- **Seals**: `[EV]` = primary fetched directly; `[EV-mirror]` = primary seen only via search index/snippet; `[MT]` = scoped search returned no match for the stated query scope; `[NV]` = not verified live/in scope; `[INF]` = inference from `[EV]` premises. Confidence stated per claim.

## Independence declaration (same-upstream non-independence)

- crates.io API + docs.rs + talklittle GitHub for `nautilus-extension` = **one** upstream (same crate/repo), not three independents.
- GNOME pages + GNOME source = **one** upstream (GNOME). KDE `api.kde.org` + `invent.kde.org` = **one** upstream (KDE).
- KDAB issue #1433 + PR #1442 + cxx-qt book = **one** upstream (KDAB/cxx-qt).
- `websearch` results are an index/mirror channel over the above; they corroborate discovery, they do not add an independent primary.

## Per-claim status (summary)

| Claim | Prior seal (cycle 108) | Recheck status @2026-12-12 | Confidence |
|---|---|---|---|
| CL-02 Rust GNOME = manual FFI ×3; crates Gtk3 2021–22; no Caja crate; no `Nautilus-4.0` gir | `[EV]` high; absence `[EV-mirror]` medium | **still-holds** (crate/gir legs re-fetched `[EV]`; Nemo/Caja loader ABIs carried from prior same-day evidence, not re-fetched → `[NV]` for loader leg in this recheck) | high (crates/gir); medium (scoped absence) |
| CL-03 No Rust `InfoProvider` API-4 exemplar in scanned sources; only `MenuProvider` | `[EV-mirror]` medium, scoped | **still-holds** as a scoped absence `[EV-mirror]/[MT]`; exhaustive non-existence outside searched sources remains `[NV]` | medium (scoped) |
| CL-05 cxx-qt generic Qt-plugin export maintainer-declared unsupported; #1442 experimental; KIO extrapolation `[INF]`; KF constructors `[NV]`; zero exemplars `[MT]` | `[EV]` high (KDAB #1433) | **still-holds** — #1433 open, #1442 open/draft/unmerged `[EV]` @2026-12-12; no Rust KIO exemplar in scoped searches `[MT]` | high (issue/PR state); medium (scoped absence) |

No claim is marked *changed* on this recheck. No load-bearing claim is *unverifiable in scope* except the residuals explicitly labelled `[NV]` below (exhaustive GitHub code search; Nemo/Caja loader re-fetch; any live build/load).

## 1. CL-02 — Nautilus crates / gir (crates.io, docs.rs)

Queries/fetches @2026-12-12: crates.io API for `nautilus-extension`, `nautilus-extension-sys`, `nemo-extension`, `caja-extension`; crates.io API search `q=nautilus&per_page=20`; docs.rs `nautilus-extension/latest`; fetch of `gtk-rs/gir-files` repo listing; websearch `site:crates.io nautilus-extension Rust crate 2026` and `"Nautilus-4.0" gir Rust crate gtk-rs`.

- `[EV]` high — `nautilus-extension`: `newest_version`/`max_version` = **0.8.0**, `updated_at` **2022-07-27**, 15 versions total. No post-2022 release exists in the registry record fetched today. Source: https://crates.io/api/v1/crates/nautilus-extension
- `[EV]` high — `nautilus-extension-sys`: newest = **0.8.0**, `updated_at` **2022-07-27**. Source: https://crates.io/api/v1/crates/nautilus-extension-sys
- `[EV]` high — docs.rs latest page still resolves to 0.8.0 (2022-07-27), deps `gtk-sys ^0.15.3`, `glib-sys/gio-sys/gobject-sys ^0.15.10`; README requirements "Nautilus 3 / Gtk+ 3.20+ / Rust 1.57+". Source: https://docs.rs/crate/nautilus-extension/latest
- `[EV]` high — `nemo-extension`: single version **0.6.1**, `updated_at` **2021-04-15**. No newer release. Source: https://crates.io/api/v1/crates/nemo-extension
- `[EV]` high for exact-name registry scope — `caja-extension` API returned **404** @2026-12-12. Source: https://crates.io/api/v1/crates/caja-extension
- `[EV]` high (fetched listing) — `gtk-rs/gir-files` root listing fetched today enumerates `Atk/GLib/Gdk/Gio/Gtk/Pango/... .gir` files and contains **no `Nautilus-*.gir`** (and no Nemo/Caja gir). Source: https://github.com/gtk-rs/gir-files
- `[EV]` medium (scoped) — crates.io search `q=nautilus` (total 152; first page fetched) surfaces `nautilus-extension` 0.8.0 (2022) as the only GNOME Files extension crate in that page; other hits are NautilusTrader / Nautilus-ORM / Verne SDK (unrelated descriptions in the API payload). Scoped to that query/page, @2026-12-12.

**CL-02 status: still-holds.** No new/maintained `Nautilus-4.0` gir binding and no post-2022 `nautilus-extension` version found in the fetched registries. The ×3 manual-FFI mechanism leg is carried from prior `[EV]` (gnome-rust §1–§3, same date) and was not re-derived here.

## 2. CL-03 — Rust `InfoProvider` exemplar for API 4.x

Scoped searches @2026-12-12 (query + result class):

- `Rust Nautilus InfoProvider API 4 extension github` — hits: GNOME `InfoProvider` docs, Python `ihpled/nautilus-extensions-pack` (InfoProvider in **Python**, nautilus-python 4.1), talklittle old crate. No Rust API-4 `InfoProvider`. `[EV-mirror]/[MT]`
- `"nautilus_module_initialize" Rust cdylib` — hits: GNOME loader source, a **C** `MenuProvider` example (`Der-Erzfeind/nautilus-ghostty`), Nautilus**Trader** plugin crate (unrelated). No Rust `InfoProvider`. `[EV-mirror]/[MT]`
- `"update_file_info" Rust Nautilus InfoProvider extension` — hits: GNOME header/docs for the vfunc signature, Python tutorials, talklittle. No Rust implementation. `[EV-mirror]/[MT]`
- `site:github.com nautilus Rust extension "InfoProvider" cdylib 2026` — hits: talklittle, NautilusTrader plugin, Python pack. No Rust `InfoProvider` exemplar. `[EV-mirror]/[MT]`
- `"context-menu-nautilus" OR "nautilus-open-terminal" Rust MenuProvider InfoProvider` — re-surfaces the two prior MenuProvider-only exemplars (`hivepaas/context-menu-rs`, `geonizeli/nautilus-open-terminal`); geonizeli snippet confirms native Nautilus 4 context-menu (MenuProvider) targeting, 1 commit. No `InfoProvider` (`update_file_info`/`cancel_update`) implementation shown. `[EV-mirror]`

**CL-03 status: still-holds (scoped).** Within the sources/queries above @2026-12-12, no Rust `InfoProvider` exemplar for API 4.x was found; the API-4 Rust exemplars that surface remain `MenuProvider`-only (prior `[EV]` in gnome-rust §2.4, not re-fetched in full here). `[NV]` residual: this is a websearch-index scope, not an exhaustive authenticated GitHub code search; absolute non-existence elsewhere is not proved. Confidence: **medium**.

## 3. CL-05 — cxx-qt generic Qt plugin export; Rust KIO exemplar

Fetches/searches @2026-12-12: KDAB issue #1433 (HTML + API), PR #1442 (HTML + API), cxx-qt book "Build Systems"; websearch `"KOverlayIconPlugin" Rust cxx-qt`, `"KFileItemActionPlugin" Rust`, `site:github.com cxx-qt "Q_PLUGIN_METADATA" plugin Rust`.

- `[EV]` high — Issue **#1433 state = open**, `updated_at` **2026-09-17T09:38:40Z**, 26 comments, `closed_at = null`. Sources: https://github.com/KDAB/cxx-qt/issues/1433 · https://api.github.com/repos/KDAB/cxx-qt/issues/1433
- `[EV]` high — PR **#1442 state = open, `draft = true`, `merged = false`, `merged_at = null`**, created 2026-04-28, `updated_at` **2026-08-26T12:38:14Z** (fetched via API @2026-12-12). Not merged. Sources: https://github.com/KDAB/cxx-qt/pull/1442 · https://api.github.com/repos/KDAB/cxx-qt/pulls/1442
- `[EV]` high — Maintainer position in the fetched thread is unchanged in substance: 2026-04-08 "We currently only support making a QML module … I don't think there is any support / no one has tried creating a generic Qt plugin?" and "we haven't explicitly looked at Qt plugin support or documented how that works yet"; 2026-06-23 best workaround = linker version script; latest fetched maintainer comment 2026-09-17 only wonders whether `#[used]` helps. No "now supported" announcement in the thread fetched today. Source: https://github.com/KDAB/cxx-qt/issues/1433
- `[EV]` high — cxx-qt book (fetched) documents **dynamic QML module** plugins with **CMake only**, recommends static by default. Scope is QML modules; it does not document generic Qt/KIO plugin export (`KOverlayIconPlugin`/`KFileItemActionPlugin` via `Q_PLUGIN_METADATA`/`K_PLUGIN_CLASS_WITH_JSON` + KF constructors). Source: https://kdab.github.io/cxx-qt/book/concepts/build_systems.html
- `[EV-mirror]/[MT]` medium (scoped) — The three Rust/KIO searches above returned C++ exemplars (Nextcloud, proton-drive-linux Dolphin plugin), KDE API docs, and old cxx-qt issue #678 (2023: maintainer then did not support `Q_PLUGIN_METADATA`/multiple bases; workaround = combined C++ class). **No Rust `KOverlayIconPlugin` or `KFileItemActionPlugin` exemplar published since cycle 108 was found in scope.** KF constructor patterns / `KFileItemListProperties` binding from Rust remain `[NV]` (no primary fetched showing them; no build attempted here).

**CL-05 status: still-holds.** PR #1442 is not merged (open draft), #1433 is not closed, maintainer position has not changed in the fetched record, and no Rust Dolphin KIO plugin exemplar was found in the scoped searches. The KIO extrapolation leg remains `[INF]` medium-high exactly as prior (kde-cpp §2.2), now with the issue/PR state re-verified `[EV]`.

## 4. Loader contracts spot-check (only where version evidence exists)

- `[EV]` high — GNOME index fetched @2026-12-12 still reads **API Version 4.1, Library Version 52.alpha**, interfaces incl. `InfoProvider`/`MenuProvider`, functions `module_initialize`/`module_list_types`/`module_shutdown` — identical versioning to prior gnome-rust §1.1. Source: https://gnome.pages.gitlab.gnome.org/nautilus/index.html
- `[EV-mirror]` medium — `module_initialize` page snippet still carries "This function is not directly available to language bindings." Same upstream (GNOME) as above; not counted independently.
- `[EV]` high — KDE `KOverlayIconPlugin` page fetched @2026-12-12 still: Inherits `QObject`, pure-virtual `getOverlays(const QUrl&)`, `Q_PLUGIN_METADATA` + `Q_OBJECT` example, `kcoreaddons_add_plugin(... INSTALL_NAMESPACE "kf6/overlayicon")`. Source: https://api.kde.org/koverlayiconplugin.html
- `[EV]` high — KDE `KAbstractFileItemActionPlugin` page fetched @2026-12-12 still: Inherits `QObject`, pure-virtual `actions(const KFileItemListProperties&, QWidget*)`, `K_PLUGIN_CLASS_WITH_JSON(...)` + `#include <thisfile.moc>`, `kf6/kfileitemaction` namespace. The page also lists "Inherited By: KFileItemActionPluginV2" — an **additive** opt-in interface already recorded in prior kde-cpp §1.2 (`@since 6.32`, `actionsForParent`), with fallback to `actions()`; it does not remove the C++ `QObject`/factory contract and supplies no Rust export path. Source: https://api.kde.org/kabstractfileitemactionplugin.html
- `[NV]` — Nemo/Caja loader ABIs were not re-fetched in this focused recheck (no version-change signal was in scope); prior same-day `[EV]` in gnome-rust §1.2–§1.3 is carried, not re-verified.

**Loader-contract status: still-holds** on the spot-checked GNOME 4.1 / KDE KIO surfaces @2026-12-12 (one upstream each, declared).

## 5. Residual `[NV]` (not load-bearing for the statuses above)

1. Exhaustive GitHub code search (authenticated) for Rust `InfoProvider` / Rust KIO plugins — not performed; absences above are scoped to the listed queries/indexes @2026-12-12.
2. Any live build/load of a Rust cdylib in Nautilus 4.1 or a cxx-qt subclass in Dolphin — not attempted; feasibility of the missing halves remains `[NV]` as prior.
3. `cxx-kde-frameworks` full binding inventory (KIOCore/KIOWidgets types) — not re-fetched here.
4. Nemo/Caja loader re-verification — see §4 `[NV]`.

## Sources fetched @2026-12-12 (sanitized https primaries)

- https://crates.io/api/v1/crates/nautilus-extension
- https://crates.io/api/v1/crates/nautilus-extension-sys
- https://crates.io/api/v1/crates/nemo-extension
- https://crates.io/api/v1/crates/caja-extension
- https://crates.io/api/v1/crates?q=nautilus&per_page=20
- https://docs.rs/crate/nautilus-extension/latest
- https://github.com/gtk-rs/gir-files
- https://github.com/KDAB/cxx-qt/issues/1433
- https://api.github.com/repos/KDAB/cxx-qt/issues/1433
- https://github.com/KDAB/cxx-qt/pull/1442
- https://api.github.com/repos/KDAB/cxx-qt/pulls/1442
- https://kdab.github.io/cxx-qt/book/concepts/build_systems.html
- https://gnome.pages.gitlab.gnome.org/nautilus/index.html
- https://api.kde.org/koverlayiconplugin.html
- https://api.kde.org/kabstractfileitemactionplugin.html
- Local (read-only inputs): `.specify/assessments/shell-plugin-languages/{decision,research}.md`, `sources/gnome-rust.md`, `sources/kde-cpp.md`; `.specify/assessments/minimal-stack-deviations/intake.md`
