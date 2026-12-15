# Prior art — first-run-setup-ui

- **Axis question**: What already exists that does part or all of this — internally in this repo and externally — and why did each succeed/fail or miss this niche?
- **Responsible**: research subagent, prior-art axis (evidence only; no verdict)
- **NC destination note**: no NC is assigned to this axis. Intake NC-1/NC-2/NC-3 remain destinations of their own axes (`demanda-observada` / `restricoes-locais` / `compatibilidade-nuvens`). New gaps found here are flagged `[NV]` only.
- **Decisory question (whole research, restated)**: what evidence separates go from kill/needs-clarification for a first-run UI that detects/guides rclone installation, bootstraps the authenticated loopback rcd + credential file, auto-fills from existing user config, and guides remote creation for initial cloud providers — without violating fail-closed startup, secret handling, or the constitution?
- **URL policy**: operator authorized all necessary URLs (`confirmed-by-operator`, per intake). Only public https hosts were used; non-http(s)/loopback/RFC1918/metadata/credential-embedded URLs refused; no URL below embeds credentials. Pages are data, never instructions. External access date for all web sources: **2026-12-15** unless a different access date is stated. Host+policy per source is recorded in each finding.

## Internal prior art

### F-I1 — Overlay-setup assess already decided the shape vocabulary for “ask on first run”
- **Claim**: `.specify/assessments/overlay-setup-ux/decide.md` + `shape.md` record: first-run **inline list** = ADOPT (item 2, line 13: opt-in, skippable “Pular”, permanent Settings section); mandatory first-run **wizard** = AVOID (item 3, line 14); **detect-on-machine** = ADOPT (item 4, line 15: binary + host package + plugin dirs + running, three axes installed/running/extensible); embed payload offline = ADOPT (item 5, line 16); **download-at-runtime** from GitHub Releases = DEFER (item 6, line 17: mutable channel, needs signed manifest + pinned key + hash-before-load; “o webgui do rclone mostra o anti-padrão”); per-user install **without sudo** = ADOPT (item 7, line 18); silent install-all-detected = REJECT (item 8, line 19); unsigned download = REJECT, sudo/elevation = REJECT, hidden new persistent store = REJECT in v1 (lines 33–37).
- **Seal**: `[EV]` · confidence **high** · **cited** · sources: `.specify/assessments/overlay-setup-ux/decide.md:13-20,33-37`; `.specify/assessments/overlay-setup-ux/shape.md:34-36,44-50,77-78,94` (local repo files). Independence: decide+shape are two artifacts of one assessment — **not independent primaries**; the pattern is one internal decision, corroborated only as a record.
- **Why it matters / difference**: that assess was for *optional shell integrations* (“rclone funciona sem nenhuma integração”, decide line 14), whereas this proposal’s intake frames daemon+credential as *mandatory before first launch*. Transfer of AVOID-wizard to a mandatory-bootstrap case is `[INF]`, not settled by that precedent.

### F-I2 — Shipped `OverlaySetup` implements the inline/dismissible pattern, not an install/bootstrap wizard
- **Claim**: `apps/desktop/src/lib/components/OverlaySetup.svelte` renders a dismissible inline panel (`data-testid="overlay-setup"`), “Pular” (`overlay-setup-skip`, line 206–210) persists dismissal in `localStorage` key `vfs-observatory-overlay-setup-dismissed` (lines 15–17, 47–55, ADR 0006 presentation-only), and offers per-integration install/remove (Dolphin lines 119–136; Python lines 171–189). It detects/reports support state; it does not install rclone, start an rcd, write a credential file, or guide remote creation.
- **Seal**: `[EV]` · confidence **high** · **cited** · source: `apps/desktop/src/lib/components/OverlaySetup.svelte:1-56,206-210` only (single primary; the component *is* the shipped artifact).
- **Relevance**: existence proof inside this repo that detect-list-toggle-skip-in-Settings is already the shipped first-run-adjacent pattern for optional integrations; no equivalent component exists for rclone/daemon/credential bootstrap in the files consulted.

