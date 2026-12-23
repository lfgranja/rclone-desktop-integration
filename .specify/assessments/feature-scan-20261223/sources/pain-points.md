# Pain-point survey (2025–2026 refresh) — rcloneDI

- **Slug**: feature-scan-20261223
- **Date**: 2026-12-23
- **Question**: which real user pains around rclone and desktop/Android clients are current in 2025–2026, and which NEW GUI capabilities would close them (beyond the inherited baseline)?
- **Inherited baseline (not repeated)**: `.specify/assessments/feature-scan-20261220/research.md` and its `sources/user-pain-points.md` (15 pains, accessed 2026-12-20).
- **Method**: primary sources only, EN; GitHub REST search (rclone/rclone, rclone/rclone-ui, Zarestia-Dev/rclone-manager, newhinton/Round-Sync, xupefei/RCX), forum.rclone.org Discourse search/JSON, rclone changelog, Stack Exchange API, web search for PT/DE. All URLs public `https://`, no credential, no private host.
- **Overall confidence**: medium-high for EN primary sources; low for non-EN.

## Coverage achieved (declared honestly)

| Language | What was actually reachable | Status |
|---|---|---|
| EN | GitHub issues/PRs/releases, forum.rclone.org, rclone.changelog, Round-Sync, Stack Overflow API | **done** |
| PT | web-search snippets of r/pt-br translated Reddit pages and forum threads ([NV] dates, Reddit itself blocked); forum searches `montar`/`espaço` → 0 topics 2025+; `pt.stackoverflow` has no rclone-tagged questions | **partial (snippets only)** |
| DE | forum search `Speicher` → 0; DE web search returned only old EN threads | **not achieved** |
| ES | forum search `no puedo montar` → 0; `es.stackoverflow` no rclone tag | **not achieved** |
| FR | forum search `espace disque` → 0 | **not achieved** |
| JA | forum search `マウント` → only unrelated 2025 threads (nfsmount memory, case sensitivity) | **not achieved (no signal)** |
| ZH | not attempted beyond forum default | **not achieved** |
| Reddit | JSON endpoints returned empty this run (blocked); baseline already covers Reddit through 2026-12 | **gap this run** |

## What changes vs the 2026-12-20 baseline

