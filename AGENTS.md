# Repository Guidelines — rclone-desktop-integration

Linux desktop GUI for rclone (Tauri 2 + Svelte 5, SvelteKit static SPA) plus a read-only Android SAF `DocumentsProvider` (`apps/android/`, Kotlin/Gradle). Status/overlay views are read-only; remote create/update/remove/mount and broker actions (refresh, public-link, download-copy; specs 005–006) mutate through the RC API, while overlay install/remove are local file-copy Tauri commands. Spec map: `001` product, `002` design-system ("VFS Observatory"; the `/design-system` route is the living guide), `003` overlay Python delivery, `004` Nautilus emblems, `005` drive parity, `006` max parity (closed 12/12), `007` platform installers (`.deb`+`.rpm`, per-format gate), `008` README rewrite, `009` first-run diagnostics (pre-flight panel), `010` zero-terminal setup (pre-flight setup actions: provision/credential/daemon). Android SAF work is assessment-driven (`.specify/assessments/android-*` + `.specify/validations/android-*`), not a numbered spec. `OBJETIVO.md` + `ROADMAP.md` are product intent/current state (non-normative, below the constitution); in `.specify/memory/STATE.md` only the top block is current.

- **Ignore the Python/GTK legacy tree** (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`): Tier D (ADR 0004), out of scope, not in `verify.sh`. `.pre-commit-config.yaml` hooks target that tree only, not the Rust/Svelte gate. Trust code/config over prose (`README.md` is the product readme since cycle 179); `QWEN.md`, `LLXPRT.md` and `WORKFLOW.md` are tracked legacy/generic prose (Python era) — not instructions for this tree.
- `shell_integration/` is **shipped Tier A, split coverage**: the Python extension (`nautilus/`, Nautilus/Nemo/Caja) *is* in `verify.sh` (34 pinned tests); the Dolphin C++ plugins (`dolphin/`) run only in CI/release via containerized `scripts/ci/dolphin_build.sh`, then hash-check (`sha256sum -c`) and stage into both bundles. Container base defaults to `fedora:44`, the oldest supported Qt 6.11 — a `fedora:45`-built `.so` silently requires Qt ≥6.12 at load. `shell_integration/dolphin/README.md` still calls the plugins an unpackaged spike and its CMake project was never configured on this host (`[NV]`; host builds use direct `moc`+`g++`) — trust `release.yml`/`dolphin_build.sh`. Never expect local `verify.sh` to prove Dolphin.
- Operational truth stays in rclone config/RC/cache. Domain/infra define a `Preference`-only store (exactly 6 keys: `theme`, `rclone_config_path`, `overlay_enabled`, `last_remote_id`, `contract`, `credential_ref`, via `StateStore`/`FileStateStore`) — but **the Tauri app does not wire it**: the frontend persists only theme (`vfs-observatory-theme`) and the overlay-setup dismissal (ADR 0006) in `localStorage` (controlled exception, ADR 0008 cycle 134). Never duplicate DB/cache/upload/credential values locally; don't assume `Preference` is persisted by the product.

## Architecture

Pure domain ← adapters ← thin surfaces. New external dependency ⇒ new port in domain + adapter in infra.

```text
libs/domain        pure Rust, IO-free (no rclone/OS/persistence/logging imports); ports.rs, model.rs, android.rs (SAF status contract), service/
libs/infra         adapters: rc/ (HTTP + contract parsing), storage/, overlays/ (projection, broker, setup), fake.rs
apps/android       Android SAF DocumentsProvider (Kotlin/Gradle, separate build; not in verify.sh)
apps/desktop/src   Svelte 5 UI (routes, lib/{api,stores,components,design,styles})
apps/desktop/src-tauri  Tauri bridge — SEPARATE Cargo workspace ([workspace] in its Cargo.toml)
tests/             root contract/conformance, wired as [[test]] targets of rclone-infra (libs/infra/Cargo.toml)
shell_integration/ nautilus/ Python payload (embedded, see below) + dolphin/ C++ plugins
```

Flow: rclone RC JSON → `HttpRcClient` → `parse_contract` (fork/upstream) → `StatusService` (domain `service/status_service.rs`, driven from Tauri `state.rs`) → `StatusDto` (`dto.rs`) → Svelte store → UI. Overlay flow is separate: app publishes an ephemeral projection → shell plugins read it O(1); file-manager actions go plugin → Unix-socket broker in the app → RC. Plugins never query rclone or hold credentials.

`.specify/queue/worktrees/` holds real git worktrees for queued SDD items (`git worktree list` shows them) — not copies of the main tree; don't edit them unless you are working that item.

## Traps that bite

### Domain (`libs/domain/src/model.rs`, `ports.rs`, `service/`)
- Ports use RPITIT (`impl Future<Output=_> + Send`); domain/infra have **no async runtime**. `HttpRcClient` blocks on `TcpStream` inside `async fn` signatures. Tokio is only a Tauri dev-dependency.
- `CanonicalState::ALL` order (LocalAvailable, RemoteOnly, Partial, PendingUpload, Uploading, Error, Unavailable, Disconnected, CacheRestarting, Unmanaged) is **not** the frontend spectrum order (`STATE_ORDER` in `lib/design/states.ts` puts Uploading second). Don't conflate them.
- Progress exists only for `PendingUpload|Uploading`, clamped `0..=100`; `Unmanaged` never has progress. Stale/future observations are rejected by `PathStatus::current_state_as_of(now)` — never present them as current.
- `PathStatus::observed_at` in the domain is an **adapter tick**, but `StatusDto::observed_at` at the Tauri boundary is wall-clock ms (`now_ms()`, 0 if clock unavailable). Conversions happen in `dto.rs`, not in the domain.

### Infra & security (`libs/infra/src`)
- RC endpoint is validated **before any socket**: only `http://`, rejects userinfo/port 0, 5s read/write timeouts. Domain `RcConfig::validate` allows non-loopback *with* auth, but `HttpRcClient` is stricter — loopback only, authenticated or not. Don't "fix" one layer to match the other.
- `parse_contract` dispatches on `RCLONE_RC_CONTRACT` env (`RcContractConfig::from_env()`, invalid value falls back to Fork): fork (`paths[].statuses`) vs upstream (`cases[].status` / nested `vfs/dir-status`). Invalid progress degrades to "no progress", not an error.
- Transfers snapshot (spec 006): read **only** `/core/stats` and derive stoppable jobs from `transferring[].group == "job/N"` — never poll `/job/list` (it lists every RC call, including the poll itself, as a job; a test pins zero `/job/list` requests). Idle daemons omit `transferring` entirely. Failed async copies are retained in-session as ids only (cap 50, no daemon error text); a job the user stopped never appears as failed.
- Secret bytes never appear in `Debug`, DTOs, or error strings (`CredentialRef`, `AuthSession`, `HttpRcClient` redact). Credential compare is constant-time (`subtle::ConstantTimeEq`). Tauri commands return fixed secret-free strings on failure — keep it that way.
- `FileStateStore`: atomic writes, `0o600` file in secure dir, rejects foreign JSON keys. `PathValidator`: canonicalizes with 40-hop symlink cap, rejects escapes outside the mount root.

### Overlays & broker (`libs/infra/src/overlays/`, `shell_integration/`)
- Projection (ADR 0005) is ephemeral: `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json`, TTL-bound (default 5s); expired/absent snapshot = no badge. Publisher and plugins must stay O(1) readers — no rclone/RC/network calls from a plugin.
- Broker (specs 005–006) is a Unix socket (`broker.sock` in the same runtime dir, created `0700`), lives exactly as long as the app, speaks verb+paths only (no credential in the plugin). Mounts are a startup snapshot, fail-closed (RC down at startup ⇒ everything gated off); a `REFRESH` republishes the projection through the shared generation allocator. `DOWNLOAD_COPY` only parks the source selection (120s pending TTL) and answers `PICKER_REQUIRED` — the destination is chosen inside the app, never sent by the plugin. Without `XDG_RUNTIME_DIR` there is no broker and no projection — by design, not an error.
- Python payload precedence: `RCLONE_OVERLAY_PAYLOAD_DIR` override (must be complete — script + six SVGs + non-empty sized PNGs in all four sizes — or the fixed "overlay payload is not available" error, **no silent fallback**) else the embedded bytes. The binary embeds `shell_integration/nautilus/` via `include_bytes!` in `apps/desktop/src-tauri/src/commands/overlay.rs` (script + SVGs + sized PNGs, which Nautilus needs to resolve emblems) — edit the payload there and rebuild; removing it breaks the build on purpose. Dolphin `.so` files are *not* embedded: CI/release stages them (hash-checked) into `src-tauri/resources/overlay-payload/` for both bundles.

### Tauri bridge (`apps/desktop/src-tauri`)
- Runtime env (mostly read in `main.rs`; `RCLONE_OVERLAY_PAYLOAD_DIR` is read in `commands/overlay.rs`): `RCLONE_RC_ENDPOINT` (default `http://127.0.0.1:5572`), **`RCLONE_CREDENTIAL_ROOT` when set, else the per-user default root** (effective root shared by startup+diagnostics, spec 010; without a valid credential/endpoint the app opens in pre-flight mode — spec 009/010: handler registers exactly `setup_diagnostics` + the 4 setup actions; no RC client/broker/status/remotes/overlay/transfer commands exist in that mode), `RCLONE_DESKTOP_MOUNT_ROOT` (default `/mnt/rclone`), `RCLONE_RC_CONTRACT` (via `RcContractConfig::from_env()`), `RCLONE_OVERLAY_PAYLOAD_DIR`, `XDG_RUNTIME_DIR` (gates projection+broker, above). Credential material must be `username:password` UTF-8.
- Adding a command requires **three registrations**: `generate_handler!` in `main.rs`, the command list in `build.rs` (`AppManifest`), and an `allow-*` entry in `capabilities/default.json`. Miss one and the command silently doesn't exist.
- `state.rs` erases RPITIT ports into object-safe traits (`ErasedStatusSource`, `ErasedRcClient`) with a shared `Arc<AtomicU64>` generation allocator — generations are monotonic across calls; don't mint your own.
- Version lives in three places that must move together: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` **and the `src-tauri/Cargo.lock` entry** (not the root `Cargo.lock`, which has no `rclone-desktop` package; `release.yml` tags from `tauri.conf.json` only and gates per format — a rerun rebuilds both bundles when any format is missing and uploads only the absent format, build-before-create).

### Frontend (`apps/desktop/src`)
- Svelte 5 runes only (`$state/$derived/$props/$effect`); no `export let`, no legacy stores. Stores are getter objects from `create*Store(client,…)`; `runRefresh(markBusy)` single-flights — background polls must not toggle `refreshing`, failures clear presented state.
- Mock mode is explicit: `?mock=1` selects deterministic mock clients and installs `window.__statusPanel/__remotesPanel/__overlayPanel/__overlaySetupPanel/__overlayAvailabilityPanel/__transfersPanel/__setupPanel` (Playwright e2e depends on these). Production never falls back to mock.
- `App.svelte` auto-refreshes status, remotes and transfers every 2s (`startAutoRefresh(2000)`); overlay support/availability are fetched once on mount and re-read only via setup-change callbacks. Paths come from `?paths=` (comma-separated, deduped, order-preserved via `lib/paths.ts`); URL updates use `history.replaceState`, no reload.
- Theme is frontend-only: `localStorage` key `vfs-observatory-theme` (dark default, `[data-theme="light"]`), read in `routes/+layout.svelte`; the overlay-setup dismissal is the only other `localStorage` write — not the Rust `Preference` store (see top).
- Playwright (`apps/desktop/playwright.config.ts`) has `reuseExistingServer: true` on `127.0.0.1:4173` — if another project already serves that port, e2e silently runs against the wrong app and fails confusingly. Kill the squatter before rerunning. (Tauri dev uses Vite's default via `tauri.conf.json` `devUrl :5173`; Playwright overrides to 4173.)
- API clients in `lib/api/*.ts` validate untrusted Tauri payloads (shape/state/generation/percentage/stale/observedAt) before returning — don't trust `invoke` results blindly.
- Styling: `--ds-*` tokens only (`lib/styles/tokens.css`; `:root` dark, `[data-theme="light"]`). No raw hex in components, no parallel palette, no new font. **Tailwind v4 is wired** (`@tailwindcss/vite` in `vite.config.ts`; `tokens.css` imports the theme+utilities layers **only — no preflight/reset by design** — with an `@theme inline` bridge onto `--ds-*`); utilities adopted on `/design-system` (pilot, cycles 152–153) and — among the `lib/components` panels — on `TransfersPanel` (177), `OverlaySetup` (182), `StateSpectrum` (183), `StatusTile` (184) and `PathManager` (185); all nine operational panels are migrated (177/182–186/189–191; the tenth component file, `FirstRunSetup`, was born migrated in 188) — no operational panel carries scoped CSS anymore (other surfaces such as `App.svelte` and `lib/design/Icon.svelte` keep their own styles; `Icon.svelte` retains only its `:global(.ds-icon)` rule). **`lucide-svelte` is wired** (since 181, `Icon.svelte` maps its name API onto lucide glyphs; `unmanaged` keeps a custom path; don't unilaterally swap to `@lucide/svelte` — a stack-doc change owns that) **but shadcn-svelte components are not** (recorded decision in ADR 0007 debt 4: no surface needs a copied component today; `cn()` from `$lib/utils` is wired since cycle 192 for conditional class composition — adopt at the first real conditional site, none exists yet)** — ADR 0007 debt 4 remains open only for shadcn components; don't add them casually outside a migration cycle. `svelte.config.js` must keep the adapter-static `fallback: 'index.html'` or the release binary dies with "asset not found: index.html". Every canonical state carries text+icon+tone (`lib/design/states.ts`); 44px targets, visible focus, `prefers-reduced-motion`.

### Android provider (`apps/android/`)
- Separate Gradle build (AGP 8.7.3, Kotlin 2.0.21, `compileSdk 35`, `minSdk 26`, Java 17 target; CI uses temurin JDK 21) outside the Cargo workspace and **not covered by `verify.sh`**. CI is `.github/workflows/android.yml`, path-filtered to `apps/android/**` (and to the workflow file itself), and runs `:provider:testDebugUnitTest` (JVM/Robolectric, no device) plus `:app:assembleDebug` (the installable app module, which packages the gomobile AAR).
- `provider/libs/gomobile.aar` is not committed: the `downloadGomobileAar` task fetches the fork's multi-ABI AAR from the pinned GitHub release and enforces SHA-256 `062f981a…`. It is `compileOnly` in the provider (the library does not package the native lib; the test APK does, via `androidTestImplementation`) — don't switch to `implementation` or commit the AAR.
- ABI is filtered per install: `-PtargetAbi=arm64-v8a` on a device, default `x86_64` for the emulator (the unfiltered test APK is ~260 MB and fails to install over adb).
- Instrumented tests need a device/emulator with USB install allowed: `ANDROID_SERIAL=… ./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a`. CI never runs them. Device-proven (2201117TY, Android 13/arm64): proxy-FD `openDocument` + fail-closed, `libgojni.so` load, `config/listremotes` 200, interactive DocumentsUI browsing the provider (`uiprobe → bucket → file`, 2026-12-18), resolver `openInputStream` byte-exact, and a real OneDrive file served through the provider. `[NV]`: write path, Android status UI.
- The provider is read-only SAF (`MANAGE_DOCUMENTS`), one root per remote, and talks only to `StatusBridge` — never to rclone directly. Status travels in custom columns `mdmv_state`/`mdmv_percentage`; the Rust contract `libs/domain/src/android.rs` is the reference and Kotlin `SafStatusMapper` the tested mirror (proptest in `libs/domain/tests/android_status_mapping_proptest.rs`) — don't add a third mapping.
- Engine decision (C3, `.specify/assessments/android-open-document-data-path/decision.md`): Go in-process (`librclone`) in the provider; the JNI/Rust bridge is not needed there. Per-file status on Android is `defer` with a named trigger (a mount-independent RC status method, or a VFS instance without native mount) — until then show `Unmanaged`/`Unavailable` honestly, never fake state. The desktop Rust core stays the authority.

## Commands

Authoritative gate (run from repo root; linear, `set -eu`):

```bash
bash verify.sh   # fmt --check → clippy -D warnings → nextest --workspace → deny → audit →
                 # python nautilus suite (pinned: "Ran 34 tests") → docs_gates.sh →
                 # npm ci → svelte-check → vitest → playwright → secrets scan
```

- `verify.sh` pins the Python count (`grep -q 'Ran 34 tests'` over `shell_integration/nautilus/test_*.py`): adding/removing a test without updating that line breaks (or no-ops) the gate. Docs gates live only in `scripts/ci/docs_gates.sh` (shared with the CI docs-only path; the work-order DAG check there covers only `specs/001-…/tasks.md`) — edit the list there, not in `verify.sh`.

⚠️ `verify.sh` — like root `cargo` — does **not** cover the Tauri crate. When touching `apps/desktop/src-tauri`, always also run:

```bash
cargo check  --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo fmt    --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test   --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

⚠️ `verify.sh` covers nothing in `apps/android` either (separate Gradle build, path-filtered CI). After any Android change run (JDK 21):

```bash
cd apps/android && ./gradlew :provider:testDebugUnitTest
# device only: ANDROID_SERIAL=… ./gradlew :provider:connectedDebugAndroidTest -PtargetAbi=arm64-v8a
```

Narrow loops:

```bash
cargo nextest run -p rclone-domain --locked
cargo nextest run -p rclone-infra --locked   # also runs root tests/ contract suite (via [[test]] wiring)
cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored   # needs real rclone binary; CI-only
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked overlay   # Tauri crate, substring filter
npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/status_store.spec.ts
npm --prefix apps/desktop run test:e2e  -- tests/e2e/status_panel.spec.ts
npm --prefix apps/desktop run dev        # vite dev; e2e reuses 127.0.0.1:4173
python3 scripts/ci/check_work_order_dag.py --self-test
```

- Toolchain is pinned: Rust `1.100.0` (`rust-toolchain.toml`, also `msrv` in `clippy.toml`), `rustfmt.max_width = 100`, `clippy::pedantic = "deny"` + `-D warnings`. Don't bump pins casually. Concurrent cargo/clippy from other sessions can flake or stall — rerun serialized before calling it a defect. Host trap: `~/.local/bin/cargo` is cargo-queue (flocks `$XDG_RUNTIME_DIR/cargo-build.lock`, waits up to 3600s; a long build in another project silently queues yours and logs stay at 0B — diagnose with `cargo-queue-status` / `fuser ${XDG_RUNTIME_DIR:-/tmp}/cargo-build.lock`, never kill the holder; `CARGO_QUEUE_OFF=1` is the documented escape when load is low). CI pins `nextest@0.9.149`, `cargo-deny@0.20.2`, `cargo-audit@0.22.2`, Node 22, Playwright 1.65.1. Tauri is exact-pinned and must stay in sync across `apps/desktop/src-tauri/Cargo.toml` (`tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`) and `apps/desktop/package.json` (`@tauri-apps/api`/`@tauri-apps/cli` `2.13.0`).
- npm only (`npm ci`); never pnpm/yarn/bun here. No ESLint/Prettier — `svelte-check` is the static gate. No coverage gate configured; contract/property tests are the quality bar.
- Local `verify.sh` ≠ CI heavy (`.github/workflows/ci.yml`): the heavy job additionally runs the Tauri crate checks above, the ignored real-RCD integration tests, `tauri_real_smoke.sh`, the Dolphin container build (default `fedora:44`) + `.deb` payload staging (the `.rpm` bundle is built only in `release.yml`), `clean_install_probe.sh` and `latency_probe.sh` *before* `verify.sh`; docs-only PRs take the light path (`docs_gates.sh` + secrets). Other `scripts/ci/*probe*.sh` / `*validate*.sh` / `regression_runs.sh` are opt-in lab tooling (need `rclone`/`curl`/Qt/Xvfb/containers) — never run by `verify.sh` itself. `.github/workflows/regression.yml` dispatches the SC-008 triple `verify.sh` run weekly/on demand; `release.yml` is the release path.

## Conventions & governance

- `#![forbid(unsafe_code)]` in crate roots; no `.unwrap()`/`.expect()` in runtime code (`build.rs` manifest check and `#[cfg(test)]` are the exceptions). Errors: `thiserror` domain enums, `Result` + `?`.
- Stack deviations are registered in `docs/adr/0007-desvios-da-stack.md` (tiers A–D); a new deviation enters only with dated necessity evidence + a review trigger recorded there — never by loose prose. Known stale-prose debts are listed in that ADR, not grandfathered.
- SDD tasks: `specs/001-…/tasks.md` and `specs/002-…/tasks.md` are still all unchecked scaffolds — not a todo list; specs 003–009 are fully checked and 010 has only T008 open. **Do not mark `[x]` without `[EV]` evidence or explicit operator authorization.** `[NV]` never becomes `[EV]` by inference. Binding docs: `.specify/memory/constitution.md`, `.specify/memory/STATE.md` (only the top block is current).
- Branches `dev → main`: before promotion verify `origin/main` is an ancestor of `origin/dev`; if not, reconcile via `main → dev` PR. No force-push, no protection bypass. Conventional Commits; stage explicit paths, never `git add -A` at root.
- A red gate blocks commit/PR. Never edit baselines (`docs/governance/*.json`), `deny.toml`, timeouts, or checks to force green.
- **Didactic media in PRs and cycle reports**: every PR carries a visual explanation with MDMV identity (colored logo and brand colors in rendered media) — inline Mermaid for small flows, before/after tables, real screenshots when there is a UI surface, and for substantive PRs the `docs/media/<slug>/` pipeline (self-contained HTML + deterministic 1400x900 render via `docs/media/render.mjs`, standard from Flora PR #979) embedded as a numbered "Leitura visual" section; when there is no UI/UX change, an explicit "no visual behaviour change" statement replaces the screenshots. Every completed cycle ends with a progress report to the SWE stating % done / % remaining.
- Known `[NV]` (don't claim verified): fork-contract paths against a real daemon in the product app, real Tauri/WebKitGTK window interaction (CI smoke only), Dolphin overlay plugin loading in a real GUI window on machines beyond this host (overlay plugin load now proven on Fedora 44 / Dolphin 26.12 / KF6 6.33 / Qt 6.11.3, 2026-12-16, via `dolphin_overlay_validate.sh --gui`; the action-menu plugin, other themes and list view remain unproven; library-level install/symbol probes passed on Fedora 44/45), cloud-remote status scenarios (remote reachable and mountable read-only on 2026-12-16; `/vfs/file-status` is fork-only and stock rclone 1.75.2/1.76.1 expose no VFS status method, so the fork binary was unavailable), Android: the read-only provider is device-proven for proxy-FD open + fail-closed, interactive DocumentsUI and a real cloud file (2026-12-18), but the write path and the per-file status UI remain `[NV]` (status deferred with a named trigger). Releases are verified through `v0.0.13-alpha` (2026-12-18; both `.deb` and `.rpm` assets confirmed on the GitHub release); a real-FUSE lab on this host (read/write/unmount, cycle 148) is proven, but that is lab evidence, not product-runtime E2E.