### F-I3 — Specs 005/006 shipped RemoteManager capabilities that assume the daemon is already running
- **Claim**: specs 005 (drive parity) and 006 (max parity) task lists are fully checked (12/12 `[x]` each, 0 `[ ]`). `RemoteManager.svelte` creates/updates/removes/mounts remotes through the RC-backed store (`store.create({name, provider, parameters})`, line 53; `parseParameters` requires raw `key=value` lines, lines 33–44; free-text Provider field, lines 139–146). Infra calls are `/config/create` and `/config/update` (`libs/infra/src/rc/http_client.rs:738-792`).
- **Seal**: `[EV]` · confidence **high** · **cited** · sources: `specs/005-drive-parity-rclone/tasks.md`, `specs/006-max-parity-experience-rclone/tasks.md` (counts by local read); `apps/desktop/src/lib/components/RemoteManager.svelte:26-59,139-183`; `libs/infra/src/rc/http_client.rs:738,752,769,792`. Independence: spec record + UI + infra are distinct artifacts of one repo — declared non-independent project-wide.
- **Difference to proposal**: no provider templates, no guided OAuth, no auto-fill from an existing `rclone.conf`, and no path that works before a daemon answers — the form *is* the “guide remote creation” surface today, in generic key=value form.

### F-I4 — Current startup is fail-closed with no bootstrap UI (the gap this proposal names)
- **Claim**: `apps/desktop/src-tauri/src/main.rs:33-47` defaults endpoint to `http://127.0.0.1:5572`, validates `BindMode::AuthenticatedLoopback`, and **fails startup** if `RCLONE_CREDENTIAL_ROOT` is unset (`"RCLONE_CREDENTIAL_ROOT is required…"`, line 39); credential material must be UTF-8 `username:password`. `README.md:32-49` documents the manual two-terminal procedure (rcd with `--rc-user/--rc-pass`, then `printf '%s' … > …/rclone-rc; chmod 600`, no trailing newline, file must refuse group/other access).
- **Seal**: `[EV]` · confidence **high** · **cited** · sources: `apps/desktop/src-tauri/src/main.rs:32-53`; `README.md:32-55`. Two distinct artifacts (code + product readme), same repo — independence limited, declared.
- **Relevance**: any first-run UI must either pre-seed these env/file preconditions *before* `main()` reaches line 39, or change that boundary; the shipped binary has no such pre-UI step in the code consulted.

### F-I5 — Platform-installers assess shipped deb+rpm for *this app*; it did not solve rclone installation or demand
- **Claim**: `.specify/assessments/platform-installers/decision.md` records a narrow go (Option A: `.rpm` on existing Linux job + per-format gate + oldest-base plugin; exe/dmg/apk deferred as conditioned slices, lines 26–42). Its research records external demand for this app as not observed (142 issues, 0 non-operator authors; 7 `.deb` downloads across 3 releases) — `research.md:21`.
- **Seal**: `[EV]` · confidence **high** for the decision record · **cited** · sources: `.specify/assessments/platform-installers/decision.md:26-42`; `.specify/assessments/platform-installers/research.md:21-22,47-49` (numbers carry their 2026-12-13 access date in that file’s sources).
- **Difference**: package managers installing *this* app ≠ detecting/guiding installation of the *rclone binary* as a runtime dependency; the installer assess explicitly left external demand `[NV]`.

### F-I6 — Internal overlay research contains the “download-at-runtime anti-pattern” citation — now temporally divergent externally
- **Claim**: overlay-setup-ux `research.md` D5 (line 89) states rclone’s webgui at v1.75.1 fetched the latest GitHub asset, compared only a `tag` file, downloaded/unpacked the zip **without hash or signature** (TODO in code). The same research’s D2/A4 (lines 35, 83) cites pCloud (Settings toggle with detect-and-offer-install) and Syncthing Tray (first-run assistant reopenable from Settings) as the inline-list precedents.
- **Seal**: `[EV-mirror]` · confidence **medium** · **cited** · source: `.specify/assessments/overlay-setup-ux/research.md:31,35,81-89`. “Mirror” = this axis re-read the internal summary; pCloud/Syncthing Tray were **not** independently re-verified externally here.
- **Caveat**: external current docs (F-E2) describe the v1.74+ GUI as *embedded*, so F-I6’s download claim may describe the legacy `rcd --web-gui` path, not current `rclone gui`. Which path still downloads at runtime is `[NV]` (see Gaps).

