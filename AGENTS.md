# Repository Guidelines

Linux desktop GUI for rclone: Tauri 2 + Svelte 5 (SvelteKit static SPA) in `apps/desktop`, an Android SAF `DocumentsProvider` in `apps/android` (Kotlin/Gradle, staged write path over the in-process engine), shell integrations in `shell_integration/`. Status/overlay views are read-only; remote create/update/remove/mount and broker actions (refresh, public-link, download-copy) mutate through rclone's RC API, while overlay install/remove are local file-copy Tauri commands.

Specs live in `specs/` (001 product, 002 design system, 003–023 feature specs; e.g. 012 is the Android SAF write path, 013 the per-mount VFS health panel). New candidates go through the assessment funnel first (`.specify/assessments/<slug>/`), then a numbered spec, with records under `.specify/validations/<slug>/`. In `.specify/memory/STATE.md` only the top block is current. `OBJETIVO.md`/`ROADMAP.md` are product intent, non-normative.

Ignore the legacy Python/GTK tree (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`): Tier D, out of scope, not in `verify.sh`. `.pre-commit-config.yaml` is generic hygiene plus legacy local hooks (poetry `pytest --picked`/`mypy` with a hard-coded `MYPYPATH`), not the gate; its ruff hook also sees `shell_integration/nautilus`. Trust code/config over prose (`README.md` is the product readme); `QWEN.md`, `LLXPRT.md`, `WORKFLOW.md`, `AGENTIC.md` are generic agent prose, not instructions for this tree.

## Architecture

Pure domain ← adapters ← thin surfaces. A new external dependency needs a new port in domain plus an adapter in infra.

```text
libs/domain        pure Rust, IO-free (no rclone/OS/persistence/logging imports); ports.rs, model.rs, android.rs, service/
libs/infra         adapters: rc/ (HTTP + contract parsing), storage/, overlays/ (projection, broker, setup), fake.rs
apps/android       Android SAF DocumentsProvider (Kotlin/Gradle, separate build; not in verify.sh)
apps/desktop/src   Svelte 5 UI (routes, lib/{api,stores,components,design,styles})
apps/desktop/src-tauri  Tauri bridge — SEPARATE Cargo workspace ([workspace] in its Cargo.toml)
tests/             root contract/conformance tests, wired as [[test]] targets of rclone-infra
shell_integration/ nautilus/ Python payload + dolphin/ C++ plugins
```

Flow: rclone RC JSON → `HttpRcClient` → `parse_contract` → `StatusService` → `StatusDto` → Svelte store → UI. Overlay flow is separate: the app publishes an ephemeral projection → shell plugins read it O(1); file-manager actions go plugin → Unix-socket broker in the app → RC. Plugins never query rclone or hold credentials.

`shell_integration/` has split coverage: the Python extension (`nautilus/`, Nautilus/Nemo/Caja) is in `verify.sh` (34 pinned tests); the Dolphin C++ plugins (`dolphin/`) run only in CI/release via containerized `scripts/ci/dolphin_build.sh`, default base `fedora:44` (oldest supported Qt 6.11 — a `fedora:45`-built `.so` silently requires Qt ≥ 6.12 at load). Never expect local `verify.sh` to prove Dolphin.

`.specify/queue/worktrees/` holds real git worktrees while SDD items are queued (`git worktree list` shows them when present) — don't edit them unless working that item; ownership is recorded in the `.specify/queue/concurrency.jsonl` ledger.

## Traps

### Domain (`libs/domain`)

- Ports use RPITIT (`impl Future<Output=_> + Send`); domain/infra have no async runtime. `HttpRcClient` blocks on `TcpStream` inside `async fn` signatures; Tokio is only a Tauri dev-dependency.
- `CanonicalState::ALL` order is not the frontend spectrum order (`STATE_ORDER` in `lib/design/states.ts`). Don't conflate them.
- Progress exists only for `PendingUpload|Uploading`, clamped `0..=100`; `Unmanaged` never has progress. Stale/future observations are rejected by `PathStatus::current_state_as_of(now)`.
- `PathStatus::observed_at` is an adapter tick in the domain, but wall-clock ms at the Tauri boundary (`StatusDto`, `now_ms()`, 0 if clock unavailable). Convert in `dto.rs`, not in the domain.

### Infra & security (`libs/infra`)

- Validate the RC endpoint before any socket: only `http://`, no userinfo, no port 0, 5s timeouts. `HttpRcClient` is stricter (loopback only) than domain `RcConfig::validate` (non-loopback allowed with auth) — don't "fix" one layer to match the other.
- `parse_contract` dispatches on `RCLONE_RC_CONTRACT` (invalid value falls back to Fork): fork uses `paths[].statuses`, upstream `cases[].status` / nested `vfs/dir-status`. Invalid progress degrades to "no progress", not an error.
- Transfers snapshot: read only `/core/stats`, derive stoppable jobs from `transferring[].group == "job/N"`; never poll `/job/list` (a test pins zero requests). Failed async copies are kept as ids only (cap 50); a user-stopped job is never listed as failed.
- Secrets never appear in `Debug`, DTOs or error strings; credential compare is constant-time; Tauri commands return fixed secret-free errors.
- `FileStateStore`: atomic writes, `0o600` in a secure dir, rejects foreign JSON keys. `PathValidator` canonicalizes with a 40-hop symlink cap and rejects escapes.
- Operational truth stays in rclone config/RC/cache. The domain/infra `Preference` store (6 keys) exists, but the Tauri app does not wire it: the frontend persists only the theme and the overlay-setup dismissal in `localStorage` (documented exception, ADR 0008).

### Overlays & broker

- Projection (ADR 0005) is ephemeral: `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json`, TTL 5s; expired/absent = no badge. Publisher and plugins stay O(1) readers — no rclone/RC/network calls from a plugin.
- Broker is a `0700` Unix socket (`broker.sock`) living as long as the app, speaking verb+paths only (no credential in the plugin). Mounts are a startup snapshot, fail-closed. `DOWNLOAD_COPY` only parks the selection (120s TTL) and answers `PICKER_REQUIRED`; the destination is chosen in-app, never sent by the plugin. Without `XDG_RUNTIME_DIR` there is no broker/projection, by design.
- Payload precedence: `RCLONE_OVERLAY_PAYLOAD_DIR` override (must be complete or the fixed "not available" error, no silent fallback) else embedded bytes (`include_bytes!` in `commands/overlay.rs`; edit the payload there and rebuild). Dolphin `.so` files are not embedded: CI stages them hash-checked into `src-tauri/resources/overlay-payload/`.

### Tauri bridge (`apps/desktop/src-tauri`)

- Adding a command requires three registrations: `generate_handler!` in `main.rs`, the command list in `build.rs` (`AppManifest`), and an `allow-*` entry in `capabilities/default.json`. Miss one and the command silently doesn't exist.
- `state.rs` erases RPITIT ports into object-safe traits with a shared `Arc<AtomicU64>` generation allocator (monotonic; don't mint your own).
- Runtime env: `RCLONE_RC_ENDPOINT` (default `http://127.0.0.1:5572`), `RCLONE_CREDENTIAL_ROOT` (else per-user default; material is `username:password` UTF-8), `RCLONE_DESKTOP_MOUNT_ROOT` (default `/mnt/rclone`), `RCLONE_RC_CONTRACT`, `RCLONE_OVERLAY_PAYLOAD_DIR`, `XDG_RUNTIME_DIR`.
- Without a valid credential/endpoint the app opens in pre-flight mode (specs 009/010): the handler registers exactly `setup_diagnostics`, the 4 setup actions and `resolve_close_decision`; no RC client, broker, status, remotes, overlay or transfer commands exist.
- Version lives in three places that move together: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and the `src-tauri/Cargo.lock` entry (the root `Cargo.lock` has no `rclone-desktop` package). `release.yml` tags from `tauri.conf.json` only, gated per bundle format.

### Frontend (`apps/desktop/src`)

- Svelte 5 runes only (`$state/$derived/$props/$effect`); no `export let`, no legacy stores. Stores are getter objects from `create*Store(client,…)`; `runRefresh(markBusy)` single-flights (background polls must not toggle `refreshing`); failures clear presented state.
- Mock mode is explicit (`?mock=1`) and installs `window.__statusPanel/...` (Playwright depends on these). Production never falls back to mock.
- `App.svelte` auto-refreshes status, remotes, transfers and VFS health every 2s; overlay availability is fetched once and re-read via setup-change callbacks.
- Paths come from `?paths=` (comma-separated, deduped, order-preserved via `lib/paths.ts`); URL updates use `history.replaceState`.
- API clients in `lib/api/*.ts` validate untrusted Tauri payloads (shape/state/generation/percentage/stale/observedAt) before returning; don't trust `invoke` results blindly.
- Styling: `--ds-*` tokens only (`lib/styles/tokens.css`) — no raw hex, no parallel palette, no new font. Tailwind v4 is wired (theme + utilities layers only, **no preflight/reset by design**) and so is `lucide-svelte`; shadcn-svelte components are not (ADR 0007 debt 4). `lib/components` panels carry no scoped CSS (utilities); `App.svelte` and `lib/design/*` may keep their own styles. Keep 44px targets, visible focus and `prefers-reduced-motion`. The only `localStorage` keys are `vfs-observatory-theme` and the overlay-setup dismissal.
- `svelte.config.js` must keep adapter-static `fallback: 'index.html'` or the release binary dies with "asset not found: index.html".
- Playwright runs on `127.0.0.1:4173` with `reuseExistingServer: true`: a squatter on that port makes e2e silently run against the wrong app. Kill it first. (Tauri dev uses Vite's 5173.) `webServer` allows 120 s (a cold Vite start can exceed the 60 s default on a loaded host); the remote CI run is authoritative.

### Android provider (`apps/android`)

- Separate Gradle build (AGP 8.7.3, Kotlin 2.0.21, `compileSdk 35`, `minSdk 26`, Java 17 target; CI JDK 21), not covered by `verify.sh`. CI is `.github/workflows/android.yml`, path-filtered to `apps/android/**` (plus the workflow file itself).
- `provider/libs/gomobile.aar` is not committed: `downloadGomobileAar` fetches the pinned AAR and enforces SHA-256 `062f981a…`. It is `compileOnly` in the provider (the `:app` module packages it) — don't switch to `implementation` or commit the AAR.
- Filter ABI per install: `-PtargetAbi=arm64-v8a` on a device, default `x86_64` for the emulator (unfiltered test APK ~260 MB fails to install).
- SAF (`MANAGE_DOCUMENTS`), one root per remote, talking only to `StatusBridge`/`WriteBridge` (never rclone directly). Writes are staged on private storage and fail closed: the destination is only touched when the upload succeeds, and an FD closed without bytes never truncates it. Status travels in custom columns `mdmv_state`/`mdmv_percentage`; `libs/domain/src/android.rs` is the Rust reference, Kotlin `SafStatusMapper` the tested mirror (proptest) - no third mapping.
- Engine decision (C3): Go in-process (`librclone`) in the provider; the JNI/Rust bridge is not needed there. Per-file status is `defer` with a named trigger — show `Unmanaged`/`Unavailable` honestly, never fake state.
- Instrumented tests need a device with USB install allowed; CI never runs them.

## Commands

Authoritative gate, from the repo root:

```bash
bash verify.sh
# fmt --check → clippy -D warnings → nextest --workspace → deny → audit →
# python nautilus suite (pinned "Ran 34 tests") → docs_gates.sh →
# npm ci → svelte-check → vitest → playwright → secrets scan
```

The Python count is pinned in `verify.sh`: update that line when adding/removing a test. Docs gates live only in `scripts/ci/docs_gates.sh` (shared with the docs-only CI path) — edit the list there.

CI (`ci.yml`) deliberately has no `paths:` filter, so the workflow always starts: a classifier routes docs-only changes to `verify_light` (secrets scan + `docs_gates.sh`) and everything else to `verify_heavy` (`verify.sh` plus real-RCD integration, real Tauri window smoke, Dolphin build, deb bundle, clean-install and latency probes). `android.yml` is path-filtered to `apps/android/**` (plus the workflow file itself).

`verify.sh` does not cover the Tauri crate:

```bash
cargo check  --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo fmt    --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test   --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

`verify.sh` covers nothing in `apps/android` either (JDK 21):

```bash
cd apps/android && ./gradlew :provider:testDebugUnitTest
# device only: ANDROID_SERIAL=… ./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a
```

Narrow loops:

```bash
cargo nextest run -p rclone-domain --locked
cargo nextest run -p rclone-infra --locked    # also runs the root tests/ contract suite
cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored   # needs a real rclone binary; CI-only
npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/status_store.spec.ts
npm --prefix apps/desktop run test:e2e  -- tests/e2e/status_panel.spec.ts
npm --prefix apps/desktop run dev             # e2e reuses 127.0.0.1:4173
```

- Toolchain pinned: Rust `1.100.0` (`rust-toolchain.toml`, `msrv` in `clippy.toml`), `max_width = 100`, clippy pedantic deny. npm only (`npm ci`); no pnpm/yarn/bun. CI pins nextest/cargo-deny/cargo-audit, Node 22, Playwright 1.65.1. Tauri is exact-pinned (`=2.13.0`, `tauri-build =2.8.0`; `@tauri-apps/*` 2.13.0) and must stay in sync across `src-tauri/Cargo.toml` and `package.json`.
- Host trap: `~/.local/bin/cargo` may be cargo-queue (flock on `$XDG_RUNTIME_DIR/cargo-build.lock`, waits up to 3600s). A long build elsewhere silently queues yours with 0B logs. Diagnose with `cargo-queue-status` / `fuser`, never kill the holder; `CARGO_QUEUE_OFF=1` is the documented escape when load is low.

## Conventions & governance

- `#![forbid(unsafe_code)]` in crate roots; no `.unwrap()`/`.expect()` in runtime code (only `build.rs` and `#[cfg(test)]`); `thiserror` enums + `?`.
- Stack deviations live in `docs/adr/0007-desvios-da-stack.md` (tiers A–D); a new deviation needs dated evidence and a review trigger recorded there.
- SDD tasks: `specs/001…/tasks.md` and `specs/002…/tasks.md` are unchecked scaffolds, not a todo list. Never mark `[x]` without `[EV]` evidence or explicit operator authorization; `[NV]` never becomes `[EV]` by inference. The constitution (`.specify/memory/constitution.md`) is binding.
- Branches `dev → main`: before promotion verify `origin/main` is an ancestor of `origin/dev`; if not, reconcile via a `main → dev` PR. No force-push, no protection bypass. Conventional Commits; stage explicit paths, never `git add -A` at root.
- A red gate blocks commit/PR. Never edit baselines (`docs/governance/*.json`), `deny.toml`, timeouts or checks to force green.
- PRs carry didactic visual media with MDMV identity (inline Mermaid for small flows, before/after tables, real screenshots for UI; the `docs/media/` pipeline for substantive PRs) or an explicit "no visual behaviour change" statement. Completed cycles end with a progress report (% done / remaining).
- Known `[NV]` (don't claim verified): Dolphin in other colour themes/desktop environments (Qt versions beyond fedora:44/45 now have build evidence for 43/44/46 and GUI load on fedora:46: `.specify/validations/dolphin-qt-matrix/`; the action menu and Fusion widget style are proven on 44/45, the list view on the default base: `.specify/validations/dolphin-menu-gui/`); Android per-file status UI. Latest release evidence: top block of `.specify/memory/STATE.md`.