1. **Upstream shipped the RC surface the product plans to consume.** `vfs/stats`, `vfs/queue`, `vfs/queue-set-expiry`, `--vfs-cache-min-free-space`, `--vfs-disk-space-total-size` and mount RC options landed in **v1.70.0 (2025-06-17/18)**; `mount/*` now honours `_filter`/`_config` and accepts flat VFS/Mount options in **v1.75.0 (2026-07-31)** (rclone changelog, https://github.com/rclone/rclone/blob/master/docs/content/changelog.md). The 013/014/015 specs no longer depend on fork-only `[NV]` methods for their core data.
2. **The GUI landscape is no longer "immature".** `rclone/rclone-ui` (rcloneui.com) was created 2025-01-22, has 2 606 stars, 12 open issues and was pushed 2026-12-17; `Zarestia-Dev/rclone-manager` has 1 272 stars; Monti appeared 2026-11-15; rclone now ships a built-in web GUI (`rclone gui`) with its own 2026 issue stream (`#9605`, `#10210`, `#9245`, `#9996`). "Another GUI" is no longer differentiation; **desktop integration + mount health** is.
3. **The VFS correctness pains are NOT fixed.** rclone 1.74–1.76 fixed instance leaks and hangs, yet silent-data-loss PRs were still opened 2026-07-06 (`#9574`) and 2026-11-30 (`#10505`), a slow listing can still block a whole mount (`#10352`, 2026-11-15), and FUSE requests can block suspend (`#10519`, 2026-12-02). A GUI cannot fix these bugs, but it can make them visible and triageable.
4. **Sleep/resume mount breakage is a new repeated sub-pain.** Forum thread "Doesn't work after resume system from sleep" (2025-12-15, 10 posts, 579 views; Dolphin becomes unkillable), rclone-manager `#5` (macOS, 2025-06-16), rclone `#10519` (2026-12-02). It sits between "stuck mount" and "lying state".
5. **Dolphin/Nautilus freeze with FUSE mounts is documented again in 2026.** "How to prevent KDE Dolphin from freezing when using rclone FUSE mounts" (forum 53829, 2026-05-22, 829 views) and "Extremely slow interface when mounted with OneDrive" (53838, 2026-05-23). File-manager integration pain is alive, not historical.
6. **Stack Overflow has gone quiet for rclone**: only 2 questions since 2025-01-01 (API). The forum and GitHub are the real signal now.

## What does not change

- The dominant, repeated pains remain: **VFS cache/disk out of control**, **unmount with pending uploads**, **stuck/unresponsive mount**, **state that lies**, **no real upload progress**. Every 2025–2026 primary source below is a new instance of one of these, not a new category.
- **Bisync** stays risky (`--resync` needed even with `--resilient`, forum 53674 2026-04-12; hub/dashboard projects 2026) but remains an anti-goal: no sync engine.
- **Android/SAF** remains a structural gap; rcloneDI's provider is still the differentiator and the per-file status UI is still `[NV]` (round-trip evidence only on device).
- **Bandwidth limiting** stays low-signal (only "Bwlimit option in config file?" forum 53143, 2025-12-12); spec 022 is enough.
- **Remote operations** are now easy to add through upstream RC, which makes their safety risk bigger, not smaller (`#8922`, `#8405`, `#10527`).

## Pain → spec mapping (013–023)

| Pain (baseline #) | 2025–2026 evidence | Spec 013–023 | Status |
|---|---|---|---|
| 1. VFS cache fills disk | forum 53318 (2026-01-20), 53478 (2026-02-28), `#7128`; Round-Sync `#356` (2025-08-16) | 013 shows real usage; 014 cache options | **partial** — display + config, no proactive guard/cleanup |
| 2. Unmount loses pending uploads | forum 52466 (2025-09-08), 52852 (2025-10-15) | 015 safe unmount | **covered** |
| 3. Mount stuck/hangs | forum 53549 (2026-03-20), 53161 (2025-12-15), 53829 (2026-05-22), `#10352`, `#10519` | 013 preflight only | **open** |
| 4. State lies | Monti thread 54504 (2026-11-15), `#9530`, `#9482`, Round-Sync `#407`/`#387` | 013 honest states; 017 reconcile at open | **partial** — no liveness proof |
| 5. Silent write loss | `#8485` (2025-04-03), `#10186` (2026-10-25), `#10231` (2026-11-01), `#9574`/`#10505` PRs, forum 54004 (2026-07-04) | 016 history keeps failed ids | **partial** — upstream bug, surface only |
| 6. Backlog uninspectable | `vfs/queue` now upstream; forum 52466 | 013 + 016 | **covered** |
| 7. No real progress | `#10445` (2026-11-24); forum 53151 "VFS Status Event streaming" (2025-12-13) | 016 | **covered** |
| 8. Mounts don't persist | forum 53738 (2026-05-02) | 017 | **covered** |
| 9. GUI ecosystem immature | rclone-ui/rclone-manager/Monti 2025–2026 | product | **changed context** |
| 10. Cryptic auth errors | Round-Sync `#405` (2026-06-20); `#9441` stale credentials (2026-05-17) | 018 form | **partial** |
| 11. Android/SAF invisible | Round-Sync `#356/#357/#407/#387`; forum 54300 (2026-10-02), 53070 (2025-11-30) | Android provider | **partial** — status UI `[NV]` |
| 12. File-manager integration | Dolphin freeze 53829, slow 53838 | broker/emblems | **partial** |
| 13. Cross-platform FUSE | `#9482` (Windows), 53161 (Linux resume) | out of scope | **n/a** |
| 14. Bisync risk | forum 53674, 54290 | anti-goal | **won't do** |
| 15. FUSE permissions | `#9176` (2026-02-13) | 014 | **partial** |

## Ranked top-5 NEW opportunities

Ranking by pain frequency × impact × absence in 013–023 ÷ effort. No weighted sum; each row justifies itself.

### 1. Mount liveness watchdog + hang triage (M)

- **Capability**: probe each mount out-of-band (timed `stat`/`readdir` of a sentinel path, `vfs/stats` with timeout, last successful op timestamp), classify `responsive / slow / hung / stale-after-resume`, show "mounted but not answering" distinctly from "mounted", and offer a safe restart (unmount → remount) or a forced-unmount confirmation.
- **Consumer**: per-mount panel + mount list badge.
- **Why**: the current 013 panel reads `vfs/stats`; a hung mount never answers it, and that is exactly the failure users report (Dolphin freeze, unkillable processes, resume from sleep). `#10352` shows one slow listing blocks the entire mount, `#10519` shows FUSE requests blocking suspend, and forum 53161 shows the file manager becoming unkillable. This is the highest-severity gap left.
- **Closes**: pains #3, #4, #12.

### 2. Cache disk-pressure guard with guided drain (S–M)

- **Capability**: per-mount free-space and cache-size trend from `vfs/stats.diskCache` + filesystem free space; warn at configurable thresholds (desktop event, see #3); offer real actions: run rclone's cache cleaner, `vfs/forget` cached paths, or remount with a smaller `--vfs-cache-max-size` / `--vfs-cache-min-free-space` (014 pre-filled). No fake evict: every action goes through rclone.
- **Consumer**: per-mount panel "cache" section.
- **Why**: still the most repeated pain in 2025–2026: 53318 (2026-01-20, cache ignores max-size), 53478 (2026-02-28, 700 GB upload on a 215 GB SSD), Round-Sync `#356` on Android 15. 013 shows the number; nobody acts on it.
- **Closes**: pain #1.

### 3. In-app event notifications with actions (S)

- **Capability**: a notification surface (while the app runs) for transfer failed, upload backlog growing, mount died/unresponsive, cache above threshold, and job finished; each with one action (retry, open transfer, unmount). Respects the anti-goal: no tray, no daemon when closed.
- **Consumer**: app shell + transfer/mount stores.
- **Why**: notifications are the missing feedback channel everywhere: Round-Sync `#357` (notification can't be dismissed when errors), rclone `#9996` (Telegram notifications closed as out of scope), forum 54283 (2026-09-28, opt-in notifications proposal), `#9245` (start minimised to tray). It is cheap and multiplies the value of 013/016.
- **Closes**: pains #5, #7 (feedback half) and the "I didn't know it failed" variant of #4.

### 4. Destructive-operation dry-run preview + backup default (S)

- **Capability**: for every delete/purge/sync-from-GUI (020) show a mandatory preview (what would be deleted, how many, size) and offer `--backup-dir`/trash for one release; never execute without the preview having been rendered. Reuse the job panel for the preview run.
- **Consumer**: remote browser / operations dialog.
- **Why**: upstream RC makes deletion one call away, and the 2025–2026 record shows users losing data to sync semantics: `#8405` (2025-02-19, excluded dirs deleted), `#8922` (2025-10-25, request to not delete without `--delete`), `#10527` (2026-12-03, destination dir deleted when source can't be listed), `#8485` (2025-04-03). A GUI that can delete must be safer than the CLI, not equally dangerous.
- **Closes**: pain #5 and the destructive half of #14.

### 5. Android: visible per-file upload state + failure notification/retry (M)

- **Capability**: surface the existing SAF state columns (`mdmv_state`/`mdmv_percentage`) in the picker/document UI where Android allows it, plus a progress notification for staged uploads and a retry/cancel action for failed ones.
- **Consumer**: `apps/android` SAF provider.
- **Why**: the baseline already records per-file status UI as `[NV]`, and Android users keep reporting invisible or lying transfer state: Round-Sync `#407` (2026-07-06, "nothing to do" despite transfers and permission errors), `#387` (2026-01-16, unreachable SMB no error), `#357` (2025-09-02), `#356` (2025-08-16); rclone forum 54300 (2026-10-02, mount via adb root corrupts files), 53070 (2025-11-30). This is the one surface where rcloneDI has no competitor at all.
- **Closes**: pains #11, #5.

**Honourable mentions**: sanitized diagnostics export (S, for the "cryptic errors" pain #10 and the forum ritual of asking for `rclone config redacted` + log); per-file cache-state emblems in Nautilus/Dolphin via a real RC API (`#8779`, 2025-08-27, open) (M); suspend/shutdown guard tied to logind (M, `#10519`, forum 52966).

## Sources (title + URL + date)

### rclone upstream
- rclone changelog (v1.70.0 2025-06-17 through v1.76.1 2026-12-09): https://github.com/rclone/rclone/blob/master/docs/content/changelog.md
- rclone releases list: https://github.com/rclone/rclone/releases
- `#10352` vfs: one slow directory listing blocks the whole mount — 2026-11-15 — https://github.com/rclone/rclone/issues/10352
- `#10519` mount: in-flight FUSE requests block system suspend on Linux — 2026-12-02 — https://github.com/rclone/rclone/issues/10519
- `#9441` mount: fs cache not invalidated after external config reload (stale credentials) — 2026-05-17 — https://github.com/rclone/rclone/issues/9441
- `#10445` Actual progress should be visible when uploading to mounted drive — 2026-11-24 — https://github.com/rclone/rclone/issues/10445
- `#8779` Expose per-file VFS cache status via RC API for file-manager integration — 2025-08-27 — https://github.com/rclone/rclone/issues/8779
- `#10186` second open after remote change silently loses writes, zero-filled data — 2026-10-25 — https://github.com/rclone/rclone/issues/10186
- `#10231` relist overlapping write-back upload reverts file, appends lost — 2026-11-01 — https://github.com/rclone/rclone/issues/10231
- `#9530` clean cached item discarded when remote unreachable → transient 0-byte read — 2026-06-17 — https://github.com/rclone/rclone/issues/9530
- `#9482` Windows mount auto-disconnects after idle — 2026-06-01 — https://github.com/rclone/rclone/issues/9482
- `#8646` Docker entrypoint to clean up stale mounts — 2025-06-28 — https://github.com/rclone/rclone/issues/8646
- `#8485` mount causes data loss (regression report) — 2025-04-03 — https://github.com/rclone/rclone/issues/8485
- `#9176` Option to apply file restrictions on mount upload — 2026-02-13 — https://github.com/rclone/rclone/issues/9176
- `#8853` Upload open files in mount mode (server use case) — 2025-09-25 — https://github.com/rclone/rclone/issues/8853
- `#8922` Don't delete files in `rclone sync` without `--delete`, like rsync — 2025-10-25 — https://github.com/rclone/rclone/issues/8922
- `#8405` Sync wants to delete excluded directories without `--delete-excluded` — 2025-02-19 — https://github.com/rclone/rclone/issues/8405
- `#10527` `--delete-during/before` deletes destination dir when source can't be listed — 2026-12-03 — https://github.com/rclone/rclone/issues/10527
- `#7128` Cache storage runs out of space when uploading large files — 2023-07-10 (still referenced in 2026) — https://github.com/rclone/rclone/issues/7128
- `#9574` vfs/vfscache: silent data loss on Windows cache rename over open handle (PR) — 2026-07-06 — https://github.com/rclone/rclone/pull/9574
- `#10505` vfs cache: data loss reading a file replaced by rename through stale handle (PR) — 2026-11-30 — https://github.com/rclone/rclone/pull/10505
- `#9996` Add opt-in Telegram notifications for copy — 2026-09-28 — https://github.com/rclone/rclone/issues/9996
- `#9245` Autostart rclone minimised to tray — 2026-03-09 — https://github.com/rclone/rclone/issues/9245
- `#10210` Make the GUI API URL persistent and allow normal login — 2026-10-29 — https://github.com/rclone/rclone/issues/10210
- `#9605` Accessing rclone GUI without clicking URL shows "URL is not configured" — 2026-07-13 — https://github.com/rclone/rclone/issues/9605

### forum.rclone.org (topic id in URL)
- Rclone cache not respecting `--vfs-cache-max-size` — 2026-01-20 — https://forum.rclone.org/t/rclone-cache-not-respecting-vfs-cache-max-size/53318
- WebDAV 700 GB upload hits 0 free disk on 215 GB SSD / 4 GB RAM — 2026-02-28 — https://forum.rclone.org/t/webdav-tgfs-upload-of-700gb-file-hits-0free-disk-space-on-215gb-ssd-4gb-ram-machine/53478
- Rclone mount getting stuck — 2026-03-20 — https://forum.rclone.org/t/rclone-mount-getting-stuck/53549
- Doesn't work after resume system from sleep (Dolphin crash, mount lost) — 2025-12-15 — https://forum.rclone.org/t/doesnt-work-after-resume-system-from-sleep/53161
- How to prevent KDE Dolphin from freezing with rclone FUSE mounts — 2026-05-22 — https://forum.rclone.org/t/how-to-prevent-kde-dolphin-from-freezing-when-using-rclone-fuse-mounts-google-drive-onedrive-etc/53829
- Extremely slow interface when mounted with OneDrive — 2026-05-23 — https://forum.rclone.org/t/extremely-slow-interface-when-mounted-with-onedrive/53838
- Unable to shutdown — 2025-11-08 — https://forum.rclone.org/t/unable-to-shutdown/52966
- How to mount Rclone persistently on Fedora (on boot) — 2026-05-02 — https://forum.rclone.org/t/how-to-mount-rclone-persistently-on-fedora-linux-on-boot/53738
- How to detect and handle failed uploads with VFS cache — 2025-09-08 — https://forum.rclone.org/t/how-to-detect-and-handle-failed-uploads-when-using-rclone-mount-with-vfs-cache/52466
- How to use the RCLONE Cache - or NOT? — 2025-08-04 — https://forum.rclone.org/t/how-to-use-the-rclone-cache-or-not/52156
- VFS cache safety question. Is data loss possible? — 2025-10-15 — https://forum.rclone.org/t/vfs-cache-safety-question-is-data-loss-possible/52852
- Proposal: opt-in Telegram notifications for rclone copy — 2026-09-28 — https://forum.rclone.org/t/proposal-opt-in-telegram-notifications-for-rclone-copy/54283
- Bwlimit option in config file? — 2025-12-12 — https://forum.rclone.org/t/bwlimit-option-in-config-file/53143
- Rclone VFS Status Event streaming — 2025-12-13 — https://forum.rclone.org/t/rclone-vfs-status-event-streaming/53151
- Windows vfscache silent loss on rename over open handle — 2026-07-04 — https://forum.rclone.org/t/windows-vfscache-failed-cache-rename-over-an-open-handle-returns-errc-0-success-silently-losing-atomic-temp-rename-saves/54004
- Monti — desktop GUI for rclone on Linux (MIT) — 2026-11-15 — https://forum.rclone.org/t/monti-a-desktop-gui-for-rclone-on-linux-mit/54504
- Experimental web-based GUI — 2026-12-20 — https://forum.rclone.org/t/experimental-web-based-gui/54651
- Bisync needs `--resync` even with `--resilient` — 2026-04-12 — https://forum.rclone.org/t/bisync-needs-resync-even-with-resilient/53674
- rclone mount on Android via adb root might cause file corruption — 2026-10-02 — https://forum.rclone.org/t/not-sure-rclone-mount-in-android-via-adb-root-might-cause-file-corrupt/54300
- Need to access mounted local drive on Android — 2025-11-30 — https://forum.rclone.org/t/need-to-access-my-mounted-local-drive-android/53070

### GUI / Android clients
- rclone-ui repository (created 2025-01-22, pushed 2026-12-17, 2 606 stars): https://github.com/rclone/rclone-ui
  - `#64` 2.7.12 not loading on Linux — 2025-10-28; `#131` "open" command list freezes — 2026-01-10; `#4` AppImage fails on KDE — 2025-02-19
- rclone-manager repository: https://github.com/Zarestia-Dev/rclone-manager
  - `#225` Sensible VFS mount defaults like established products — 2026-06-11; `#5` Mount invalid after macOS sleep — 2025-06-16; `#52` FUSE mount failure `fusermount exit 1` — 2025-12-01; `#354` Accessibility axe-core audit — 2026-11-19
- Round Sync (Android rclone GUI): https://github.com/newhinton/Round-Sync
  - `#356` VFS cache full not working on Android 15 — 2025-08-16; `#357` Sync notification can't be cancelled/dismissed on errors — 2025-09-02; `#407` Sync reports "nothing to do" despite transfers and permission errors, remote deletions skipped — 2026-07-06; `#387` Unreachable SMB share gives no error — 2026-01-16; `#405` Cannot create any remote — 2026-06-20

### Other
- Stack Overflow API, tag `rclone`, 2025-01-01 → 2026-12-23: 2 questions only (https://api.stackexchange.com/2.3/questions?tagged=rclone&site=stackoverflow)
- PT snippets (web search, dates `[NV]`): "RClone Google Drive não monta - Windows" https://www.reddit.com/r/rclone/comments/1iq1x0e/ ; "Perguntas sobre a configuração do RClone para o Google Drive (novo no Linux)" https://www.reddit.com/r/rclone/comments/1r4ppa6/ ; "Montagem do rclone na inicialização" https://www.reddit.com/r/rclone/comments/vqbjv1/

## Confidence

- **High**: that pains #1/#2/#3/#4/#5 remain the dominant set in EN sources; that upstream now provides the RC primitives; that the GUI ecosystem grew.
- **Medium**: severity ranking between watchdog and cache guard; Android status UI feasibility (device-dependent, `[NV]`).
- **Low**: non-EN signal (PT snippets only; DE/ES/FR/JA/ZH none), Reddit this run.
- **Not claimed**: any measurement of how many users hit each pain; no telemetry, no local DB, no backend.