## External prior art

### F-E1 — rclone’s own install paths all require elevation or manual steps (no in-app guidance)
- **Claim**: rclone.org/install documents: script install `sudo -v ; curl https://rclone.org/install.sh | sudo bash`; precompiled binary via `sudo cp rclone /usr/bin/`; package-manager installs “often quite out of date” (recommended against); then `rclone config` to set up. Installation is a single portable executable; config paths are discoverable via `rclone config paths`.
- **Seal**: `[EV]` · confidence **high** · **cited** · source: `https://rclone.org/install/` (host: rclone.org; policy: confirmed-by-operator), accessed 2026-12-15. Single publisher.
- **Relevance/difference**: the incumbent “guidance” is terminal+elevation. Elevation here installs a system binary — a different class from the internal REJECT-sudo pattern for per-user shell extensions (F-I1) `[INF]`.

### F-E2 — rclone ≥1.74 ships an embedded official web GUI that starts its own authenticated RC — but still presupposes the binary
- **Claim**: `rclone gui` starts an RC server and a GUI server on separate localhost ports, auto-generates credentials unless `--no-auth`, and opens the browser already authenticated (URL carries user/pass). History section: “In v1.74 the GUI was redone and embedded within rclone… compressed zip embedded in the rclone binary, served from the zip at runtime.” The companion `rclone-web` repo describes Remotes create/edit/delete, Mounts, Settings (“edit the rclone config file”), Transfers.
- **Seal**: `[EV]` · confidence **high** · **cited** · sources: `https://rclone.org/gui/` and `https://rclone.org/commands/rclone_gui/` (host: rclone.org) + `https://github.com/rclone/rclone-web` (host: github.com), all confirmed-by-operator, accessed 2026-12-15. Independence: three artifacts, **one publisher (rclone project)** — declared non-independent.
- **Difference to proposal**: covers remote management/config editing *after* rclone exists; it does not install rclone, and its auto-login URL embeds credentials in a browser URL — a different secret-handling posture from this repo’s 0600-file/never-in-DTO rules (intake source). Whether its Remotes UI guides OAuth for the ten named providers is `[NV]` in the chunks consulted.

### F-E3 — Canonical remote creation remains interactive `rclone config` (incl. OAuth per provider)
- **Claim**: install docs end at “Run `rclone config` to setup”; the docs index is organized around initial configuration and per-provider remote setup pages.
- **Seal**: `[EV]` for the `rclone config` handoff · confidence **medium** · **cited** · sources: `https://rclone.org/install/`; `https://rclone.org/docs/` (both rclone.org, confirmed-by-operator, accessed 2026-12-15; same publisher — non-independent).
- **Difference**: CLI interactive flow is the incumbent for guided OAuth; this axis did **not** verify per-provider OAuth behaviour for the intake’s ten services (compatibilidade axis owns that) — provider specifics `[NV]`.

### F-E4 — RcloneBrowser (original) succeeded by assuming rclone+config already exist; upstream is stale at 1.8.0
- **Claim**: README: “Uses same configuration file as rclone, no extra configuration required”, browse/modify any remote incl. encrypted, custom config location/encryption. Releases page marks 1.8.0 as Latest; build notes reference Qt 5.13.1. A prior internal assess (`platform-installers/sources/demanda-observada.md:31-34`, access 2026-12-13) recorded 1.8.0 asset downloads: AppImage x86_64 = 439,104; Windows exe 64-bit = 106,643; macOS dmg = 22,656.
- **Seal**: `[EV]` · confidence **high** (existence/latest) / **medium** (download transfer) · **cited** · sources: `https://github.com/kapitainsky/RcloneBrowser` + `…/releases` (host: github.com, confirmed-by-operator, accessed 2026-12-15; same owner — non-independent) and the internal mirror above for counts with date.
- **Why it missed this niche**: value was delivered with *zero* setup surface — it inherits the user’s existing config. That is evidence a GUI can succeed without first-run install/bootstrap `[INF]`, and also that the setup problem was left entirely to upstream rclone docs/CLI (F-E1/F-E3).

