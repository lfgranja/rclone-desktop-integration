# Premortem — platform-installers (eixo premortem)

- **Slug**: `platform-installers`
- **Axis question**: If the multi-format release matrix (deb+rpm+exe+dmg+apk artifacts per release) is built and later disappoints or fails, what are the most probable concrete failure modes, each with an early signal and a mitigation that exists? Cover at least: glibc/Qt symbol-version drift across distros, rpm dependency naming drift (Debian vs Fedora package names), Windows code-signing/SmartScreen, macOS notarization/Gatekeeper, Android signing-key custody, CI quota/timeout creep (TCG emulator boots), asset-gate races on reruns, and Tauri bundler target maturity gaps.
- **Nature**: evidence only — findings, seals, signals, documented mitigations. No verdict/recommendation in this file.
- **Access date for web primaries**: 2026-12-13. Repo citations are `file:line` in this checkout.

## Findings

### F1 — glibc floor rises above older distros (build-host drift)

- **Mode**: A bundle built on a newer base system records newer `GLIBC_*` symbol versions; on an older system the loader fails before the app starts, even though the package manager accepted the package.
- **Seal**: [EV]
- **Source**: "Debian" / "AppImage" limitations, Tauri docs — https://v2.tauri.app/distribute/debian/ and https://v2.tauri.app/distribute/appimage/ (accessed 2026-12-13): "Core libraries such as glibc frequently break compatibility with older systems"; building on a newer base "can raise the minimum glibc version required by your app, so when running on an older system, you may face a runtime error like `/usr/lib/libc.so.6: version 'GLIBC_2.33' not found`"; the documented baseline is the oldest supported base that still provides WebKitGTK 4.1 (Ubuntu 22.04 / Debian 12 examples). Same limitation text on the RPM page: https://v2.tauri.app/distribute/rpm/ (2026-12-13).
- **Confidence**: Alta (primary doc states the mechanism and the exact error string).
- **Repo locus**: `.github/workflows/release.yml:14` (`ubuntu-latest`, a rolling image) and `:125-132` (single `tauri build --bundles deb`); `apps/desktop/src-tauri/tauri.conf.json:30` (`"targets": ["deb"]`).
- **Early signal**: `ldd`/`objdump -T` on the built binary lists `GLIBC_x.y` above the oldest target distro; installer accepted but launch prints `version 'GLIBC_...' not found`.
- **Mitigation that exists**: build on the oldest intended base system (Tauri Debian/AppImage/RPM guides, above); a clean-install probe in a disposable container already exists as a pattern — `.github/workflows/ci.yml:244-251` + `scripts/ci/clean_install_probe.sh`.

### F2 — Qt/KF symbol-version drift: Fedora 45 build does not load on Fedora 44 runtime

