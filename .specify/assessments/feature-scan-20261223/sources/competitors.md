# Competitor survey 2026-12-23: desktop cloud-file clients and rclone GUIs

- **Purpose**: fresh survey for rcloneDI (Linux desktop GUI/observatory for rclone + Android SAF provider), looking for NEW feature opportunities.
- **Inherited baseline**: `.specify/assessments/feature-scan-20261220/research.md` + `sources/competitor-features.md` (20 features across 12 products). This document does not repeat the baseline; it re-checks the landscape as of 2026-12-23 and adds what the baseline did not name.
- **Method**: web search + primary pages (official sites, GitHub READMEs, vendor support docs) fetched 2026-12-23 and indexed. Every claim is cited with title + URL; undated pages are marked `[NV]` for date.
- **Language coverage actually achieved**: searches were run in **EN, PT, DE, JA, ES and ZH**; **FR was not tried**. All *loaded sources* are English-language pages because the rclone/cloud-client ecosystem publishes in English; no non-English primary document was loaded, so non-English queries only confirmed the same products (Rclone UI, RcloneView, Rclone Manager).

---

## 1. What changes / what does not change for rcloneDI

**What does NOT change** (confirmed by this scan):

- rcloneDI stays an rclone *commander/observer* over the RC API, never a sync engine. Every competitor below that syncs (GoodSync, Syncthing, MultCloud, Air Explorer, RcloneView jobs) does conflict resolution; rcloneDI keeps its anti-goal of no sync engine and no local operational DB.
- No background daemon or tray with the app closed. This is now a *documented differentiator*: Rclone UI explicitly keeps running in the tray after windows close, and Mountain Duck runs in the status bar/tray. Adopting that would violate the anti-goal, so it is listed as "do not adopt".
- No fake pin/evict. OneDrive Files On-Demand is the consumer benchmark (online-only cloud icon, "Always keep on this device", "Free up space"), but its semantics are a sync-engine feature. rcloneDI keeps showing honest VFS-backed state instead.
- No backend/login/telemetry: nothing in this scan requires an account (Cyberduck is explicitly "No registration or account required").

**What changes** (new or sharpened opportunities):

- Mounting is still the #1 value proposition of every peer (Mountain Duck, ExpanDrive, RaiDrive, Rclone UI, RcloneView). rcloneDI already mounts; the gap is *mount quality and options*, not mount existence.
- "Compare folders" is sold as a core feature by RcloneView and is read-only by nature: it fits rcloneDI without becoming a sync engine.
- Server-side / cloud-to-cloud transfers are the core value of Air Explorer, MultCloud and RcloneView; a one-shot copy (not sync) action is adoptable.
- Transfer observability (history, retry, bandwidth limit, desktop notifications) is table stakes in peers and cheap via rclone RC (`core/transferred`, `core/bwlimit`).
- Guided setup/onboarding is now a marketed feature (RcloneView 1.5 wizard); rcloneDI's pre-flight mode is the natural host for it.

---

## 2. Survey