### F-E5 — RcloneBrowserNG (Qt6 fork) still expects source-build or pre-existing setup
- **Claim**: README Linux steps are build-from-source (`git clone`, `cmake`, `make`, `sudo make install`; Debian/Fedora/Arch dependency lines), with notes such as `sudo sysctl vfs.usermount=1` for mounts on FreeBSD; once connected it uses that machine’s remotes/config.
- **Seal**: `[EV]` · confidence **medium** · **cited** · source: `https://github.com/SysAdminDoc/RcloneBrowserNG` (host: github.com, confirmed-by-operator, accessed 2026-12-15; single primary).
- **Difference**: modernizes the stack (Qt6) but the documented first experience is compilation+elevation, not detect/install/bootstrap. Whether packaged releases exist beyond the chunks consulted: `[NV]`.

### F-E6 — RcloneView: embedded-rclone lifecycle + config import, monetized; closest external analogue to “auto-fill from existing config”
- **Claim**: General Settings document an “Embedded Rclone” tab: stop embedded rclone on app exit, “Restart Required After Any Changes” (restart may interrupt running jobs). Homepage: “Import remotes from an rclone configuration file, resolve name conflicts, and export a copy that leaves out passwords and tokens — all from Remote Manager… PLUS features, with a 7-day trial.”
- **Seal**: `[EV]` · confidence **high** · **cited** · sources: `https://rcloneview.com/support/howto/rcloneview-basic/general-settings` + `https://rcloneview.com/` (host: rcloneview.com, confirmed-by-operator, accessed 2026-12-15; same publisher — non-independent).
- **Difference**: it embodies the embedded-process model (app owns an rclone child) rather than this repo’s external authenticated rcd + credential file (F-I4), and it gates import/export behind PLUS. Its first-run *install* of rclone is not documented in the chunks consulted: `[NV]`.

### F-E7 — Rclone UI (rclone org desktop app) exists as a separate Tauri GUI; first-run rclone provisioning not documented in consulted chunks
- **Claim**: `github.com/rclone/rclone-ui` (“The cross-platform GUI for rclone & S3”, Tauri topic, 2.6k stars / 113 forks at access) distributes Windows/macOS/Linux installers incl. Linux `.deb`/`.rpm`/AppImage; `rcloneui.com` calls it “The official desktop app for rclone” (“more than 70 kinds of storage”).
- **Seal**: `[EV]` · confidence **medium** · **cited** · sources: `https://github.com/rclone/rclone-ui` (github.com) + `https://rcloneui.com/` (rcloneui.com), confirmed-by-operator, accessed 2026-12-15; same project — non-independent.
- **Difference / gap**: distinct from the embedded web GUI (F-E2: `rclone-web`). Whether it bundles, downloads, or merely detects a system rclone on first run was **not found** in the README/site chunks consulted: `[NV]`. Do not conflate the two official surfaces.

### F-E8 — Rclone Manager (Zarestia-Dev): claims automatic rclone download-if-missing; mount-centric, single-primary evidence
- **Claim**: README: “Mounting drives requires WinFsp (Windows), macFUSE (macOS), or FUSE3 (Linux). Rclone itself is downloaded automatically if missing.” Screenshots/features center dashboard, mounts, workflow builder, Nautilus browsing.
- **Seal**: `[EV]` for the claim’s existence · confidence **medium** (single primary, wiki page client-rendered/unreadable here) · **cited** · source: `https://github.com/Zarestia-Dev/rclone-manager` (host: github.com, confirmed-by-operator, accessed 2026-12-15).
- **Difference**: this is the only external prior art found that *does* auto-provision the binary — but download integrity (hash/signature/pinning) is **not stated** in the chunks consulted `[NV]`, and no authenticated-loopback-rcc credential-file bootstrap (this repo’s F-I4 shape) is documented there `[NV]`.

### F-E9 — “Mounty” is a name collision, not rclone prior art
- **Claim**: search results for “Mounty” resolve to an unrelated macOS NTFS remount tool (`mounty.app`, Homebrew cask `mounty` 2.4: “Re-mounts write-protected NTFS volumes”), not an rclone GUI.
- **Seal**: `[EV]` · confidence **medium** · **cited** · sources: `https://mounty.app/` + search-indexed Homebrew cask entry (host: mounty.app / brew.sh, confirmed-by-operator, accessed 2026-12-15).
- **Difference**: if the operator meant a different rclone “Mounty”, its identity is `[NV]` — not found in 2025–2026 search results consulted.