- **Mode**: Cross-version builds compile on both Qt 6.11 and 6.12, but the binary built against the newer Qt carries versioned symbols (`Qt_6.12`) absent from the older runtime; the failure appears at plugin load time in the file manager, not at build or install time.
- **Seal**: [EV] (repo lab evidence, dated run)
- **Source**: `.specify/validations/qt-kf-matrix-lab/evidence.md:5-12` — fedora:44 = Qt 6.11.3/KF6 6.32.0, fedora:45 = Qt 6.12.1/KF6 6.33.0, both PASS builds; "`ldd` no host (Qt 6.11.3) reporta `version 'Qt_6.12' not found`" for the fedora:45 artifact, while the fedora:44 artifact emitted no such warning; the same note records that the current `.deb` packages the fedora:45 build. Executor: `scripts/ci/qt_kf_matrix_lab.sh:34,42-53` (per-image `dnf` install of `qt6-qtbase kf6-kio`, `ldd ... | grep -E 'Qt6|KF6'`); default build image fedora:45 at `scripts/ci/dolphin_build.sh:19`.
- **Confidence**: Alta for the fedora:44/45 pair and the Dolphin `.so` artifacts measured; Média when generalized to the Tauri binary itself (not measured in that lab).
- **Early signal**: `ldd` version-not-found lines for `Qt_6.12`/`KF6*` when the artifact is inspected on the older runtime; plugin loads on the build distro and silently does not load on the older one.
- **Mitigation that exists**: build in the oldest supported image (the lab's own recorded implication, `evidence.md:12`: "build na versão mais antiga suportada ou matriz de runtime"); per-image build matrix with `ldd` soname/version capture already exists (`qt_kf_matrix_lab.sh:52-53`, deliberately surfacing version warnings).
- **Residual [NV]**: GUI runtime loading inside Dolphin per version is explicitly not covered by that lab (`evidence.md:14`; `qt_kf_matrix_lab.sh:6-7`).

### F3 — RPM dependency naming drift (Debian names ≠ Fedora names; no automatic translation)

- **Mode**: A `.deb` declares Debian package names; an `.rpm` needs Fedora/RHEL names for the same libraries. A matrix that reuses one dependency list across formats produces an RPM whose `Requires` cannot be satisfied by `dnf` (or that omits runtime libs the deb declares), so installation fails or the app fails to launch after a "successful" install.
- **Seal**: [EV] for the two naming sets and the hand-declared RPM fields; [INF] for the failure consequence in this repo (no RPM has been built yet — see Gaps).
- **Sources**:
  - "RPM", Tauri docs — https://v2.tauri.app/distribute/rpm/ (2026-12-13): dependencies are configured per package via `bundle.linux.rpm` fields `depends` ("Lists the RPM dependencies that your application needs to run"), `provides`, `obsoletes`, `epoch`; nothing in the guide derives RPM names from the Debian declaration.
  - Repo Debian set: `.github/workflows/release.yml:114-123` / `.github/workflows/ci.yml:161-170` — `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libssl-dev`.
  - Repo Fedora set: `scripts/ci/dolphin_build.sh:42-44` — `qt6-qtbase-devel`, `kf6-kcoreaddons-devel`, `kf6-kio-devel` (prefixed `qt6-`/`kf6-` naming with `-devel` suffixes, a different scheme from the Debian `lib*` forms above).
- **Confidence**: Alta that the two ecosystems name packages differently and that Tauri RPM `depends` is an explicit, separate list; Média for any specific deb→rpm name mapping (not enumerated by a primary fetched here).
- **Early signal**: `rpm -q --requires` on the built RPM lists names a clean Fedora container cannot resolve; `dnf install` of the RPM in fedora:44/fedora:45 containers fails on unsatisfiable deps while the deb installs cleanly on Debian/Ubuntu.
- **Mitigation that exists**: declare RPM deps in the RPM-specific config surface (`tauri.conf.json > bundle > linux > rpm > depends/provides`, Tauri RPM guide); verify by installing the artifact in a clean container — the clean-install probe pattern at `.github/workflows/ci.yml:244-251` is format-specific today (`.deb`) and the same container-install step is the documented shape for a second format.

### F4 — Windows: unsigned/under-reputed installer hits SmartScreen (and signing does not remove the warning immediately)

- **Mode**: The `.exe` builds and installs when run locally, but end users downloading it from a browser get "Windows protected your PC"; unsigned and self-signed files are treated identically, enterprise policy can block continuation entirely, and even a valid OV/EV certificate shows the warning until reputation accumulates. A matrix leg can therefore be green in CI while every real download warns.
- **Seal**: [EV] (Microsoft Learn + Tauri primaries); [NV] for this repo (no certificate configured; Windows leg does not compile yet — see F10).
- **Sources**:
  - "SmartScreen reputation for Windows app developers", Microsoft Learn — https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation (accessed 2026-12-13): SmartScreen evaluates publisher reputation (signed? known trusted publisher?) and file-hash reputation; "Even when signed, a newly created binary could still show a SmartScreen warning until its hash or publisher certificate accumulates sufficient evidence"; no signature ⇒ reputation rebuilds from zero each version; table: Valid Certificate (OV/EV) ⚠ warning until reputation accumulates; No signature ⚠ "Windows protected your PC"… "Enterprise policy can prevent continuation entirely"; Self-signed = same behavior as no signature; "EV certificates no longer bypass SmartScreen" (behavior removed).
  - "Windows Code Signing", Tauri docs — https://v2.tauri.app/distribute/sign/windows/ (2026-12-13): signing exists "to prevent a SmartScreen warning that your application is not trusted"; Windows 11 Smart App Control "blocks unknown unsigned apps even if they weren't downloaded from the browser"; since 2024 EV no longer gives immediate SmartScreen reputation; OV guide applies only to certificates acquired before 2023-06-01; signing every release with the same certificate lets reputation carry across releases; Azure Artifact Signing is documented as a CI-integrated alternative.
  - "Code signing options for Windows app developers", Microsoft Learn — https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options (2026-12-13): outside-Store installers must chain to a CA in the Microsoft Trusted Root Program; self-signed not accepted; Azure Artifact Signing ≈US$9.99/month, identity validation takes business days, new files can still warn until reputation builds.
- **Confidence**: Alta (two independent primaries, current-date behavior explicitly stated).
- **Early signal**: downloading the artifact in a browser on a clean Windows profile shows the SmartScreen interstitial; `signtool verify` absent/failing on the NSIS output; each new release hash restarts at zero reputation if the publisher identity changes.
- **Mitigation that exists**: sign with a Trusted Root Program certificate (OV or Azure Artifact Signing per Microsoft Learn) using one consistent publisher identity across releases so reputation accumulates (both primaries above); Microsoft documents submitting the file for review and Store distribution as warning-free paths (SmartScreen reputation page, 2026-12-13).
- **Repo locus [NV]**: `apps/desktop/src-tauri/tauri.conf.json:28-37` declares only the `deb` target and no Windows signing fields; `.specify/validations/platform-runners-lab/evidence.md:8` records the Windows leg not compiling (F10).

### F5 — macOS: unnotarized/un-stapled DMG is distrusted by Gatekeeper

- **Mode**: The `.dmg` builds on `macos-latest`, but on user machines Gatekeeper either prompts "Apple cannot check this app for malicious software" / "developer cannot be verified", or blocks offline, breaking first-run for every non-App-Store download — a failure invisible to a build-only CI leg.
- **Seal**: [EV] (Apple + Tauri primaries); [NV] for this repo (no notarization run exists).
- **Sources**:
  - "Safely open apps on your Mac", Apple Support (HT202491) — https://support.apple.com/en-us/HT202491 (accessed 2026-12-13): Gatekeeper checks the Developer ID signature for non-App-Store software; macOS Catalina and later requires notarization; "Gatekeeper performs online checks to verify if an app contains known malware and whether the developer's signing certificate is revoked"; unnotarized software triggers cannot-verify alerts, with override only via security-settings changes.
  - "Signing" (macOS), Tauri docs — https://v2.tauri.app/distribute/sign/macos/ (2026-12-13): "when using a free Apple Developer account, you will not be able to notarize your application and it will still show up as not verified"; Developer ID Application certificates are created only by the Apple Developer Account Holder; "Notarization is required when using a Developer ID Application certificate"; CI signing/notarization is configured via `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD` / `APPLE_API_KEY*` secrets; stapling can be skipped only for an initial pass (`--skip-stapling`).
- **Confidence**: Alta.
- **Early signal**: `spctl --assess` / `stapler validate` rejection on a clean Mac; user reports of "app is damaged" / "cannot be opened" for a CI-green DMG; notarization submission rejected by the notary service.
- **Mitigation that exists**: Developer ID Application certificate + notarization with stapled ticket (Apple Support + Tauri macOS signing, above); verify with `spctl`/`stapler` on a machine without the build keychain.
- **Adjacent repo signal [INF]**: the macOS runtime leg already has one failing broker test (79 passed / 1 failed, `sun_path` hypothesis) — `.specify/validations/platform-runners-lab/evidence.md:7` — a runtime failure mode that exists independently of packaging and can present similarly (app builds, feature broken on that OS).

### F6 — Android: signing-key custody loss or mismatch blocks updates

- **Mode**: The APK/AAB builds in CI, but the upload keystore/alias/password are absent from the fresh runner, committed-adjacent, or lost; Play rejects the upload, or — worse — the original app-signing key is lost, after which the app can no longer be updated under the same identity.
- **Seal**: [EV] (Android Developers + Tauri primaries); [NV] for this repo (no Android signing setup exists — see Gaps).
- **Sources**:
  - "App signing", Android Developers — https://developer.android.com/studio/publish/app-signing (accessed 2026-12-13): with Play App Signing, "you can request an upload key reset if your key is ever lost or compromised" and Google holds the app-signing key; "for apps that have not opted in to Play App Signing, if you lose your app's signing key, you lose the ability to update your app"; after enrollment "you cannot retrieve a copy of your app's signing key".
  - "Android", Tauri docs (signing) — https://v2.tauri.app/distribute/sign/android/ (2026-12-13): "Android App Bundles and APKs must be signed before being uploaded"; upload keystore generated via `keytool`; repeated security warnings "Keep the keystore file private; don't check it into public source control" (keystore and `keystore.properties`); Gradle `signingConfigs.release` reads `keystore.properties` (`storeFile`, `keyAlias`, passwords).
  - "Google Play", Tauri docs — https://v2.tauri.app/distribute/google-play/ (2026-12-13): AAB is the Play upload format (`tauri android build -- --aab`); `versionCode` is derived from semver (`major*1000000 + minor*1000 + patch`) unless configured — a monotonicity constraint across reruns.
- **Confidence**: Alta for the custody mechanics; the repo-specific exposure is [NV] (no keystore, no `gen/android`, no Play enrollment recorded).
- **Early signal**: release build fails at `:app:signReleaseBundle` with missing `keystore.properties`; Play Console rejects with upload-certificate mismatch; two reruns of the same version produce the same `versionCode` for different content.
- **Mitigation that exists**: separate upload key vs app signing key with Play App Signing (resettable upload key, Google-custodied app-signing key — Android Developers, above); keep keystore/`keystore.properties` out of source control and inject via CI secrets (Tauri Android signing warnings, above).
- **Repo locus [NV]**: `apps/desktop/src-tauri/gen/` does not exist in the tracked tree (no `gen/android`); `.github/workflows/android-emulator-probe.yml:2-4` states the probe "ships no Android code".

### F7 — CI quota/timeout creep: matrix legs multiply minutes; TCG emulator boots burn the longest leg

- **Mode**: Each new OS/format leg adds its own setup+build minutes and its own failure surface; scheduling waits (macOS concurrency), cache misses, and especially software-emulated Android boots (no KVM on standard runners) stretch wall-clock until legs hit their `timeout-minutes` or queue past usefulness — while looking like "GitHub slowness" rather than a budget problem.
- **Seal**: [EV] (GitHub primaries + repo timeouts/probe)
- **Sources**:
  - "Usage limits" (Actions reference), GitHub Docs — https://docs.github.com/en/actions/reference/limits (accessed 2026-12-13): GitHub-hosted job execution cap 6 hours; standard runner concurrency on the Free plan is 20 total jobs with a shared maximum of 5 concurrent macOS jobs.
  - "Product billing" (GitHub Actions), GitHub Docs — https://docs.github.com/en/billing/concepts/product-billing/github-actions (accessed 2026-12-13): standard runners in **public** repositories are free and do not draw included compute, but "Larger runners are billed for public repositories"; private-repo usage draws included compute (Windows example in the same page: 2,000 Windows minutes at $0.010/min); artifact storage accrues hourly (Free plan allowance 500 MB in the limits table).
  - "Hardware acceleration for the Android Emulator", Android Developers — https://developer.android.com/studio/run/emulator-acceleration (accessed 2026-12-13): VM acceleration requires a hypervisor with processor virtualization extensions (KVM on Linux, WHPX on Windows, Hypervisor.Framework on macOS); without it the emulator falls back to slow software execution.
  - Repo: `.github/workflows/android-emulator-probe.yml:22-23,35-43` — `ubuntu-latest` (no KVM), job `timeout-minutes: 45`, `ANDROID_I_WANT_MY_TCG: 'yes'` required because "the emulator refuses TCG software emulation unless this is set", `emulator-boot-timeout: 1200` (20 min just for boot). Release job sequential budgets: `.github/workflows/release.yml:62` (45 min Dolphin), `:111` (20 min apt), `:127` (30 min bundle). Existing multi-OS probe pattern: `.github/workflows/platform-probe.yml:22,24-26` (`timeout-minutes: 30`, `fail-fast: false`, `[windows-latest, macos-latest]`).
- **Confidence**: Alta for limits and repo timeouts; Média for total matrix minutes (no measured multi-format run exists — [NV], see Gaps).
- **Early signal**: macOS leg queued behind the 5-job shared concurrency cap; emulator step approaching `emulator-boot-timeout: 1200` without `sys.boot_completed=1`; per-leg minutes trending up across reruns (cache eviction, unpinned runner image drift).
- **Mitigation that exists**: per-step `timeout-minutes` bounds already used throughout `release.yml`; keeping standard (not larger) runners keeps public-repo runs free (GitHub billing primary above); the emulator probe's explicit TCG opt-in + boot timeout makes the software-emulation cost visible and bounded (`.github/workflows/android-emulator-probe.yml:35-43`).

### F8 — Asset-gate races on rerun: release exists, formats missing; parallel legs clobber or skip

- **Mode**: The current gate asks one question ("does the release already have its `.deb`?"). In a multi-leg matrix each leg evaluates that gate at start; a leg can skip because another format's asset exists, two legs can create/upload concurrently, and `--clobber` can overwrite an asset built from a different commit — leaving a release that looks complete but is missing formats or mixes SHAs.
- **Seal**: [EV] for the current single-format gate mechanics; [INF] for the parallel-matrix race consequences (inferred from those mechanics; no matrix exists yet).
- **Source (repo)**: `.github/workflows/release.yml:33-55` — gate on asset presence via `gh release view --json assets` matched against `".deb"` substring, deliberately recovering asset-less releases; `:134-136` — recovery note: rerun the failed run (same SHA), because a newer push with unchanged version "would upload its own deb onto the older tag's release (--clobber)"; `:145-166` — create-if-missing then `gh release upload ... --clobber`. Intake records the per-format requirement as an open need: `.specify/assessments/platform-installers/intake.md:14` ("o gate asset-presente … precisaria virar por formato (hoje ele olha o .deb)").
- **Confidence**: Alta that today's gate is deb-only and clobber-based; Média for the enumerated race outcomes (reasoned from the workflow text, not observed in a matrix run).
- **Early signal**: release page shows `.deb` present but `.rpm`/`.exe`/`.dmg` absent while the workflow reports "already exists"; asset timestamps/ digests from two different runs on one tag; a rerun logs `needed=false` despite a missing format.
- **Mitigation that exists**: the asset-presence (not existence) gate plus build-before-create ordering and same-SHA rerun recovery already in `release.yml:33-38,134-136`; the per-format form of that gate is recorded as the known adaptation point in `intake.md:14` [NV — not implemented].

### F9 — Tauri bundler target maturity/host constraints: each format is a host-specific build, not one universal build

- **Mode**: "One build, five formats" collides with per-target host requirements: `.msi` only on Windows (WiX), `.dmg`/`.app` via `tauri build` on a Mac, NSIS cross-compilation possible but signing needs an external tool off-Windows, AppImage ARM cross-compilation unsupported by `linuxdeploy`, Android via a separate `tauri android build` with SDK/NDK prerequisites. A leg placed on the wrong host fails late (at bundling/signing), after compile minutes are spent.
- **Seal**: [EV]
- **Sources**:
  - "Windows Installer", Tauri docs — https://v2.tauri.app/distribute/windows-installer/ (accessed 2026-12-13): `.msi` via WiX Toolset v3 or `-setup.exe` via NSIS; "`.msi` installers can only be created on Windows as WiX can only run on Windows systems. Cross-compilation for NSIS installers is shown below"; building bundles runs `tauri build` "in a Windows computer" (cross-build section aside).
  - "DMG", Tauri docs — https://v2.tauri.app/distribute/dmg/ (accessed 2026-12-13): "To create an Apple Disk Image for your app you can use the Tauri CLI and run the tauri build command in a Mac computer" (`--bundles dmg`).
  - "AppImage", Tauri docs — https://v2.tauri.app/distribute/appimage/ (accessed 2026-12-13): file size grows "from the 2-6 MB range to 70+ MB"; "`linuxdeploy`, the AppImage tooling Tauri uses, currently does not support cross-compiling ARM AppImages" (ARM AppImages only on ARM devices/emulators).
  - "Google Play", Tauri docs — https://v2.tauri.app/distribute/google-play/ (2026-12-13): Android uses the separate `tauri android build` command producing an AAB under `gen/android/.../universalRelease/`, with per-target flags; signing prerequisites per F6.
  - "Distribute" index, Tauri docs — https://v2.tauri.app/distribute/ (accessed 2026-12-13): Linux formats listed separately (deb, RPM, AppImage, Snap, Flatpak, AUR), macOS via App Bundle/DMG/App Store, Windows via Microsoft Store/Windows Installer — separate guides and signing pages per platform.
- **Confidence**: Alta for host constraints quoted; Média for which constraints bite this app first (depends on the chosen format set — open clarification NC-1/NC-3 in `intake.md:33,35`).
- **Early signal**: bundler step fails on the wrong runner OS (WiX absent, `tauri build --bundles dmg` on Linux, missing Android SDK/NDK); unsigned cross-compiled NSIS produced but with no signing step attached.
- **Mitigation that exists**: per-OS runner legs with the bundle command for that host — the platform probe already runs `windows-latest`/`macos-latest` legs (`.github/workflows/platform-probe.yml:26`), and the Tauri guides above give the per-host command per format.
- **Repo locus**: `apps/desktop/src-tauri/tauri.conf.json:30` enables only `deb` today; icons for `.icns`/`.ico` already present at `:32-37`.

### F10 — Pre-bundler portability: Windows leg does not compile; macOS leg has one runtime failure

- **Mode**: The matrix never reaches bundling on Windows (Unix-only APIs in broker/secure-file/setup code) and reaches it on macOS with a failing broker socket test; both present as "the exe/dmg release failed" although the cause is source portability, not the bundler or signing (F4/F5).
- **Seal**: [EV] (repo probe evidence, dated run 49116432639, 2026-12-13)
- **Source**: `.specify/validations/platform-runners-lab/evidence.md:7-10` — macos-latest: compiles and runs, 79 passed / 1 failed (`overlays::broker::tests::socket_server_answers_and_cleans_up`, `Unavailable` at bind; `sun_path` 104-byte hypothesis marked [INF]); windows-latest: does not compile — `std::os::unix` in `overlays/broker.rs` (10 refs), `storage/secure_file.rs` (5: `DirBuilder::mode`, `Permissions::from_mode`, `Metadata::ino/mode`), `overlays/setup.rs` (4); "Portabilidade Windows = trabalho de `cfg`/equivalentes".
- **Confidence**: Alta for the measured state at that commit; the `sun_path` cause remains [INF] per the source itself.
- **Early signal**: `cargo test` red on `windows-latest` with `std::os::unix` errors before any Tauri bundling step runs; macOS broker test panic `broker serves: Unavailable`.
- **Mitigation that exists**: the probe workflow itself (`platform-probe.yml:9-13` — opt-in branch/manual dispatch, deliberately not a gate) isolates and localizes these failures per platform before they sit on a release path; the failure loci are enumerated file-by-file in the evidence above.

## Gaps

- **No RPM artifact exists yet** [NV]: no `rpm` entry in `tauri.conf.json` (`:30`), no RPM build/install probe run; F3's consequence and F1's glibc floor for RPM are inferred from Tauri primaries + the Dolphin `.so` lab, not measured on a built RPM.
- **No signing/notarization run exists** [NV]: no Windows certificate, no Apple Developer ID/notarization, no Android keystore or Play enrollment recorded in this checkout (F4–F6 repo loci). Account types (Apple paid vs free, Play enrollment) are not in evidence.
- **No matrix rerun measured** [NV]: F7/F8 minute totals and race outcomes are reasoned from GitHub primaries and the current single-job workflow text; no multi-leg release run exists to confirm queueing, clobber, or partial-format releases.
- **Runtime loading residuals** [NV]: Dolphin GUI load per Qt/KF version (`evidence.md:14` of the Qt/KF lab), Tauri app runtime on Windows/macOS beyond `cargo test` (platform-runners evidence `:12`), and Android runtime on a real device are all explicitly uncovered by existing lab evidence.
- **Universal-binary scope open** [NV]: whether a first `.dmg` must be universal (x86_64+arm64) or single-arch, and NSIS `.exe` vs MSI for Windows, are recorded as unevaluated clarifications (`.specify/assessments/platform-installers/intake.md:35`, NC-3); no primary fetched here settles them for this app.
- **Cost edges not quantified** [NV]: larger-runner/artifact-storage billing (GitHub primaries, F7) is documented, but this repo's accrued minutes/storage under a five-format matrix have no measured baseline; certificate procurement cost/lead time beyond Microsoft's Azure Artifact Signing figure (F4) is not in evidence.
- **Tauri version pin interaction** [NV]: bundler behavior above is from current v2 docs (accessed 2026-12-13); the repo pins `tauri =2.13.0` / `tauri-build =2.8.0` (`apps/desktop/src-tauri/Cargo.toml:10,13`) — per-version bundler differences for rpm/dmg/android were not separately verified.
