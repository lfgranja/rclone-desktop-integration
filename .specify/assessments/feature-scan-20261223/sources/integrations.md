# OS/file-manager integration research (2025–2026)

- **Slug**: feature-scan-20261223
- **Created**: 2026-12-23
- **Question**: which current OS/file-manager integration conventions and expectations (Linux desktop + Android) could rcloneDI adopt as NEW features without violating its anti-goals?
- **Baseline**: `.specify/assessments/feature-scan-20261220/research.md` (read; not repeated). This document only adds integration-surface findings.
- **Evidence confidence (overall)**: medium-high for API surface existence (official docs), medium for recency/version, low for Nemo/Caja specifics and exact Nautilus version introductions.
- **Method**: 30-minute timebox; official docs fetched via the context-mode indexer on 2026-12-23, plus repo checks to avoid proposing existing features. No credentials read. Nothing written in the repo.

## Coverage declared (what I actually did)

| Axis | Coverage | Notes |
|---|---|---|
| Languages | **EN only** | Official references (GNOME, KDE, Android, W3C, freedesktop) are English. Android docs expose localized mirrors (`hreflang` alternates: pt-BR, es-419, de, fr, ja, zh-CN, …) but I did not read them; they are translations of the same pages. PT/ES/DE/FR/JA/ZH **not searched** → declared gap, not a claim. |
| File managers | Nautilus (GNOME), Nemo (Linux Mint), Caja (MATE), Dolphin/KIO (KDE) | Nemo/Caja provider specifics are `[NV]`; only the shared Python payload is known from the repo. |
| Android | SAF `DocumentsProvider` + SAF client expectations | Behavior-change pages for Android 15/16 checked; no SAF-specific breaking change found there. |
| Desktop conventions | XDG autostart, systemd user services, libnotify + xdg-desktop-portal notifications | Tray/AppIndicator recorded as an **anti-goal**, not a recommendation. |
| Accessibility | WCAG 2.2 AA + ARIA live regions | Brief, as requested. |

## What changed since 2024