Legend for effort: **S** = days, **M** = weeks, **L** = months (relative to rcloneDI's current architecture).

### 2.1 rclone GUI frontends

| Product | What it does | Features users care about | Pricing | Adoptable without becoming a sync engine? |
|---|---|---|---|---|
| **Rclone UI** (`rcloneui.com`, "official desktop app for rclone", open source `rclone/rclone-ui`) | Menu-bar/tray desktop GUI for copy, sync, mount, share across 70+ storage kinds | Schedules (hourly/nightly/cron), watchers, mounts, notifications on failure/finish, mounts keep running when windows close, bundled FUSE/WinFsp | Free, open source | Partly: notifications and mount-failure surface yes; tray/background daemon **no** (anti-goal). |
| **RcloneView** (`rcloneview.com`) | Cross-platform rclone GUI: dual-pane explorer, jobs, scheduler, mount, remote manager | One-click Copy/Sync/Compare, Job Manager with history, Remote Manager import/export, onboarding wizard, versioned backups, inline preview, mobile pairing, encrypted-remote view | Free core; Plus for automations; secondary source says Plus $19.80/yr or $99.80 lifetime `[NV]` | Yes for Compare (read-only), preview and guided setup; import/export touches credentials, needs a reviewed flow; scheduling only while app is open. |
| **RClone Manager** (`Zarestia-Dev/rclone-manager`) | Tauri GUI + headless server; file manager "Nautilus", mounts, dashboard, workflow builder | Node-based workflow canvas, job watcher with bandwidth control, quick runs, remote overview | Free, open source | Partly: bandwidth control and transfer watcher yes; workflow canvas and headless server add daemon complexity (no). |
| **Rclone Browser** (`kapitainsky/RcloneBrowser`) | Classic desktop GUI for rclone | Job queue, mount, file browsing | Free, donation-funded | Its last release is old (1.8.0, 2020, per secondary source `[NV]`); nothing new to adopt beyond what we already do. |
| **RcloneTray** | Legacy tray icon for rclone | Tray presence only | n/a | Not adoptable: tray anti-goal; details unverified this scan `[NV]`. |

### 2.2 Cloud desktop clients

| Product | What it does | Features users care about | Pricing | Adoptable? |
|---|---|---|---|---|
| **Mountain Duck** (`mountainduck.io`) | Mounts server/cloud storage as a disk in Finder/Explorer | Smart Synchronization (keep offline on demand), status bar/tray with progress and connection management, Finder/Explorer context-menu share links with expiry (S3, Swift, Azure, B2, Dropbox, Drive, OneDrive, Nextcloud) | Paid license, trial; exact price `[NV]` | Share-link expiry via broker: yes (rcloneDI already has public-link). Keep-offline/pin: no (sync engine). Tray: no. |
| **Cyberduck** (`cyberduck.io`) | Free multi-protocol file browser | Bookmarks (drag&drop, Spotlight import, history), Cryptomator-compatible client-side encryption, protocols | Free (GPL), donations / App Store version | Bookmark/history UX and encrypted-remote view: yes (read-only). |
| **ExpanDrive** (`expandrive.com`) | "The cloud, as a drive" on macOS/Windows/Linux, no sync | Native drive letters, 15 cloud integrations | Free personal; Business $29/mo up to 10 users; Enterprise custom | Mount-as-drive parity: yes; nothing else new. |
| **Air Explorer** (`airexplorer.net`) | Multi-cloud manager for Windows/Mac, 40+ services | Cloud-to-cloud transfer without re-download, scheduled syncs, encryption, CLI, AI control (Pro) | Free (1 account/cloud); Pro paid, price `[NV]` | Server-side copy between remotes: yes. Scheduled syncs: no. |
| **RaiDrive** (`raidrive.com`) | Mounts cloud/WebDAV/SFTP/FTP as USB-like drive on Windows/Linux | Huge provider list, drive-letter mounting | Free + paid tiers | Mount parity (rclone already covers providers). |
| **MultCloud** (`multcloud.com`) | Cloud-to-cloud transfer/backup/sync in browser | Transfer without download, one-way and two-way sync, 4 sync modes, real-time sync, offline transfer, 30+ services | Free 5GB traffic/month; paid unlimited | Server-side copy/transfer view: yes. Sync modes: no. |
| **GoodSync** (`goodsync.com`) | Backup + sync across devices/clouds | One-way backup or two-way sync, real-time/periodic/scheduled automation, Connect | Free trial; paid | No new read-only feature; it is the sync-engine category itself. |
| **Syncthing** (`syncthing.net`) | Continuous P2P file synchronization, open protocol | Real-time sync, open spec, web GUI | Free, open source | No (sync engine, opposite anti-goal). |
| **OneDrive Files On-Demand** (Microsoft support) | Online-only vs always-available files in Explorer | Cloud-icon status, "Always keep on this device", "Free up space"; desktop search finds online-only files by name but not their contents | Included with OneDrive | Status semantics are a reference for honest state display; pin/evict behavior is an anti-goal. |
| **Dropbox desktop** | Not re-verified this scan (the docs URL 404'd); known consumer benchmark for online-only files `[NV]` | — | — | — |
| **Google Drive for desktop** | Not fetched this scan `[NV]` | — | — | — |

### 2.3 Modern file-manager-style UIs

- RcloneView's dual-pane explorer with Home/Remote/Settings tabs is the closest "file manager" peer (`interface-guide`).
- RClone Manager ships a "Nautilus" file manager view (`github.com/Zarestia-Dev/rclone-manager`).
- rcloneDI already has the strongest OS-level integration in this set (Nautilus/Nemo/Caja/Dolphin overlays + broker), which no competitor above matches natively on Linux.

---

## 3. Ranked top-5 new opportunities

Ranking by user pain × competitor presence × fit with the anti-goals ÷ effort.

| # | Capability | Consumer | Effort | Why |
|---|---|---|---|---|
| 1 | **Mount options dialog** (VFS cache mode, max-size, write-back, read-only, mount opts) | Anyone mounting a remote from the mount panel | M | Every mount-centric peer wins on "mount just works" (Mountain Duck, ExpanDrive, RaiDrive, Rclone UI); rcloneDI currently mounts with defaults. Highest-leverage setting, closes baseline pains #1/#2. |
| 2 | **Transfer history + retry + bandwidth limit** (`core/transferred`, `core/stats-reset`, `core/bwlimit`) | Users moving files, watching the transfers panel | S | RClone Manager ships a job watcher with bandwidth control; Rclone UI notifies on failure. Cheap via RC, no new storage (in-memory only), visible value. |
| 3 | **Read-only folder compare/diff between two paths** | Users deciding what to copy between local/remote | M | RcloneView sells Compare as a core button. Read-only diff is structurally not a sync engine; can build on existing path/status plumbing. |
| 4 | **Server-side copy/move between remotes (one-shot, not sync)** | Transfer panel / remote browser users | M | Core value of Air Explorer and MultCloud (cloud-to-cloud without download). rclone does server-side copy when providers allow; it is a transfer action, not conflict resolution. |
| 5 | **Guided first-run setup wizard + reviewed config import** (pre-flight mode) | New users on first launch | M | RcloneView 1.5 markets an onboarding wizard; rcloneDI already has pre-flight diagnostics. Import must show a settings diff and never print secrets. |

**Do NOT adopt (anti-goal reinforcement):** background tray/daemon (Rclone UI, Mountain Duck), scheduled syncs with the app closed (RcloneView, GoodSync), pin/keep-offline (Mountain Duck Smart Synchronization, OneDrive), workflow canvas/headless server (RClone Manager), real-time/two-way sync (Syncthing, MultCloud, GoodSync).

---

## 4. Sources

All accessed 2026-12-23; `[NV]` = page undated or claim not verified on a primary page.

1. Rclone UI home — "The official desktop app for rclone" (mounts, schedules, watchers, notifications, tray) — https://rcloneui.com/ `[NV]`
2. RcloneView home — https://rcloneview.com/ `[NV]`
3. RcloneView Support, "FREE vs PLUS License — Feature Comparison" — https://rcloneview.com/support/blog/free-vs-plus-license-rcloneview `[NV]`
4. RcloneView Support, "Interface Guide" (Home/Remote/Settings, Sync/Compare/Job Manager/New Window) — https://rcloneview.com/support/howto/rcloneview-basic/interface-guide `[NV]`
5. Zarestia-Dev/rclone-manager, GitHub README (Tauri GUI + headless server, workflow builder, Nautilus, job watcher, bandwidth control) — https://github.com/Zarestia-Dev/rclone-manager `[NV]`
6. hysenlabs.com, "RClone Manager: a Tauri GUI and headless server for rclone" (secondary) — https://hysenlabs.com/projects/zarestia-dev-rclone-manager `[NV]`
7. kapitainsky/RcloneBrowser, GitHub README (AppImage Linux, donation-funded signing) — https://github.com/kapitainsky/RcloneBrowser `[NV]`
8. Mountain Duck home (mount as disk, Smart Synchronization, tray, share-link context menu) — https://mountainduck.io/ `[NV]`
9. Mountain Duck documentation, sync — https://docs.mountainduck.io/mountainduck/connect/sync/ `[NV]`
10. Cyberduck home (bookmarks, history, Cryptomator, GPL) — https://cyberduck.io/ `[NV]`
11. Cyberduck documentation (protocols) — https://docs.cyberduck.io/protocols/ `[NV]`
12. ExpanDrive home (mount, no sync; free personal, Business $29/mo up to 10 users, Enterprise custom) — https://www.expandrive.com/ `[NV]`
13. Air Explorer home + FAQ (40+ services, free vs Pro: unlimited accounts, scheduled syncs, encryption, CLI, AI control) — https://www.airexplorer.net/en/ `[NV]`
14. RaiDrive home ("Mount a Cloud Storage like a USB drive", Windows/Linux) — https://www.raidrive.com/ `[NV]`
15. MultCloud home (transfer, backup, one-way/two-way sync, timed sync) — https://www.multcloud.com/ `[NV]`
16. MultCloud pricing (free 5GB/month, 30+ services, 4 sync modes) — https://www.multcloud.com/price.html `[NV]`
17. GoodSync home (backup/sync, real-time/periodical/scheduled automation, free trial) — https://www.goodsync.com/ `[NV]`
18. Syncthing home (continuous file synchronization, open protocol/source) — https://syncthing.net/ `[NV]`
19. Microsoft Support, "Save disk space with OneDrive Files On-Demand for Windows" (online-only, always keep on device, free up space, search limits) — https://support.microsoft.com/en-us/onedrive/save-disk-space-with-onedrive-files-on-demand-for-windows `[NV]`
20. Secondary comparison snippet (RcloneView Plus $19.80/yr or $99.80 lifetime; Rclone Browser 1.8.0 in 2020) from a web-search result roundup `[NV]` (not a primary page)

---

## 5. Coverage & confidence

- **Coverage**: rclone GUIs (Rclone UI, RcloneView, RClone Manager, Rclone Browser, RcloneTray), cloud desktop clients (Mountain Duck, Cyberduck, ExpanDrive, Air Explorer, RaiDrive, MultCloud, GoodSync, Syncthing, OneDrive Files On-Demand) and file-manager-style UIs. Dropbox and Google Drive desktop were not re-verified this scan; Nextcloud desktop page 404'd.
- **Languages**: EN sources fully; searches also run in PT, DE, JA, ES, ZH, which surfaced no additional products or non-English primary docs. FR not tried.
- **Confidence**: medium-high on feature presence (primary vendor pages), medium on pricing (several prices are secondary or unfetched), low on release dates (most pages undated).
- **Main uncertainty**: whether any 2026 newcomer outside the rclone ecosystem offers a read-only "observatory" model closer to rcloneDI; the searches did not surface one.
