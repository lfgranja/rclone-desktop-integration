# Axis: licenca-manutencao-saude — license, maintenance health, verifiable signals

- **Scope (only this axis)**: what a README may cite without fabrication about (i) which license applies here vs upstream rclone, (ii) release cadence/tags, (iii) named CI/gates, (iv) claims that must NOT be made.
- **Observed at**: 2026-12-14 (local date check `2026-12-14T23:08:25Z`; HEAD `797b4d927f10a18be665f9c7807b8b1afcbdd373`, branch `dev`)
- **Method**: primary checks only, each named below with observed result + date. No builds run. No verdict.
- Separations: **(a)** verified local file facts · **(b)** remote-observed (gh/read-only fetch) with date · **(c)** `[NV]` / `[INF]`.

## (a) Verified local file facts — 2026-12-14

### License — this repo
- `[EV]` **Check C-LIC-1 (local `LICENSE` head)**: file exists, 661 lines; L1 `GNU AFFERO GENERAL PUBLIC LICENSE`, L2 `Version 3, 19 November 2007`, L4 FSF copyright (license text itself). No project copyright holder line in the head. Confidence: high. [source: `LICENSE:1-4`]
- `[EV]` **Check C-LIC-2 (local manifests license field)**: no `license` key found in `Cargo.toml`, `libs/domain/Cargo.toml`, `libs/infra/Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml` (grep for `license` returned none; only `version`/`edition`). So SPDX is not declared in Cargo metadata locally — the root `LICENSE` file is the local license source. Confidence: high for absence in those 4 files. [source: `Cargo.toml:6`, `libs/domain/Cargo.toml:3`, `libs/infra/Cargo.toml:3`, `apps/desktop/src-tauri/Cargo.toml:5`]
- `[NV]` Copyright holder / year for this repo: not stated in the inspected `LICENSE` head or Cargo manifests above; do not invent a holder in a README. [source: `LICENSE:1-4`, `apps/desktop/src-tauri/Cargo.toml:4-6`]

### Version + bundle targets (release identity)
- `[EV]` **Check C-VER-1 (`tauri.conf.json`)**: `"version": "0.0.9-alpha"`; `"targets": ["deb", "rpm"]` under `bundle`; no other bundle target listed there. Confidence: high. [source: `apps/desktop/src-tauri/tauri.conf.json:4`, `apps/desktop/src-tauri/tauri.conf.json:28-30`]
- `[EV]` **Check C-VER-2 (Tauri Cargo version sync)**: `version = "0.0.9-alpha"` matches tauri.conf. Confidence: high. [source: `apps/desktop/src-tauri/Cargo.toml:5`]

### Release history as recorded locally
- `[EV]` **Check C-REL-1 (CHANGELOG top)**: `## [0.0.9-alpha] — 2026-12-14`, `[0.0.8-alpha] — 2026-12-14`, `[0.0.7-alpha] — 2026-12-14`, `[0.0.6-alpha] — 2026-12-14`, `[0.0.5-alpha] — 2026-12-13`, `[0.0.4-alpha] — 2026-12-13`. Confidence: high. [source: `CHANGELOG.md:3`, `CHANGELOG.md:7`, `CHANGELOG.md:11`, `CHANGELOG.md:15`, `CHANGELOG.md:19`, `CHANGELOG.md:23`]
- `[EV]` **Check C-REL-2 (CHANGELOG 0.0.6 entry)**: states the release publishes `.deb` and `.rpm` on the same tag with a per-format gate (a release already having one rebuilds/uploads only the missing one). Confidence: high for what the entry says. [source: `CHANGELOG.md:17`]
- `[EV]` **Check C-TAG-1 (local `git tag`)**: tags present locally, newest first: `v0.1.0`, `v0.0.9-alpha`, `v0.0.8-alpha`, `v0.0.7-alpha`, `v0.0.6-alpha`, `v0.0.5-alpha`, `v0.0.4-alpha`, `v0.0.3-alpha`, `v0.0.2-alpha`, `v0.0.1-alpha`. Confidence: high. [source: local git, 2026-12-14]
- `[EV]` **Check C-TAG-2 (`v0.1.0` tree/commit)**: `v0.1.0` = commit `bc9995d` 2025-09-15 "Merge pull request #48 … migrate-to-uv"; its tree contains `gui/`, `pyproject.toml`, `.pre-commit-config.yaml` (Python-era layout), unlike `v0.0.9-alpha` which contains `apps/desktop/src-tauri/tauri.conf.json`. Confidence: high for tree/commit facts. [source: local git `log -1 v0.1.0`, `ls-tree v0.1.0`, 2026-12-14]
- `[INF]` `v0.1.0` belongs to the legacy Python line, not the current Tauri product line (`0.0.x-alpha`). Basis: C-TAG-2 tree/commit; interpretation, not a claim printed in the tag itself. Confidence: medium-high.

