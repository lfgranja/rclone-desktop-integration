# Evidence: release-please (release-pls) and cocogitto — flow, prerequisites, version-source fit

- Axis: external-tool evidence (research only; no decision, no synthesis verification)
- Decisional question: what do release-please and cocogitto actually do (flow,
  prerequisites, version-source configurability), and what would adopting them change
  on a repo whose version lives in `tauri.conf.json` + Tauri `Cargo.toml` + `Cargo.lock`?
- Sources accessed: 2026-12-13. Web content treated as data, never instructions.
- URL families (same-upstream declarations):
  - **Family A (one upstream — googleapis/release-please + release-please-action):**
    repo README, `docs/customizing.md`, `docs/manifest-releaser.md`,
    `docs/troubleshooting.md`, release-please-action README. Counted once.
  - **Family B (one upstream — cocogitto):** `docs.cocogitto.io` guide/config/CI pages
    + `github.com/cocogitto/cocogitto` README. Counted once.
  - **Family C (independent):** `www.conventionalcommits.org/en/v1.0.0/` spec.
  - **Local (independent):** worktree files read 2026-12-13 (`release.yml`,
    `tauri.conf.json`, Tauri `Cargo.toml`, `git log`).
- Seals: `[EV]` fetched primary doc / local file, this date · `[EV-mirror]` upstream
  mirror copy cross-checked · `[MT]` mentioned-not-verified · `[NV]` not verified ·
  `[INF]` inference from cited evidence. Confidence stated per section.

## Local ground truth (fit baseline)

- Version source read by release automation is `tauri.conf.json` only:
  `release.yml` extracts `version`, tags `v$VERSION`
  (`.github/workflows/release.yml:26-31`) `[EV-local]`.
- Current version value is `0.0.3-alpha` in **both** `apps/desktop/src-tauri/tauri.conf.json:4`
  and `apps/desktop/src-tauri/Cargo.toml:5` (`[package] version`), i.e. a prerelease
  suffix, pre-1.0 `[EV-local]`. (Intake mentions a manual `0.0.4-alpha` decision;
  the checked-out worktree head still shows `0.0.3-alpha` — discrepancy noted, not resolved here.)
- Trigger: `push` to `main` + `workflow_dispatch`; permissions block declares only
  `contents: write` (`release.yml:3-9`) `[EV-local]`. Release creation is gated on the
  `.deb` asset being absent; Dolphin build + deb build run **before** `gh release create`;
  `-alpha/-beta/-rc` versions get `--prerelease` (`release.yml:149-157`) `[EV-local]`.
- The Tauri crate is in a subdirectory with its own `[workspace]` (`Cargo.toml:1`);
  there are two lockfiles (`Cargo.lock` at root and `apps/desktop/src-tauri/Cargo.lock`) `[EV-local]`.
- History is merge-commit based: recent `git log` is dominated by
  `Merge pull request #…`, interleaved with conventional branch commits
  (`feat(parity): …`, `docs(roadmap): …`) `[EV-local, 2026-12-13]`.
- No `cog.toml`, `release-please-config.json`, or `.release-please-manifest.json` exists;
  `CHANGELOG.md` exists at root `[EV-local]`.

## 1. release-please: the Release-PR flow (Family A) `[EV]`, confidence high

- Release Please "automates CHANGELOG generation, the creation of GitHub releases, and
  version bumps" by parsing Conventional Commit history; it "does not handle publication
  to package managers or handle complex branch management" (README).
- It **maintains an open Release PR** kept up to date as work merges to the default branch.
- On merging the Release PR it: (1) updates the changelog and other version files,
  (2) tags the commit, (3) creates a GitHub Release from the tag. Labels track lifecycle:
  `autorelease: pending` → `autorelease: tagged` (published is a suggested convention,
  not auto-applied).
- So the tag/release point is **the merge of the Release PR**, not the merge that
  originally landed the feature (`dev → main` promotion in this repo) `[INF from flow]`.
- Forced version: a commit body containing `Release-As: x.x.x` (case-insensitive) makes
  the next Release PR propose that exact version (README).
- PR-body commit override `BEGIN_COMMIT_OVERRIDE … END_COMMIT_OVERRIDE` can rewrite
  merged-commit messages for notes, but "will not work with plain merges" (README).

## 2. release-please: version math and releasable filtering → NC-1 leg `[EV]`, confidence high

- Default versioning strategy: breaking change → major, `feat:` → minor, `fix:` → patch
  (README; `customizing.md` "Versioning Strategies"). Alternatives documented:
  `always-bump-patch/minor/major`, `service-pack`, `prerelease` (see §4).
