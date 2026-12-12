# Repository Guidelines — rclone-desktop-integration

Cross-platform desktop GUI for rclone (Tauri 2 + Svelte 5) exposing a canonical read-only view of rclone VFS/cache/upload state. Product contract: `specs/001-rclone-desktop-integration/spec.md`; design contract: `specs/002-design-system/spec.md` ("VFS Observatory", `/design-system` route is the living guide).

- **Ignore `README.md` and the Python/GTK tree** (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`): legacy, out of scope, not in `verify.sh`. Trust code/config over prose. `.pre-commit-config.yaml` hooks target that legacy tree (ruff/typos/poetry pytest/mypy), not the Rust/Svelte gate. `shell_integration/` (Dolphin KOverlayIconPlugin, C++/Qt/CMake) is active but also **outside the gate** — its CMake project was never configured on this host (see `shell_integration/dolphin/README.md`) — the host/manual build in the README and the host overlay lab use direct `moc`+`g++`, while the containerized menu lab configures CMake; never expect `verify.sh` coverage.
- Operational truth stays in rclone config/RC/cache. The app persists only GUI `Preference` (exactly 6 keys: `theme`, `rclone_config_path`, `overlay_enabled`, `last_remote_id`, `contract`, `credential_ref`) via `StateStore` — never duplicate DB/cache/upload/credential values locally.

## Architecture

Pure domain ← adapters ← thin surfaces. New external dependency ⇒ new port in domain + adapter in infra.

```text
libs/domain        pure Rust, IO-free (no rclone/OS/persistence/logging imports)
libs/infra         adapters: RC HTTP + contract parsing, file/state/auth/storage, fakes
apps/desktop/src   Svelte 5 UI (routes, lib/{api,stores,components,design,styles})
apps/desktop/src-tauri  Tauri bridge — SEPARATE Cargo workspace ([workspace] in its Cargo.toml)
tests/             root contract/conformance, wired into rclone-infra test targets
```

Flow: rclone RC JSON → `HttpRcClient` → `parse_contract` (fork/upstream) → `StatusService` → `StatusDto` → Svelte store → UI.

## Traps that bite

### Domain (`libs/domain/src/model.rs`, `ports.rs`)
- Ports use RPITIT (`impl Future<Output=_> + Send`); domain/infra have **no async runtime**. `HttpRcClient` blocks on `TcpStream` inside `async fn` signatures. Tokio is only a Tauri dev-dependency.
- `CanonicalState::ALL` order (LocalAvailable, RemoteOnly, Partial, PendingUpload, Uploading, Error, Unavailable, Disconnected, CacheRestarting, Unmanaged) is **not** the frontend spectrum order (`STATE_ORDER` in `lib/design/states.ts` puts Uploading second). Don't conflate them.
- Progress exists only for `PendingUpload|Uploading`, clamped `0..=100`; `Unmanaged` never has progress. Stale/future observations are rejected by `PathStatus::current_state_as_of(now)` — never present them as current.
- `PathStatus::observed_at` in the domain is an **adapter tick**, but `StatusDto::observed_at` at the Tauri boundary is wall-clock ms (`now_ms()`, 0 if clock unavailable). Conversions happen in `dto.rs`, not in the domain.

### Infra & security (`libs/infra/src`)
- RC endpoint is validated **before any socket**: only `http://`, loopback unless authenticated, rejects userinfo/port 0. Non-loopback requires auth. 5s read/write timeouts.
- `parse_contract` dispatches on `RCLONE_RC_CONTRACT` env (`RcContractConfig::from_env()`): fork (`paths[].statuses`) vs upstream (`cases[].status` / nested `vfs/dir-status`). Invalid progress degrades to "no progress", not an error.
- Secret bytes never appear in `Debug`, DTOs, or error strings (`CredentialRef`, `AuthSession`, `HttpRcClient` redact). Credential compare is constant-time (`subtle::ConstantTimeEq`). Tauri commands return fixed secret-free strings on failure — keep it that way.
- `FileStateStore`: atomic writes, `0o600` file in secure dir, rejects foreign JSON keys. `PathValidator`: canonicalizes with 40-hop symlink cap, rejects escapes outside the mount root.

### Tauri bridge (`apps/desktop/src-tauri`)
- Runtime env in `main.rs`: `RCLONE_RC_ENDPOINT` (default `http://127.0.0.1:5572`), **`RCLONE_CREDENTIAL_ROOT` required** (fails startup without it), `RCLONE_DESKTOP_MOUNT_ROOT` (default `/mnt/rclone`). Credential material must be `username:password` UTF-8.
- Adding a command requires **three registrations**: `generate_handler!` in `main.rs`, the command list in `build.rs` (`AppManifest`), and an `allow-*` entry in `capabilities/default.json`. Miss one and the command silently doesn't exist.
- `state.rs` erases RPITIT ports into object-safe traits (`ErasedStatusSource`, `ErasedRcClient`) with a shared `Arc<AtomicU64>` generation allocator — generations are monotonic across calls; don't mint your own.

### Frontend (`apps/desktop/src`)
- Svelte 5 runes only (`$state/$derived/$props/$effect`); no `export let`, no legacy stores. Stores are getter objects from `create*Store(client,…)`; `runRefresh(markBusy)` single-flights — background polls must not toggle `refreshing`, failures clear presented state.
- Mock mode is explicit: `?mock=1` selects deterministic mock clients and installs `window.__statusPanel/__remotesPanel/__overlayPanel` (Playwright e2e depends on these). Production never falls back to mock.
- `App.svelte` auto-refreshes status/remotes every 2s; overlay is fetched once. Paths come from `?paths=` (comma-separated, deduped, order-preserved via `lib/paths.ts`); URL updates use `history.replaceState`, no reload.
- Playwright (`apps/desktop/playwright.config.ts`) has `reuseExistingServer: true` on `127.0.0.1:4173` — if another project already serves that port, e2e silently runs against the wrong app and fails confusingly. Kill the squatter before rerunning.
- API clients in `lib/api/*.ts` validate untrusted Tauri payloads (shape/state/generation/percentage/stale/observedAt) before returning — don't trust `invoke` results blindly.
- Styling: `--ds-*` tokens only (`lib/styles/tokens.css`; `:root` dark, `[data-theme="light"]`). No raw hex in components, no parallel palette, no new font. **Tailwind v4 is normative in the stack but not wired** (no plugin/config) — don't add it casually. Every canonical state carries text+icon+tone (`lib/design/states.ts`); 44px targets, visible focus, `prefers-reduced-motion`.

## Commands

Authoritative gate (run from repo root; linear, `set -eu`):

```bash
bash verify.sh   # fmt --check → clippy -D warnings → nextest → deny → audit →
                 # SDD/DAG/task-uniqueness/append-only python gates → npm ci →
                 # svelte-check → vitest → playwright → secrets scan
```

⚠️ `verify.sh` — like root `cargo` — does **not** cover the Tauri crate. When touching `apps/desktop/src-tauri`, always also run:

```bash
cargo check  --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo fmt    --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test   --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

Narrow loops:

```bash
cargo nextest run -p rclone-domain --locked
cargo nextest run -p rclone-infra --locked   # also runs root tests/ contract suite
npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/status_store.spec.ts
npm --prefix apps/desktop run test:e2e  -- tests/e2e/status_panel.spec.ts
npm --prefix apps/desktop run dev        # vite dev; e2e reuses 127.0.0.1:4173
python3 scripts/ci/check_work_order_dag.py --self-test
```

- Toolchain is pinned: Rust `1.100.0` (`rust-toolchain.toml`, also `msrv` in `clippy.toml`), `rustfmt.max_width = 100`, `clippy::pedantic = "deny"` + `-D warnings`. Don't bump pins casually. CI pins `nextest@0.9.149`, `cargo-deny@0.20.2`, `cargo-audit@0.22.2`, Node 22, Playwright 1.65.1. Tauri is exact-pinned and must stay in sync across `apps/desktop/src-tauri/Cargo.toml` (`tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`) and `apps/desktop/package.json` (`@tauri-apps/api`/`@tauri-apps/cli` `2.13.0`).
- npm only (`npm ci`); never pnpm/yarn/bun here. No ESLint/Prettier — `svelte-check` is the static gate. No coverage gate configured; contract/property tests are the quality bar.
- `scripts/ci/*probe*.sh`, `tauri_real_smoke.sh` and `regression_runs.sh` are opt-in lab tooling for `verify.sh` (need `rclone`/`curl`/Qt/Xvfb) — never run by `verify.sh` itself; note the CI heavy job does run `tauri_real_smoke.sh`, `clean_install_probe.sh` and `latency_probe.sh` before `verify.sh` (`.github/workflows/ci.yml`). `.github/workflows/regression.yml` dispatches the SC-008 triple `verify.sh` run weekly/on demand; `release.yml` is the release path.

## Conventions & governance

- `#![forbid(unsafe_code)]` in crate roots; no `.unwrap()`/`.expect()` in runtime code (`build.rs` manifest check is the exception). Errors: `thiserror` domain enums, `Result` + `?`.
- Stack deviations are registered in `docs/adr/0007-desvios-da-stack.md` (tiers A–D); a new deviation enters only with dated necessity evidence + a review trigger recorded there — never by loose prose. Known stale-prose debts are listed in that ADR, not grandfathered.
- SDD tasks live in `specs/001-…/tasks.md` (40) and `specs/002-…/tasks.md` (20), currently all unchecked — **do not mark `[x]` without `[EV]` evidence or explicit operator authorization**. `[NV]` never becomes `[EV]` by inference. Binding docs: `.specify/memory/constitution.md`, `.specify/memory/STATE.md` (only the top block is current).
- Branches `dev → main`: before promotion verify `origin/main` is an ancestor of `origin/dev`; if not, reconcile via `main → dev` PR. No force-push, no protection bypass. Conventional Commits; stage explicit paths, never `git add -A` at root.
- A red gate blocks commit/PR. Never edit baselines (`docs/governance/*.json`), `deny.toml`, timeouts, or checks to force green.
- Known `[NV]` (don't claim verified): real authenticated RC in product runtime, real FUSE mounts (this environment lacks `fusermount3` permission), real Tauri/WebKitGTK window, file-manager overlays, Android SAF, release/deploy.