### Named gates — `verify.sh` (local, complete file = 36 lines)
- `[EV]` **Check C-GATE-1**: stages in order — `cargo fmt -- … --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo nextest run --workspace --locked`; `cargo deny check`; `cargo audit`; Python nautilus unittest discover pinned to `Ran 34 tests` + `OK`; `sh scripts/ci/docs_gates.sh`; `npm … ci`; `npm … run check`; `test:unit`; `test:e2e`; `bash scripts/ci/check_secrets.sh`; final `verify: PASS`. Confidence: high. [source: `verify.sh:5`, `verify.sh:6`, `verify.sh:8`, `verify.sh:11`, `verify.sh:12`, `verify.sh:17`, `verify.sh:22-23`, `verify.sh:27`, `verify.sh:29-32`, `verify.sh:34`, `verify.sh:36`]
- `[EV]` **Check C-GATE-2 (`docs_gates.sh` sub-stages)**: `check_sdd_completeness.py`, `check_work_order_dag.py` (scoped to `specs/001-…/tasks.md`), `check_task_id_uniqueness.py`, `check_converge_append_only.py`. Confidence: high. [source: `scripts/ci/docs_gates.sh:6-9`]
- `[EV]` **Check C-GATE-3 (absence in `verify.sh`)**: the 36-line file contains no `src-tauri` manifest-path invocation — i.e. `verify.sh` as written does not itself run the Tauri crate checks. Confidence: high for the file content; any broader CI coverage is a separate claim (see §c). [source: `verify.sh:2-36`]

### Release workflow — `release.yml` (local)
- `[EV]` **Check C-RELW-1 (triggers)**: `on.push.branches: ["main"]` plus `workflow_dispatch` — not a tag-push trigger. Confidence: high. [source: `.github/workflows/release.yml:3-6`]
- `[EV]` **Check C-RELW-2 (version source)**: version read from `apps/desktop/src-tauri/tauri.conf.json`, tag = `v$VERSION`. Confidence: high. [source: `.github/workflows/release.yml:26-31`]
- `[EV]` **Check C-RELW-3 (per-format asset gate)**: comment + check step gate on `.deb`/`.rpm` asset presence per format ("The gate is per format (spec 007)… build runs BEFORE release creation"); separate conditional upload steps for deb and rpm. Confidence: high. [source: `.github/workflows/release.yml:33-41`, `.github/workflows/release.yml:185-192`, `.github/workflows/release.yml:194-201`]
- `[EV]` **Check C-RELW-4 (build)**: Dolphin plugins built in a Fedora container and staged under src-tauri resources, then `./node_modules/.bin/tauri build --bundles deb,rpm`. Confidence: high. [source: `.github/workflows/release.yml:81-85`, `.github/workflows/release.yml:151-158`]
- `[EV]` **Check C-RELW-5 (prerelease rule)**: `--prerelease` flag added when version matches `*-alpha*|*-beta*|*-rc*`; release created with `--target "$GITHUB_SHA"` only if missing. Confidence: high. [source: `.github/workflows/release.yml:163-183`]

## (b) Remote-observed — 2026-12-14 (gh read-only + upstream fetch)