- Releasable units (README, "Release Please bot does not create a release PR", Step 1):
  a commit with prefix **`feat`, `fix`, or `deps`** since the last release.
  "A `chore` or `build` commit is not a releasable unit." Some languages add prefixes
  (e.g. `docs` releasable for Java/Python); the `rust` strategy's unit list is not
  separately enumerated in the fetched docs `[NV]`.
- Consequence for NC-1: **release-please does not release on every merge.** A
  docs/chore-only merge to `main` produces no Release PR `[EV]`; the PR appears only
  once a releasable unit lands, and accumulates until a human merges it.

## 3. release-please: version-source configurability → NC-3 leg (external feasibility)

### 3a. Rust strategy + manifest `[EV]`, confidence high for existence, medium for this layout

- `rust` is a supported release type: "A Rust repository, with a Cargo.toml (either as a
  crate or workspace) and a CHANGELOG.md" (README table; action README).
- Workspaces complicate it: README notes workspaces require a manifest-driven release
  plus the `cargo-workspace` plugin. `manifest-releaser.md` describes that plugin as
  building the crate dependency graph, bumping dependents, and **updating the cargo
  lockfile**; standalone rust releaser is "not recommended" for monorepos in favour of
  manifest + plugin.
- `[NV]` whether the subdir Tauri workspace (`apps/desktop/src-tauri/`, own `[workspace]`,
  two lockfiles in this repo) works via manifest `packages` path keying without a probe;
  fetched docs do not cover this exact layout. A search snippet flagged an open issue
  about `cargo-workspace` and `Cargo.toml` outside repo root (issue #2589) — `[MT]`,
  not verified against primary docs.

### 3b. Non-standard files: `extra-files` (no `version-paths` found) `[EV]`

- Searched `customizing.md`, `manifest-releaser.md`, and the action README (2026-12-13):
  the documented mechanism for arbitrary version files is **`extra-files`**, in per-package
  or top-level manifest config. **Absence scoped:** no `version-paths` option was found in
  those sources on this date `[NV]` for any other/older naming.
- JSON: GenericJson updater updates a named field via `jsonpath`, e.g.
  `{"type":"json","path":"path/to/file.json","jsonpath":"$.json.path.to.field"}`.
  For `.json` files the `version` property is updated by default. `tauri.conf.json`'s
  top-level `version` is therefore expressible as `$.version` `[EV mechanism; INF fit]`.
- TOML: GenericToml updater likewise takes `jsonpath`; `.toml` default is the `version`
  property. Generic (annotation-based, `x-release-please-version`) updater also exists.
- Monorepo/path strategies: manifest config keys packages by directory relative to repo
  root (`.` = root, "create a release when any changes are made"); `path` limits commits
  considered to those touching that path; `linked-versions` plugin can force a group of
  components to the same highest version (relevant to keeping `Cargo.toml` and
  `tauri.conf.json` in lockstep, if modelled as two components) `[EV]`.
- Previous-release discovery: manifest mode reads `.release-please-manifest.json`
  (highly advised); non-manifest mode scans recent commits/releases/tags and is
  "fragile" (troubleshooting.md) `[EV]`.

### 3c. Prerelease / pre-major handling `[EV]`, confidence high

- Manifest options documented: `bump-minor-pre-major` (breaking bumps minor when
  version < 1.0.0) and `bump-patch-for-minor-pre-major` (`feat` bumps patch pre-1.0);
  both default `false` (manifest-releaser.md).
- `prerelease` versioning strategy bumps an existing prerelease number or applies the
  configured prerelease type; a prerelease version is created **only if `prerelease: true`**
  (default false), together with `prerelease-type` (e.g. `beta`). `draft`/`make-latest`/
  `force-tag-creation` options also documented there `[EV]`.
- `[INF]` Nothing in the fetched docs auto-continues this repo's current `-alpha` suffix
  semantics; `0.0.3-alpha → next` requires an explicit prerelease/pre-major configuration
  choice, and must be reconciled with `release.yml`'s own `-alpha*` prerelease-flag logic.

## 4. release-please: App vs Action, tokens, permissions `[EV]`, confidence high/medium

- Recommended deployment is the GitHub Action (`googleapis/release-please-action@v4`),
  triggered `on push branches: [main]`; advanced config uses manifest files
  (`config-file`, `manifest-file` inputs) (action README) `[EV]`.
- The main README still addresses "GitHub application users" separately (e.g.
  `release-please:force-run` label for app users vs re-running the workflow for action
  users) `[EV]`. **Absence scoped:** fetched docs do not detail App install/permissions
  differences beyond that; App-vs-Action behavioural deltas beyond token identity are `[NV]`.
- Workflow permissions required by the action: `contents: write`, `issues: write`,
  `pull-requests: write`, plus the repo setting "Allow GitHub Actions to create and
  approve pull requests" (action README) `[EV]`. The repo's current `release.yml`
  declares only `contents: write` `[EV-local]` — insufficient as-is `[INF]`.
- Token caveat `[EV]`: resources created with the default `GITHUB_TOKEN` (tag, Release PR)
  **do not trigger subsequent workflow runs**, and `release.created` workflows won't run.
  The action README therefore recommends a PAT secret if CI must run on Release PRs /
  trigger follow-on builds. Direct implication: with default token, a release-please-created
  tag would not by itself re-trigger this repo's push-to-main `release.yml` `[INF]`.

## 5. cocogitto (cog): enforcement, bump, monorepo (Family B) `[EV]`, confidence high

- Self-description: "CLI and GitOps toolbox for the Conventional Commits and Semver
  specifications"; non-goals include not being a git replacement and not supporting other
  commit conventions/workflows (repo README).
- Enforcement surfaces:
  - `cog verify` — checks a single message string/file/stdin against the spec (sandbox;
    creates no commit) (guide/verify).
  - `cog check` — checks commit **history**; `--from-latest-tag` limits to commits since
    the latest tag (guide/check). This is the history-wide analogue of commitlint.
  - `cog commit` — creates conventional commits; git hooks supportable via `cog.toml`
    `[git_hooks.*]` (config reference).
  - GitHub Action `cocogitto/cocogitto-action@v3`: default `cog check` (needs
    `fetch-depth: 0`); `check-latest-tag-only` option; `release: true` runs `cog bump --auto`
    with configurable `git-user`/`git-user-email` (ci_cd/action).
  - GitHub Bot app: comments a status check on PRs against the spec (ci_cd/bot) `[EV]`.
- `cog bump` flow (guide/bump; README): (1) calculate next version from commits since
  latest semver tag, (2) run pre-bump hooks, (3) append changelog, (4) create a **version
  commit**, (5) create a **git tag on that commit**, (6) run post-bump hooks. Dry-run
  (`--dry-run --auto`) prints only the next version — scriptable in shell/CI `[EV]`.
- Auto-bump triggers by default: `fix:` → patch, `feat:` → minor, breaking (`!` or
  `BREAKING CHANGE:` footer, any type) → major; other types configurable via `[commit_types]`
  (`bump_minor`/`bump_patch` flags) `[EV]`. Manual flags: `--major/--minor/--patch/--version`,
  plus `--pre`/`--build` metadata.
- Pre-1.0: "`cog bump --auto` treats `0.y.z` versions specially, i.e. it will never do an
  auto bump to the `1.0.0` version, even if there are breaking changes" (guide/bump) `[EV]`.
- Version files are **not** a native config concept in the fetched docs — absence scoped
  to guide/bump, guide/recipes, guide/monorepo, reference/config (searched 2026-12-13):
  mutating manifests is done by **pre-bump/pre-package bump hooks** (arbitrary shell with
  `{{version}}`/`{{latest}}` templating). Documented recipes: Cargo library
  (`cargo set-version {{version}}`) and Cargo executable (additionally `cargo check` +
  stage `Cargo.lock`) (guide/recipes). No built-in `tauri.conf.json` updater exists in `[EV]`
  fetched material; syncing it would be a custom hook (e.g. a JSON edit command) `[INF]`.
  Pre-bump hook failure aborts and stashes changes; post-bump hooks have **no rollback**
  ("leave the repository in an undefined state") `[EV]` (guide/bump).
- Monorepo: `[packages]` in `cog.toml` (path, `public_api`, `bump_order`, per-package
  hooks); `--auto` bumps changed packages + a global tag, appending per-package and
  global changelogs; dependency resolvers (Cargo/Maven/Npm) order bumps topologically
  (guide/monorepo; guide/bump "Monorepo Dependency Resolution") `[EV]`.
- Branch gating: `branch_whitelist` glob list restricts which branches may bump
  (e.g. `main`, `release/**`) `[EV]` (config reference; guide/bump).
- Push-back requirement: bump creates a commit+tag locally; documented post-bump
  examples push both (`git push`, `git push origin {{version}}`) `[EV]` (guide/recipes).
  In CI this needs write credentials in the checkout (guide shows an SSH service-account
  key pattern) `[EV]` — interplay with protected-branch bot-push rules is `[NV]`.

## 6. cocogitto: what counts as releasable → NC-1 leg `[EV]/[NV]`

- Only `fix`/`feat`/breaking trigger auto bumps by default; the guide's example logs
  "Skipping irrelevant commits: docs: 1" yet still lands a bump because feat/fix commits
  exist (guide/bump) `[EV]`. Other types can be opted in via `[commit_types]`.
- `[NV]` Fetched cocogitto docs do not state what `cog bump --auto` does when **zero**
  releasable commits exist (error vs no-op) — searched guide/bump, ci_cd/action,
  2026-12-13. Either way, "release on every merge" is not the documented semantics:
  the trigger set is commit-type-filtered `[INF]`.

## 7. cocogitto vs release-please: positioning and complementarity

- **Absence scoped:** no fetched cocogitto page (README, guide, CI pages, searched
  2026-12-13) mentions or positions against release-please `[NV]`. The cocogitto README
  "Similar projects" list names git-cliff, convco, koji, semantic-release, commitlint,
  cargo-smart-release — release-please is not listed `[EV]`.
- `[INF]` from the two flows: they are **alternatives for the bump/tag/changelog step**
  (release-please: PR-mediated, GitHub-native tagging on PR merge; cocogitto:
  commit+tag created directly by `cog bump`, push-back required), and **complementary
  only in a split of duties** — e.g. cog restricted to `check`/`commit` enforcement while
  release-please owns version/changelog/tag. Running both bumpers would double-own
  version, changelog, and tag `[INF]`. (Destination suggestion only; not a decision.)

## 8. Fit limits: what neither tool does `[EV]`, confidence high

- Neither builds release **assets**: release-please "does not handle publication to
  package managers" (Family A README); cocogitto's own GitHub-Release example delegates
  release creation to a separate `softprops/action-gh-release` step after `cog bump`
  (Family B ci_cd/action) `[EV]`. This repo's Dolphin `.so` staging, sha256 checks, and
  `tauri build --bundles deb` would remain workflow steps.
- Release-please supports attaching artifacts via its outputs (`release_created`,
  `tag_name`, …) + `gh release upload` in a following step (action README) `[EV]` —
  i.e. the asset build is a downstream step gated on `release_created`, not part of the tool.
- Squash vs merge commits (Family A): "Both squash-merge and merge commits work with
  Release PRs" but squash is "highly recommend[ed]" for linear history, bisectability,
  and changelog hygiene (intermediate within-PR fixes are irrelevant on main) `[EV]`.
  Family B config reference lists `ignore_merge_commits` (default shown `false`) `[EV]`;
  merge-commit subjects like `Merge pull request #496 …` are not conventional commits,
  so history checks need that setting and/or `--from-latest-tag` scoping `[INF]`.
- Conventional Commits spec (Family C): only `fix`→PATCH, `feat`→MINOR,
  BREAKING→MAJOR carry SemVer meaning; other types have "no implicit effect in Semantic
  Versioning (unless they include a BREAKING CHANGE)"; non-conforming commits are simply
  "missed by tools that are based on the spec" `[EV]`.

## 9. NC answers (evidence legs only — suggested destinations, no decision)

### NC-1 — "every merge" vs releasable-only
- release-please: releasable-only (`feat`/`fix`/`deps`; chore/build/docs excluded by
  default, per §2) + a human merges the Release PR to tag `[EV]`.
- cocogitto: `fix`/`feat`/breaking-triggered auto bump; other types opt-in via
  `[commit_types]`; zero-releasable behaviour undocumented in fetched docs `[EV]/[NV]`.
- Applying either tool therefore **narrows** the intake premise: docs-only or
  chore-only promotions to `main` would not produce a release under default configs `[INF]`.
- *Suggested destination:* operator clarification recorded against NC-1 in the assess
  synthesis (define the releasable policy explicitly); if adopted, encode it in
  `release-please-config.json` `changelog-sections`/units or `cog.toml [commit_types]`.

### NC-3 — external feasibility of current version sources
- `tauri.conf.json` (`$.version`): bumpable by release-please via `extra-files`
  GenericJson `[EV mechanism]`; **not** bumpable by cocogitto natively — custom
  pre-bump hook required `[EV absence scoped]`.
- Tauri `Cargo.toml` package version: release-please has a native `rust` strategy
  (+ manifest/`cargo-workspace` for workspaces, lockfile updated by the plugin) `[EV]`;
  cocogitto bumps it only via hook recipes (`cargo set-version` + lockfile staging) `[EV]`.
- `Cargo.lock`: release-please plugin documents lockfile updates for cargo workspaces;
  which of this repo's two lockfiles a subdir-package config would update is `[NV]`.
- Prerelease `0.0.3-alpha` + pre-1.0: both tools expose explicit knobs
  (release-please `prerelease`/`bump-*-pre-major`; cog `--pre` + never-auto-1.0.0 rule),
  but neither preserves the current manual `-alpha` convention by default `[EV]/[INF]`.
- *Suggested destination:* a scoped dry-run probe task (release-please `--dry-run` CLI
  or `cog bump --dry-run --auto` on a test branch) under the plan/spec for whichever
  tool the decision picks — to verify subdir-workspace + dual-lockfile + JSON sync
  behaviour before any canonical config lands. Not verified here `[NV]`.

## 10. Evidence Against the Idea (strongest documented misfits)

1. **Premise mismatch (both tools):** "a release at every merge to `main`" contradicts
   the documented releasable-unit filtering — chore/build/docs merges produce nothing
   under defaults `[EV]` (§2, §6, Family C).
2. **Extra human gate (release-please):** tagging waits on merging the Release PR;
   automation shifts the manual step rather than removing it, and interleaves a bot PR
   with the human-gated `dev → main` promotion `[EV flow; INF conflict]`.
3. **Push-back/credentials (cocogitto):** `cog bump` mints commit+tag locally and
   documented flows push them back; needs write credentials and is exposed to
   branch-protection/bot-push constraints, plus no-rollback post-bump failures `[EV]/[NV]` (§5).
4. **Token that doesn't trigger builds (release-please Action):** default `GITHUB_TOKEN`
   artifacts trigger no follow-on workflows — the current `release.yml` deb build would
   not auto-run from a bot-created tag without a PAT/App token `[EV]` (§4).
5. **Permissions uplift:** release-please needs `issues: write` + `pull-requests: write`
   + the Actions PR-creation repo setting, none present today (only `contents: write`) `[EV]`.
6. **Merge-commit history friction:** this repo merges with merge commits; release-please
   strongly recommends squash (override tooling breaks on plain merges) and cocogitto
   history checks must ignore merge commits / scope from latest tag or the existing
   history fails `cog check` `[EV]/[EV-local]/[INF]` (§8).
7. **Dual lockfiles + subdir workspace:** the documented rust-workspace path is the
   most complex configuration surface and its behaviour on this exact layout is
   unverified `[NV]` (§3a, §9 NC-3).
8. **Double-ownership if both adopted for bumping:** both tools compute version,
   changelog, and tags; using both as bumpers conflicts — only a check-only cog +
   release-please bumper split is coherent `[INF]` (§7).
9. **Asset build remains:** `.deb` + Dolphin payload staging stay custom workflow
   steps gated on release outputs; neither tool replaces `release.yml`'s core `[EV]` (§8).

## 11. Sources searched (2026-12-13)

| Source | Family | Used for |
|---|---|---|
| github.com/googleapis/release-please (README) | A | flow, units, squash guidance, override, rust type |
| …/blob/main/docs/customizing.md (+ raw mirror) | A | strategies, `extra-files` JSON/TOML/XML/YAML, prerelease strategy |
| …/blob/main/docs/manifest-releaser.md | A | manifest, plugins, pre-major/prerelease options |
| …/blob/main/docs/troubleshooting.md | A | previous-release discovery |
| github.com/googleapis/release-please-action (README) | A | Action inputs, permissions, token caveat, outputs, prerequisites |
| docs.cocogitto.io/guide/bump.html | B | bump flow, triggers, hooks, 0.y.z rule, profiles |
| docs.cocogitto.io/guide/check.html, verify.html | B | `cog check` vs `cog verify` |
| docs.cocogitto.io/guide/monorepo.html, recipes.html | B | packages, Cargo hook recipes |
| docs.cocogitto.io/ci_cd/action.html, bot.html | B | action/bot surfaces, credentials pattern |
| docs.cocogitto.io/reference/config.html | B | `ignore_merge_commits`, `branch_whitelist`, `[commit_types]` |
| github.com/cocogitto/cocogitto (README) | B | positioning, similar-projects list (absence) |
| www.conventionalcommits.org/en/v1.0.0/ | C | SemVer mapping, non-conforming commits missed |
| Local: release.yml, tauri.conf.json, Cargo.toml, git log | local | §Local ground truth |

Absences are scoped to the sources above as of 2026-12-13: `version-paths` naming in
Family A; zero-releasable `cog bump --auto` behaviour and any cocogitto↔release-please
positioning in Family B; App-vs-Action deltas beyond token identity in Family A.