1. **Nautilus extension surface is now provider-based and narrower.** Current Nautilus Extension API (docs say version 52.alpha) exposes `ColumnProvider`, `FileInfo`, `InfoProvider`, `MenuProvider`, `PropertiesModelProvider`. `LocationWidgetProvider` was removed without replacement. [Nautilus Extension API](https://gnome.pages.gitlab.gnome.org/nautilus/) (accessed 2026-12-23; no doc date → [NV]).
2. **nautilus-python releases:** 4.0.1 (2024-04-19), 4.1.0 (2025-10-04, adds Nautilus 49 support; `MenuItem.icon`, `.priority`, `.tip` officially deprecated), 4.2.0 (2026-09-20, loading/duplicate-registration fixes). [nautilus-python NEWS.md](https://raw.githubusercontent.com/GNOME/nautilus-python/master/NEWS.md).
3. **KDE is fully on KF6 namespaces.** `KFileItemAction` plugins install under `kf6/kfileitemaction`; overlay-icon plugins under `kf6/overlayicon`; KIO DnD menu plugins under `kf6/kio_dnd`. [KAbstractFileItemActionPlugin](https://api.kde.org/kabstractfileitemactionplugin.html), [KOverlayIconPlugin](https://api.kde.org/koverlayiconplugin.html) (accessed 2026-12-23).
4. **KFileItemActions keeps gaining convenience APIs:** `createServiceMenuActions()` since 6.24, `setCurrentWorkingDirectory()`/`setParentObject()` since 6.32. [KFileItemActions](https://api.kde.org/kfileitemactions.html).
5. **Dolphin/KIO performance work continues** (Dolphin 26.08 + KIO blog, 2026-08-27). [Title only, not read → [NV]](https://blogs.kde.org/2026/08/27/dolphin-26.08-and-kio-part-two-what-got-faster-and-smaller).

## What does NOT change (still the convention)

- **Context menu + icon overlays/emblems + extra columns + properties tab** remain the four conventional file-manager status surfaces. Menu, not toolbar, is where third-party actions live.
- **Nautilus menu items** are still `MenuProvider` items; icons/priorities/tips are deprecated, so don't rely on them.
- **KDE prefers service menus for MIME-based actions** and reserves `KFileItemAction` plugins for complex/variable menus. [KAbstractFileItemActionPlugin](https://api.kde.org/kabstractfileitemactionplugin.html).
- **SAF roots/documents model**: roots advertise capabilities via `Root.COLUMN_FLAGS`; documents via `Document.COLUMN_FLAGS` (`FLAG_SUPPORTS_WRITE|DELETE|THUMBNAIL|…`); `isChildDocument` is mandatory for `ACTION_OPEN_DOCUMENT_TREE`. [DocumentsProvider reference](https://developer.android.com/reference/android/provider/DocumentsProvider) (accessed 2026-12-23).
- **XDG autostart** stays `$XDG_CONFIG_HOME/autostart/*.desktop` (with `Hidden=true` override). [ArchWiki XDG Autostart](https://wiki.archlinux.org/title/XDG_Autostart) (wiki, secondary; accessed 2026-12-23).
- **systemd user services** stay in `~/.config/systemd/user/`, enabled via `WantedBy=default.target`. [ArchWiki systemd/User](https://wiki.archlinux.org/title/Systemd/User), [systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html).
- **Notifications** stay libnotify-style with actions, or xdg-desktop-portal `org.freedesktop.portal.Notification` (v2) for sandboxed clients; buttons carry `label` + `action`. [libnotify](https://gnome.pages.gitlab.gnome.org/libnotify/), [portal Notification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html).
- **Tray/AppIndicator** stays an anti-goal here: nothing in this scan recommends it.
- **WCAG 2.2 AA** unchanged: contrast 4.5:1, plus the 2.2 additions (2.4.11 Focus Not Obscured, 2.5.7 Dragging Movements, 2.5.8 Target Size). [WCAG 2.2 Quick Reference](https://www.w3.org/WAI/WCAG22/quickref/).

## Already present in rcloneDI (do not re-propose)

- Dolphin overlay icons via `KOverlayIconPlugin` (`shell_integration/dolphin/rcloneoverlayplugin.cpp`).
- Android `isChildDocument` (`apps/android/provider/src/main/kotlin/io/mmdv/rclone/RcloneDocumentsProvider.kt:194`).
- Nautilus/Nemo/Caja Python emblem payload (single MIT payload; Caja runtime validated per `shell_integration/nautilus/README.md`).
- Mount persistence without autostart: spec 017 FR-008 explicitly defers autostart/login enablement (`specs/017-mount-persistence/spec.md:81`), so autostart is a decision, not a missing convention.

## Ranked top-5 NEW opportunities

Ranking: user value × conventionality × fit with anti-goals ÷ effort. All five are read-only projections or RC-triggered actions; none needs a sync engine, local operational DB, backend, telemetry, fake pin/evict, or a daemon with the app closed.

| # | Capability | Consumer | Effort | Why |
|---|---|---|---|---|
| 1 | **Android: root search, recents and thumbnails** — implement `querySearchDocuments(rootId, …, Bundle)` + `Root.FLAG_SUPPORTS_SEARCH`, `queryRecentDocuments` + `FLAG_SUPPORTS_RECENTS`, `openDocumentThumbnail` + `Document.FLAG_SUPPORTS_THUMBNAIL`. Today `rootFlags()` advertises only `FLAG_LOCAL_ONLY | FLAG_SUPPORTS_CREATE` (`RcloneDocumentsProvider.kt:267`). | Android system picker / Files app | M | Makes the provider a first-class SAF source (search + "recent" + previews) instead of a browsable tree; all reads go through the existing in-process engine. Search and recents are explicitly capability-gated by the platform, so skipping them silently degrades the UX. [DocumentsProvider](https://developer.android.com/reference/android/provider/DocumentsProvider). |
| 2 | **Nautilus properties page** via `PropertiesModelProvider` — mount state, VFS cache/health, upload queue, remote/path, "safe to unmount" hint. | Nautilus properties dialog | M | New provider interface exists in current Nautilus and nautilus-python; it is read-only by nature and reuses specs 013/015 data. No `LocationWidgetProvider` alternative exists, so properties is the remaining in-tree surface. [Nautilus Extension API](https://gnome.pages.gitlab.gnome.org/nautilus/), [nautilus-python reference](https://gnome.pages.gitlab.gnome.org/nautilus-python/). |
| 3 | **Nautilus list-view columns** via `ColumnProvider` — state, upload %, cache size per item. | Nautilus list view | S–M | Cheapest way to make mount state visible at a glance without opening the app; pure projection read (O(1), same data as the badge). Columns are a conventional surface and already supported by nautilus-python. [Nautilus Extension API](https://gnome.pages.gitlab.gnome.org/nautilus/). |
| 4 | **Actionable notifications** — xdg-desktop-portal `Notification.AddNotification` with buttons (e.g. "uploads pending → open panel", "mount failed → retry/details"), libnotify fallback. | Desktop notification center | S–M | Conventional, tray-free way to report background job completion/failure; buttons with `label`+`action` and `ActionInvoked` are the documented modern pattern. App-process only, so the anti-goal on a daemon with the app closed is respected. [portal Notification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html), [libnotify](https://gnome.pages.gitlab.gnome.org/libnotify/). |
| 5 | **Accessible monitoring dashboard (WCAG 2.2 AA)** — `aria-live="polite"` + `aria-atomic` status region for the 2 s refresh (announce deltas, not every poll), verify 2.4.11 Focus Not Obscured, 2.5.7 Dragging Movements, 2.5.8 Target Size (24×24 minimum; the app already targets 44 px). | Screen-reader/keyboard users of the panel | S | An auto-refreshing dashboard is the classic live-region trap: frequent DOM replacement spams or never announces. Cheap to fix, and it is a quality gate the project can evidence. [WCAG 2.2 Quick Reference](https://www.w3.org/WAI/WCAG22/quickref/), [MDN Live regions](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Guides/Live_regions). |

### Considered and rejected / deferred

- **Tray / AppIndicator**: anti-goal; not proposed. (Conventional on Linux, but rejected here.)
- **Nautilus location widget**: removed upstream without replacement; do not plan for it.
- **KDE service menus as a new action surface**: KDE recommends them for simple MIME actions, but rcloneDI actions must go through the broker (no credentials/CLI in the plugin), and the existing `KFileItemAction` + overlay plugins already cover Dolphin. Keep the kf6 namespaces verified; no new feature.
- **Autostart at login**: explicitly deferred by spec 017 FR-008; not a gap to fix silently.
- **Android `Root.FLAG_LOCAL_ONLY`**: advertised on a network-backed root (`RcloneDocumentsProvider.kt:267`). Semantics not verified in this scan → `[NV]`; worth checking against `DocumentsContract.Root` docs (could be intentional to keep the root out of cloud-sync UIs, or a mis-advertisement).

## Sources

All accessed 2026-12-23 from public HTTPS URLs; no credentials embedded.

| # | Title | URL | Date |
|---|---|---|---|
| 1 | Nautilus Extension API (GI docs) | https://gnome.pages.gitlab.gnome.org/nautilus/ | no date on page → [NV] |
| 2 | nautilus-python Reference Manual | https://gnome.pages.gitlab.gnome.org/nautilus-python/ | no date → [NV] |
| 3 | nautilus-python NEWS.md | https://raw.githubusercontent.com/GNOME/nautilus-python/master/NEWS.md | releases 2024-04-19, 2025-10-04, 2026-09-20 |
| 4 | Nemo Extensions README | https://github.com/linuxmint/nemo-extensions | no date → [NV] |
| 5 | KAbstractFileItemActionPlugin (KIO API) | https://api.kde.org/kabstractfileitemactionplugin.html | no date → [NV] |
| 6 | KOverlayIconPlugin (KIO API) | https://api.kde.org/koverlayiconplugin.html | no date → [NV] |
| 7 | KFileItemActions (KIO API) | https://api.kde.org/kfileitemactions.html | no date → [NV] |
| 8 | Dolphin 26.08 and KIO, part two | https://blogs.kde.org/2026/08/27/dolphin-26.08-and-kio-part-two-what-got-faster-and-smaller | 2026-08-27 (title only, [NV] content) |
| 9 | Open files using the Storage Access Framework | https://developer.android.com/guide/topics/providers/document-provider | last updated 2026-12-14 |
| 10 | DocumentsProvider reference | https://developer.android.com/reference/android/provider/DocumentsProvider | no date → [NV] |
| 11 | Access documents and other files from shared storage (SAF client) | https://developer.android.com/training/data-storage/shared/documents-files | no date → [NV] |
| 12 | Behavior changes: all apps (Android 15) | https://developer.android.com/about/versions/15/behavior-changes-all | no date → [NV] |
| 13 | Behavior changes: all apps (Android 16) | https://developer.android.com/about/versions/16/behavior-changes-all | no date → [NV] |
| 14 | WCAG 2.2 Quick Reference (W3C) | https://www.w3.org/WAI/WCAG22/quickref/ | WCAG 2.2 Rec. 2023-10-05; quickref date [NV] |
| 15 | MDN ARIA live regions | https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Guides/Live_regions | no date → [NV] |
| 16 | xdg-desktop-portal Notification (v2) | https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html | interface v2, no date → [NV] |
| 17 | libnotify reference | https://gnome.pages.gitlab.gnome.org/libnotify/ | no date → [NV] |
| 18 | ArchWiki: systemd/User | https://wiki.archlinux.org/title/Systemd/User | wiki, no fixed date → [NV] |
| 19 | ArchWiki: XDG Autostart | https://wiki.archlinux.org/title/XDG_Autostart | wiki, no fixed date → [NV] |
| 20 | systemd.service(5) | https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html | rolling "latest" → [NV] |

Local evidence (repo, not web): `shell_integration/dolphin/rcloneoverlayplugin.cpp`, `apps/android/provider/src/main/kotlin/io/mmdv/rclone/RcloneDocumentsProvider.kt`, `shell_integration/nautilus/README.md`, `specs/017-mount-persistence/spec.md`.

## Confidence & gaps

- **High**: Nautilus provider set, KDE plugin namespaces, SAF capability model, WCAG 2.2 AA criteria (all from official docs).
- **Medium**: whether the Nautilus `PropertiesModelProvider`/`ColumnProvider` are available in the distro versions users run (`[NV]`; needs a packaging/version check).
- **Low / open**:
  - `[NV]` Nemo and Caja provider APIs beyond the shared Python emblem payload (Caja-python source URL 404'd; not retried).
  - `[NV]` Android thumbnail generation cost: `openDocumentThumbnail` must be cheap; a remote read + decode per icon could hammer the engine, so cache or skip non-images.
  - `[NV]` exact Nautilus version that introduced `PropertiesModelProvider` and removed `LocationWidgetProvider`.
  - Languages other than EN not read (declared above).