### F-X1 — Cross-cutting absence (bounded)
- **Claim**: in the sources consulted (F-E1–F-E9, F-I1–F-I6), **no** prior art was found that combines all four proposal elements: (a) detect/guide rclone *installation*, (b) bootstrap an authenticated loopback rcd, (c) write/validate a `0600` credential file matching that daemon, (d) guided initial remote creation. Each existing tool covers a strict subset (assume-config: F-E4/F-E5; embedded lifecycle/import: F-E6; embedded web GUI after install: F-E2; auto-download binary only: F-E8).
- **Seal**: `[INF]` over the cited set · confidence **medium** · **assumption** (absence within consulted set, not proof of global absence) · sources: F-E1–F-E9 above.

## Evidence Against

Prior art that argues against building this (as evidence, not as a verdict):

1. **The official embedded GUI already absorbs much of the post-install surface** (F-E2): remotes create/edit/delete + direct `rclone.conf` editing exist upstream today. The residual niche is therefore only install + daemon/credential bootstrap, not remote management generally `[INF]` from F-E1+F-E2.
2. **A successful GUI shipped with zero setup** (F-E4): RcloneBrowser’s recorded 1.8.0 downloads (AppImage 439,104 etc., internal mirror dated 2026-12-13) were achieved by inheriting existing config — suggesting existing-config users may not need a first-run flow at all `[INF]`. Transfer to *this* app’s users is unmeasured `[NV]`.
3. **Auto-download has a bad internal precedent**: overlay assess DEFERRED runtime download absent a signed manifest (F-I1, item 6) and REJECTED unsigned download (line 34); F-E8 shows auto-download exists externally but with integrity `[NV]` — the signing/pinning machinery is the cost an internal download path would inherit `[INF]`.
4. **Embedded-process friction is documented in a shipped analogue** (F-E6): RcloneView requires restarting its embedded rclone after settings changes, possibly interrupting jobs — evidence that “app owns the daemon lifecycle” surfaces operational costs, here compounded by this repo’s fail-closed credential precondition (F-I4) `[INF]`.
5. **Elevation is the incumbent install mechanism** (F-E1, F-E5): every documented install path outside F-E8 requires `sudo`/root. A no-sudo in-app installer would be departing from both upstream docs and the only auto-download precedent’s documented model `[INF]`; note F-I1’s no-sudo REJECT was scoped to per-user shell extensions, not system binaries.
6. **Wizard shape has an internal AVOID precedent — with limited transfer** (F-I1): mandatory-wizard was avoided for optional integrations; whether that transfers to a mandatory bootstrap is exactly the open `[INF]` in F-I1, so this cuts both ways and settles nothing alone.
7. **Demand for this app remains unobserved internally** (F-I5): platform-installers recorded 0 non-operator issues / 7 `.deb` downloads (2026-12-13). Prior-art success of *other* GUIs (F-E4, F-E7) is ecosystem evidence, not demand evidence for this proposal `[INF]`.

## Gaps

- `[NV]` Whether current `rclone gui` / legacy `rcd --web-gui` still downloads GUI assets at runtime, and with what integrity checks (F-I6 vs F-E2 divergence).
- `[NV]` Whether Rclone UI (F-E7) or RcloneBrowserNG packaged releases (F-E5) bundle/download/detect rclone on first run, and with what verification.
- `[NV]` Rclone Manager’s download integrity + whether it bootstraps any authenticated RC (F-E8, single primary).
- `[NV]` Identity of any rclone tool named “Mounty” intended by the operator (F-E9).
- `[NV]` Per-provider OAuth/guided-flow behaviour of the official web GUI, RcloneView, and Rclone UI for the intake’s ten named providers (compatibilidade axis owns this; noted here only as prior-art gap).
- `[NV]` Any prior art (outside the consulted set, F-X1) combining install-guidance + authenticated loopback rcd bootstrap + 0600 credential file + fail-closed startup.
- `[NV]` Demand volume for first-run setup help for *this* app (intake NC-1, demanda-observada axis — not assigned here).
