# Prior art — platform installers (Tauri v2 multi-format release)

- **Slug / axis**: `platform-installers` / prior-art (evidence only; no verdict)
- **Access date for all web sources**: 2026-12-13
- **Seals**: `[EV]` primary source accessed directly · `[EV-mirror]` primary repo content accessed via raw rendering (declared) · `[INF]` inference bridging cited primaries · `[NV]` not verified in this axis

## Axis question

What is the established prior art for a Tauri v2 app shipping ONE release with deb+rpm
(+AppImage), Windows NSIS/MSI `.exe`, macOS universal `.dmg`, and Android `.apk`?
Which bundler targets exist, what does "universal" mean per platform in Tauri, and
how do comparable projects structure the CI matrix and asset gating?

## Findings

### F1 — Bundler target set (`bundle > targets`)

- **Claim**: The Tauri v2 config reference defines `bundle > targets` as
  `["deb", "rpm", "appimage", "pacman", "nsis", "msi", "app", "dmg"]` or `"all"`,
  with default `"all"`. Individual format guides exist for each of deb, rpm,
  AppImage, NSIS/MSI (Windows Installer), `.app`, and `.dmg`.
  - `[EV]` "Configuration" (Tauri v2 reference), https://v2.tauri.app/reference/config/ — `targets` field text accessed 2026-12-13. Confidence: **high**.
  - `[EV]` "Debian" https://v2.tauri.app/distribute/debian/ · "RPM" https://v2.tauri.app/distribute/rpm/ · "AppImage" https://v2.tauri.app/distribute/appimage/ · "DMG" https://v2.tauri.app/distribute/dmg/ · "macOS Application Bundle" https://v2.tauri.app/distribute/macos-application-bundle/ · "Windows Installer" https://v2.tauri.app/distribute/windows-installer/ — each guide accessed 2026-12-13. Confidence: **high**.
  - Note: all Tauri items share one publisher (tauri-apps); independence here is across distinct official artifacts (config reference vs. per-format guides), declared openly.
- **Claim**: Producing a format is tied to the host OS in the guides: DMG/App Bundle
  via `tauri build --bundles dmg` / `--bundles app` "in a Mac computer"; MSI only
  creatable on Windows (WiX); deb/rpm/AppImage guides are Linux-host guides.
  - `[EV]` "DMG" https://v2.tauri.app/distribute/dmg/ and "Windows Installer" https://v2.tauri.app/distribute/windows-installer/, accessed 2026-12-13. Confidence: **high**.

### F2 — Windows: NSIS `.exe` vs MSI `.msi` are alternatives, not one "exe"

- **Claim**: Tauri Windows apps are distributed either as `.msi` via WiX Toolset v3
  or as `-setup.exe` via NSIS; `.msi` can only be created on Windows because WiX
  only runs on Windows; MSI builds additionally require the VBSCRIPT optional
  feature (failure mode named: `light.exe`). NSIS cross-compilation from Linux/macOS
  exists but the guide frames compiling on Windows directly as the normal path and
  cross-compilation as last resort, with external signing tooling noted.
  - `[EV]` "Windows Installer" (Tauri v2), https://v2.tauri.app/distribute/windows-installer/, accessed 2026-12-13. Confidence: **high**.
  - `[EV]` "Configuration" (Tauri v2 reference), https://v2.tauri.app/reference/config/ — `nsis` and `msi` listed as distinct targets. Confidence: **high**.
- **Inference bridge** `[INF]`: a single Linux job therefore does not, in the
  documented prior art, yield the Windows installer; Windows artifacts come from a
  Windows-host build step. Confidence: **medium** (derived from the two primaries above).

### F3 — macOS: DMG wraps the App Bundle; "universal" is a build-target mode

- **Claim**: The `.dmg` format wraps the macOS App Bundle (`.app` directory with
  `Contents/Info.plist`, executable, resources, icon) and is described as the most
  common outside-App-Store installation method. `--bundles dmg` creates it; the
  `.app` bundle itself is the separate `app` target.
  - `[EV]` "DMG" https://v2.tauri.app/distribute/dmg/ and "macOS Application Bundle" https://v2.tauri.app/distribute/macos-application-bundle/, accessed 2026-12-13. Confidence: **high**.