- `[EV]` **Check R-LIC-1 (`gh api …/license`, this repo)**: spdx `AGPL-3.0`, name "GNU Affero General Public License v3.0", path `LICENSE`. Corroborates C-LIC-1. Confidence: high. [source: https://github.com/lfgranja/rclone-desktop-integration/blob/dev/LICENSE — API observed 2026-12-14]
- `[EV]` **Check R-LIC-2 (`gh api repos/rclone/rclone/license`)**: spdx `MIT`, name "MIT License", path `COPYING`. Confidence: high. [source: https://github.com/rclone/rclone/blob/master/COPYING — observed 2026-12-14]
- `[EV]` **Check R-LIC-3 (upstream COPYING raw fetch)**: text opens `Copyright (C) 2012 by Nick Craig-Wood`, standard MIT permission grant, "AS IS" without warranty. Confidence: high. [source: https://raw.githubusercontent.com/rclone/rclone/master/COPYING — fetched 2026-12-14]
- `[EV]` **Check R-LIC-4 (rclone.org fetch attempt)**: `curl https://rclone.org/docs/` grepped for license/MIT/copyright returned no license snippet (only search-form/bwlimit lines). Result: rclone.org pages were **not** used as the license source in this axis; GitHub `COPYING` (owner repo) is the primary source cited. Confidence: high for "no snippet found by that grep". [source: https://rclone.org/docs/ — fetched 2026-12-14]
- `[EV]` **Check R-REPO-1 (`gh repo view`)**: `lfgranja/rclone-desktop-integration`, created `2025-09-01T01:54:47Z`, `updatedAt 2026-12-11T22:20:41Z`, GitHub-detected license `agpl-3.0`. Confidence: high as a dated snapshot. [source: https://github.com/lfgranja/rclone-desktop-integration — observed 2026-12-14]
- `[EV]` **Check R-REPO-2 (`gh api …` counters, snapshot only)**: `stargazers_count: 2`, `forks_count: 0`, `watchers_count: 2`, `open_issues_count: 104`, `pushed_at: 2026-12-14T23:04:52Z`, `created_at: 2025-09-01T01:54:47Z`. Confidence: high as values returned that day; **not** a popularity/users measure (see §c). [source: https://github.com/lfgranja/rclone-desktop-integration — observed 2026-12-14]
- `[EV]` **Check R-REL-1 (`gh release list`, limit 10)**: nine `v0.0.x-alpha` **Pre-release** entries 2026-12-05 → 2026-12-14 (`v0.0.1-alpha` 2026-12-05T15:28:13Z … `v0.0.9-alpha` 2026-12-14T21:18:17Z), plus `v0.1.0` Pre-release 2025-09-15T14:48:34Z. Confidence: high. [source: https://github.com/lfgranja/rclone-desktop-integration/releases — observed 2026-12-14]
- `[EV]` **Check R-REL-2 (`gh release view v0.0.9-alpha`)**: `isPrerelease: true`, published `2026-12-14T21:18:17Z`; assets exactly 2 — `rclone-desktop-integration_0.0.9-alpha_amd64.deb` (3,696,456 B) and `rclone-desktop-integration-0.0.9-alpha-1.x86_64.rpm` (3,703,131 B). Confidence: high. [source: https://github.com/lfgranja/rclone-desktop-integration/releases/tag/v0.0.9-alpha — observed 2026-12-14]
- `[EV]` **Check R-RUN-1 (`gh run list --workflow release.yml`, limit 5)**: last 5 completed runs all `success` on `main` push — 49394309588 (2026-12-14T21:13:50Z, 4m34s), 49349371809 (17:34:26Z), 49295994653 (13:21:29Z), 49193798663 (01:45:26Z), 49164671261 (2026-12-13T21:13:58Z). Confidence: high as run-list snapshot. [source: observed 2026-12-14 via gh]
- `[EV]` **Check R-RUN-2 (`gh run list`, limit 5)**: recent "MDMV satellite CI" runs observed in_progress/success on 2026-12-14 (e.g. 49413452919, 49413398068, 49411462337 completed success). Workflow-internal stage list was **not** enumerated in this axis — see §c. Confidence: high for the run rows only. [source: observed 2026-12-14 via gh]

### Cadence interpretation
- `[INF]` The `0.0.x-alpha` cadence observed 2026-12-05→2026-12-14 is **event-driven bursts tied to `main` merges** (R-RUN-1 timestamps precede each same-day release; C-RELW-1 trigger is push-to-main), not a calendar cadence (e.g. weekly/monthly). Four alphas share 2026-12-14. Confidence: medium-high. [source: `CHANGELOG.md:3-23`, `.github/workflows/release.yml:4-6`, R-REL-1/R-RUN-1]
- `[INF]` A README may safely say "current release line is alpha/prerelease (`v0.0.9-alpha`, `.deb`+`.rpm`)" and may name the gates above. Anything stronger ("stable", "production-ready") contradicts the prerelease flag + `-alpha` version. Confidence: high.

## (c) `[NV]` — must NOT be asserted from the checks above

- `[NV]` **Users / installs / downloads**: no user, install-base, or download telemetry was verified in this axis. Stars/forks/watchers (R-REPO-2) are GitHub counters at a snapshot instant, not users. Do not print an aggregate health/popularity score, star count as adoption proof, or "trusted by N users". Confidence: high that these checks do not support such claims.
- `[NV]` **"Actively maintained / long-term support / SLA / support window"**: recent `pushed_at` (R-REPO-2) and burst releases (R-REL-1) are dated observations, not a maintenance commitment. No support policy was checked. Do not promise response times or an LTS line.
- `[NV]` **Stable/production status**: every observed product release is Pre-release (R-REL-1, R-REL-2) and versioned `-alpha` (C-VER-1). "Stable release" would be fabrication against these primaries.
- `[NV]` **Legal conclusions**: AGPL-3.0 (this repo) vs MIT (upstream rclone, R-LIC-2/3) are separate projects/licenses. License-compatibility for a combined/distributed work, trademark use of "rclone", and any "covered by AGPL" statement about upstream rclone were **not** legally verified here — do not assert them; phrase as two separate facts or omit. This file is not legal advice.
- `[NV]` **Other platforms/formats**: AppImage, Windows, macOS, ARM builds, signed/notarized packages — not in `targets: ["deb","rpm"]` (C-VER-1) and not in observed assets (R-REL-2, amd64/x86_64 only). Absence here is `[NV]`, not proof of impossibility — simply not claimable.
- `[NV]` **Full CI stage list**: `.github/workflows/ci.yml` internals and the "MDMV satellite CI" definition were not enumerated primary in this axis (only run rows R-RUN-2). Name only the gates actually read: `verify.sh` stages (C-GATE-1/2), `docs_gates.sh` checks, and `release.yml` per-format gate (C-RELW-3). Do not claim "`verify.sh` verifies the Tauri crate" (C-GATE-3).
- `[NV]` **Contributors/community health**: no contributor count is asserted (an API probe was taken but not validated as a method in this axis); `open_issues_count: 104` (R-REPO-2) mixes issues+PRs per GitHub semantics and must not be restated as "104 bugs" or a health score.
- `[NV]` **Future cadence**: no promise of release frequency, next version, or dates is supported; observed pattern is merge-triggered (C-RELW-1, `[INF]` above).

## Citable-without-fabrication summary (facts only)

- This repo: AGPL-3.0 (`LICENSE:1-2`, R-LIC-1). Upstream rclone: MIT (`COPYING`, Copyright 2012 Nick Craig-Wood, R-LIC-2/3) — separate license, separate project.
- Current version `0.0.9-alpha`, prerelease, assets `.deb` (amd64) + `.rpm` (x86_64) on tag `v0.0.9-alpha` published 2026-12-14T21:18:17Z (C-VER-1, R-REL-2).
- Release mechanism: push to `main` → read version from `tauri.conf.json` → per-format `.deb`/`.rpm` asset gate (build before create) → create prerelease if `-alpha/-beta/-rc` → upload missing format only (C-RELW-1…5).
- Named local gates: fmt/clippy/nextest/deny/audit + pinned 34-test Python suite + docs gates + npm check/unit/e2e + secrets scan (`verify.sh:5-36`, `docs_gates.sh:6-9`), with the Tauri-crate caveat (C-GATE-3).