- **Claim**: In Tauri, `universal-apple-darwin` is a `--target` value for "an
  universal macOS application", and compiling it requires **both**
  `aarch64-apple-darwin` and `x86_64-apple-darwin` Rust targets to be installed.
  - `[EV]` "CLI" reference (Tauri v2), https://v2.tauri.app/reference/cli/ — `tauri build --target` text accessed 2026-12-13. Confidence: **high**.
  - `[EV]` "Apple Darwin" platform-support (Rust compiler docs), https://doc.rust-lang.org/nightly/rustc/platform-support/apple-darwin.html — lists `aarch64-apple-darwin` and `x86_64-apple-darwin` as separate targets; the string `universal-apple-darwin` does not appear (count 0 on the accessed page, nightly URL). Confidence: **medium** (absence claim is page-scoped).
- **Claim**: The official Tauri GitHub-pipeline example does **not** use the
  universal target: it creates two `macos-latest` matrix entries,
  `--target aarch64-apple-darwin` and `--target x86_64-apple-darwin`, and installs
  both targets only on macOS runners. (`universal` occurs 0 times in that page's
  main text, accessed 2026-12-13.)
  - `[EV]` "GitHub" pipeline guide (Tauri v2), https://v2.tauri.app/distribute/pipelines/github/, accessed 2026-12-13. Confidence: **high**.

### F4 — Linux: deb + rpm + AppImage from one Linux build, with a build-base constraint

- **Claim**: On a Linux host, one build can target deb, rpm, and AppImage together
  (all are in the `targets` enum / `"all"` default, F1). The guides state the
  generated Debian package declares `libwebkit2gtk-4.1-0` and `libgtk-3-0`
  (plus `libappindicator3-1` with system tray).
  - `[EV]` "Configuration" https://v2.tauri.app/reference/config/ + "Debian" https://v2.tauri.app/distribute/debian/, accessed 2026-12-13. Confidence: **high**.
- **Claim**: The Debian, RPM, and AppImage guides carry the same "Limitations"
  text: core libraries such as glibc break compatibility with older systems, so the
  app must be built using the oldest base system intended to be supported that
  still provides WebKitGTK 4.1 packages (named baselines: Ubuntu 22.04, Debian 12);
  building on a newer base can raise the minimum glibc (example error:
  `GLIBC_2.33 not found`). The RPM guide recommends a Docker container or GitHub
  Actions for Linux builds.
  - `[EV]` "Debian" https://v2.tauri.app/distribute/debian/ · "RPM" https://v2.tauri.app/distribute/rpm/ · "AppImage" https://v2.tauri.app/distribute/appimage/, accessed 2026-12-13. Confidence: **high**.
- **Claim**: AppImage is positioned as the distro-agnostic portable option: it
  bundles all dependencies/files, needs no install, and is larger (guide contrast:
  2–6 MB range growing to 70+ MB).
  - `[EV]` "AppImage" (Tauri v2), https://v2.tauri.app/distribute/appimage/, accessed 2026-12-13. Confidence: **high**.

### F5 — "Universal" per platform (Tauri usage)

- **macOS**: `universal-apple-darwin` = one build against both
  `aarch64-apple-darwin` and `x86_64-apple-darwin` installed targets (F3). `[EV]` Tauri CLI reference + Rust platform-support page, accessed 2026-12-13. Confidence: **high** for the requirement statement; **medium** for the page-absence corollary.
- **Linux**: no universal target appears in the Tauri docs accessed; arch variants
  are separate builds — the pipeline example carries separate `ubuntu-22.04` and
  `ubuntu-22.04-arm` matrix entries (the latter noted "Only available in public
  repos"). AppImage's "universal" character in the guide is about not relying on
  system packages, not about multi-arch packaging.
  - `[EV]` "GitHub" pipeline guide https://v2.tauri.app/distribute/pipelines/github/ + "AppImage" https://v2.tauri.app/distribute/appimage/, accessed 2026-12-13. Confidence: **high**.
- **Windows**: no universal/target-merge concept appears; NSIS vs MSI are alternate
  installer technologies for the Windows build, and MSI is Windows-host-only (F2). `[EV]` "Windows Installer" guide, accessed 2026-12-13. Confidence: **high**.
- **Android**: `tauri android build` "generate APKs and AABs", with `--apk` /
  `--aab` flags, `--split-per-abi` ("split the APKs and AABs per ABIs"), and target
  values `aarch64, armv7, i686, x86_64`. In Android's own terminology a
  **universal APK** "contains code and resources for all ABIs in a single APK",
  generated when `universalApk`/`isUniversalApk` is true (default false), as an
  alternative to per-ABI split APKs.
  - `[EV]` "CLI" reference (Tauri v2), https://v2.tauri.app/reference/cli/, accessed 2026-12-13. Confidence: **high**.
  - `[EV]` "Build multiple APKs" (Android Developers), https://developer.android.com/build/configure-apk-splits, accessed 2026-12-13. Confidence: **high**.
  - `[INF]` Mapping Tauri's `--split-per-abi` onto the per-ABI-split side of that
    Android definition bridges the two primaries; Tauri's docs accessed do not use
    the phrase "universal APK". Confidence: **medium**.
- **Claim**: The Google Play path is AAB-based (`tauri android build -- --aab`),
  derives `versionCode` from `tauri.conf.json > version`, and lists a Play Console
  developer account plus code signing as requirements; Tauri uses an Android Studio
  project under the hood.
  - `[EV]` "Google Play" (Tauri v2), https://v2.tauri.app/distribute/google-play/, accessed 2026-12-13. Confidence: **high**.

### F6 — CI matrix prior art (official Tauri example + tauri-action)

- **Claim**: The documented Tauri release workflow is a single job with
  `strategy: fail-fast: false` and a `matrix.include` list of
  `{platform, args}` entries — `macos-latest` ×2 (aarch64/x86_64 targets),
  `ubuntu-22.04`, `ubuntu-22.04-arm`, `windows-latest` — with
  `runs-on: ${{ matrix.platform }}`, Linux-only dependency steps guarded by
  `if: matrix.platform == ...`, and macOS Rust targets installed conditionally.
  The same page describes the steps as building/releasing for "Windows x64, Linux
  x64, Linux Arm64, macOS x64 and macOS Arm64".
  - `[EV]` "GitHub" pipeline guide (Tauri v2), https://v2.tauri.app/distribute/pipelines/github/, accessed 2026-12-13. Confidence: **high**.
  - `[EV-mirror]` "Tauri GitHub Action" README, `dev` branch, accessed via raw rendering https://raw.githubusercontent.com/tauri-apps/tauri-action/dev/README.md (canonical repo page: https://github.com/tauri-apps/tauri-action/blob/dev/README.md; the `main`-branch README URL returned 404 when probed 2026-12-13). Declared mirror: raw.githubusercontent rendering of the primary repo file. Same matrix shape (`macos-latest` aarch64 + x86_64, `ubuntu-22.04`, `windows-latest`), `fail-fast: false` lines 29–42 of the accessed file. Confidence: **high** for content; publisher is again tauri-apps (declared).
- **Claim**: tauri-action's documented usages include uploading artifacts to an
  existing release and creating a new release with the artifacts; inputs include
  `releaseId`, `tagName`, `releaseName`, `releaseDraft`, `prerelease` — i.e. the
  per-matrix-job action uploads that job's bundles into one shared release.
  - `[EV-mirror]` tauri-action README (`dev`, raw rendering as above), accessed 2026-12-13. Confidence: **high** for the input/usage text.

### F7 — GitHub Actions matrix & gating mechanics (independent primary: GitHub)

- **Claim**: A matrix strategy "lets you use variables in a single job definition
  to automatically create multiple job runs that are based on the combinations of
  the variables"; `jobs.<job_id>.strategy.matrix` defines variables with value
  arrays, and a job runs for each combination.
  - `[EV]` "Running variations of jobs in a workflow" (GitHub Docs), https://docs.github.com/en/actions/using-jobs/using-a-matrix-for-your-jobs (probed 2026-12-13; effective URL redirects to https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/run-job-variations), accessed 2026-12-13. Confidence: **high**.
- **Claim**: `strategy.fail-fast` defaults to `true`: if set true (or evaluating
  true), GitHub cancels all in-progress and queued jobs in the matrix when any job
  fails; `continue-on-error` is the per-job counterpoint.
  - `[EV]` "Workflow syntax for GitHub Actions" (GitHub Docs), https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax, accessed 2026-12-13. Confidence: **high**.
- **Claim**: GitHub's own worked example for artifact-producing matrices is a
  three-job chain: a `define-matrix` job emits a JSON output (`$GITHUB_OUTPUT`),
  a `produce-artifacts` job (`needs: define-matrix`) runs per matrix value and
  uploads with `actions/upload-artifact@v4`, and a `consume-artifacts` job
  (`needs:` both) re-expands the same matrix via
  `fromJSON(needs.define-matrix.outputs.colors)` and downloads with
  `actions/download-artifact@v5` — the documented shape for "produce per-variant
  assets, then gate/consume them in a downstream job".
  - `[EV]` "Running variations of jobs in a workflow" (GitHub Docs), URL as above, accessed 2026-12-13. Confidence: **high**.
- **Claim**: Standard GitHub-hosted runners in public repositories remain free and
  do not draw on included compute usage; larger runners are billed for public
  repositories.
  - `[EV]` "GitHub Actions billing" (GitHub Docs), https://docs.github.com/en/billing/concepts/product-billing/github-actions, accessed 2026-12-13. Confidence: **high**.

### F8 — Local baseline (same-day file read, not external prior art)

- **Claim**: This repo's `.github/workflows/release.yml` currently declares a
  single job with `runs-on: ubuntu-latest` (line 14; file is 166 lines) and an
  asset-presence gate is referenced in its comments (line 33). Intake asserted the
  gate currently keys on the `.deb`; that specific assertion was not re-verified
  line-by-line in this axis.
  - `[EV]` local file read, 2026-12-13. Confidence: **high** for `runs-on`/structure lines cited; `[NV]` for the `.deb`-keyed gate detail beyond the comment line.

## Evidence against (counterpoints found in the same primaries)

1. **Config-reference inconsistency**: the config reference prose also contains the
   sentence "Supported bundle targets: deb, rpm, nsis and msi" (single occurrence,
   in the bundle-config description), which conflicts with the `targets` enum
   listing 8 values + `"all"`. The enum line and per-format guides (F1) were
   treated as the load-bearing text; the prose sentence alone does not support the
   full target set. `[EV]`, https://v2.tauri.app/reference/config/, accessed 2026-12-13.
2. **Universal is not the documented pipeline pattern**: the official Tauri
   pipeline example builds macOS x64 and Arm64 as separate matrix entries and never
   mentions `universal-apple-darwin` (0 occurrences in main text). Prior art
   therefore shows both shapes coexisting: universal as a CLI target mode (F3/F5)
   and split-arch matrix entries as the packaged example (F6). `[EV]` both pages, accessed 2026-12-13.
3. **One Linux build cannot yield all formats**: MSI is Windows-only (WiX), `.msi`
   requires VBSCRIPT on Windows, and NSIS cross-compilation is framed as last
   resort; DMG/App Bundle guides say to build on a Mac. Any single-host reading of
   "one build" is contradicted for the Windows/macOS artifacts. `[EV]` "Windows
   Installer" + "DMG" guides, accessed 2026-12-13.
4. **Newest-base builds work against oldest-base support**: the Linux guides'
   Limitations text states building on a newer base raises the minimum glibc, with
   Ubuntu 22.04 / Debian 12 named as baselines providing WebKitGTK 4.1 — i.e. the
   documented prior art ties the Linux artifact's floor to the build base image,
   not to the packaging format alone (deb/rpm/AppImage share the text). `[EV]`
   Debian/RPM/AppImage guides, accessed 2026-12-13.
5. **Naive matrices cancel sibling jobs**: `fail-fast` defaults true (F7); the
   Tauri example explicitly sets `fail-fast: false`. A matrix without that field
   behaves differently from the documented example. `[EV]` GitHub workflow syntax
   + Tauri pipeline guide, accessed 2026-12-13.
6. **APK presence ≠ Play publishability**: the Google Play guide lists a Play
   Console account and code signing as requirements and centers the AAB format;
   an unsigned `.apk` asset alone does not meet that documented path. `[EV]`
   "Google Play" guide, accessed 2026-12-13.

## Gaps (not covered by primaries accessed in this axis)

- **Qt/KF/Fedora floors**: no primary was accessed on Qt 6.11 vs 6.12, Fedora 44/45
  package availability, or KDE Frameworks ABI floors for the Dolphin `.so`. The
  intake's Qt numbers remain `[NV]` here; only the Tauri-side analogue (glibc /
  WebKitGTK 4.1 build-base constraint, F4) is `[EV]`.
- **Comparable third-party projects**: beyond the official Tauri pipeline example
  and tauri-action README (same publisher, declared), no independent app repository
  release workflow was audited in this axis. `[NV]` for broader ecosystem practice.
- **Signing/notarization prior art**: certificate, notarization, and Windows
  signing tooling/cost pages were not fetched (the pipeline guide links separate
  signing guides). `[NV]`.
- **Exact runner-label → image mapping**: label names appear in the Tauri example
  and GitHub syntax page, but the current GitHub standard-runner image/architecture
  reference page was not successfully accessed (probed URL returned 404 on
  2026-12-13); statements about what `macos-latest`/`ubuntu-22.04-arm` resolve to
  today remain `[NV]` beyond the Tauri example's own comments.
- **Pinned-version drift**: docs accessed describe Tauri v2 generally; whether the
  repo's exact pinned Tauri versions (per repo AGENTS.md, 2.13.0 line) expose the
  identical target enum was not diffed. `[NV]`.
- **Android "universal" naming**: Tauri's accessed docs do not use the phrase
  "universal APK"; the mapping to Android's term is `[INF]` (F5).
