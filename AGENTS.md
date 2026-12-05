# Repository Guidelines

## Project Overview

`rclone-desktop-integration` is an MDMV satellite: a cross-platform desktop GUI for `rclone` in the spirit of OneDrive/Google Drive. It exposes a canonical, read-only view of rclone VFS/cache/upload state through a Tauri 2 + Svelte 5 desktop shell.

- Product contract: `specs/001-rclone-desktop-integration/spec.md` (4 user stories, 22 FRs, 8 SCs) — status panel, file-manager overlays, remote management, Android documents.
- Design contract: `specs/002-design-system/spec.md` (16 FRs, 8 SCs) — "VFS Observatory" tokens/shell/states and `/design-system` living guide.
- Current task status: `specs/001-.../tasks.md` and `specs/002-.../tasks.md` are fully unchecked (40/40 and 20/20 open). Do not mark tasks done without `[EV]` evidence or explicit operator authorization.
- Operational truth stays in rclone config/RC/cache/upload state. The app persists only GUI `Preference` (`theme`, `rclone_config_path`, `overlay_enabled`, `last_remote_id`, `contract`, `credential_ref`) via `StateStore`; no local DB/cache/upload/credential-value duplication.
- Legacy Python/GTK tree (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`, `scripts/run_checks.sh`, `.pre-commit-config.yaml`) is out of product scope and not part of `verify.sh`.

## Architecture & Data Flow

Aroeira-style layering: pure domain <- adapters <- thin surfaces.

```text
libs/domain                  pure Rust, IO-free (no rclone/OS/persistence/logging imports)
libs/infra                   adapters: RC HTTP + contract parsing, file/state/auth/storage, fakes
apps/desktop/src             Svelte 5 UI (routes/components/stores/api/design/styles)
apps/desktop/src-tauri       Tauri bridge (separate Cargo workspace)
tests/                       root cross-crate contract/conformance suite (wired into libs/infra tests)
```

```mermaid
flowchart LR
  RC[rclone RC JSON] --> HTTP[HttpRcClient]
  HTTP --> PARSE[parse_contract fork/upstream]
  PARSE --> SVC[StatusService]
  SVC --> DTO[StatusDto observed_at wall-clock]
  DTO --> STORE[createStatusStore runes]
  STORE --> UI[StatusBar / tiles / spectrum]
```

### Domain (`libs/domain/src`)

- Ports (`ports.rs`, RPITIT futures): `StatusSource::query`, `RcClient` (`config/validate/query_status/list_remotes/list_mounts/add_remote/update_remote/update_remote_parameters/remove_remote`), `OverlayAdapter` (`capabilities/apply`), `StateStore` (`load_preferences/save_preferences`), `AuthProvider` (`resolve/verify/end`).
- Model (`model.rs`): `ManagedPath`, `PathCandidate`, `CanonicalState` (fixed order of 10: `LocalAvailable, RemoteOnly,Partial,PendingUpload,Uploading,Error,Unavailable,Disconnected,CacheRestarting,Unmanaged`), `PathStatus` (`path,mount_id,state,percentage,observed_at` adapter tick, `stale`, `generation`), `Preference`, `RcConfig`/`BindMode`, `RemoteConfig`, `MountEntry`, `Overlay*` types.
- Rules: upload progress only for `PendingUpload|Uploading`, clamped to `0..=100`; `PathStatus::is_current_as_of(now)` rejects stale/future observations; `Unmanaged` has no progress.
- Services (`service/`): `StatusService` (classify -> batch -> query with bounded retries -> present current; allocates monotonic generations; adds synthetic degraded/unmanaged statuses), `PathClassifier` (lexical containment/symlink-target resolution), `BatchCoalescer` (dedupe, <=50 per batch, <=4 batches), `degradation` (`RetryPolicy`/`RetryState`), `OverlayDecisionService`, `RemoteService` (validates name/provider then delegates), `remote_lifecycle` (`project_lifecycle`/`project_remote_lifecycles`, precedence `Invalid > Connected > Disconnected`).

### Infra (`libs/infra/src`)

- `rc/http_client.rs`: loopback `TcpStream` + Basic auth + 5s read/write timeouts; validates endpoint before any socket; endpoint parser accepts only `http://`, rejects userinfo/port 0; config endpoints post JSON and decode responses. No secrets in `Debug`/errors.
- `rc/contract/`: `parse_contract` dispatches by `RcContractConfig` (`RCLONE_RC_CONTRACT` env) to fork (`paths[].statuses`) or upstream (`cases[].status` / nested `vfs/dir-status`); shared priority table maps to `CanonicalState`; invalid progress degrades to "no progress".
- `storage/`: `FileStateStore` stores exactly 6 preference keys atomically (`0o600` file in secure dir), rejects foreign keys; `PathValidator` resolves/canonicalizes paths with 40-hop symlink cap and rejects escapes; `SecureFileCreator` does atomic secure writes.
- `fake.rs`: deterministic `FakeStatusSource` / in-memory adapters for tests.

### Tauri Bridge (`apps/desktop/src-tauri`)

- `main.rs` wires env (`RCLONE_RC_ENDPOINT`, required `RCLONE_CREDENTIAL_ROOT`, `RCLONE_DESKTOP_MOUNT_ROOT`) into `HttpRcClient` + `FileAuthProvider`; manages `AppState`.
- `state.rs`: object-safe erased traits (`ErasedStatusSource`, `ErasedRcClient`) over RPITIT ports, shared `Arc<AtomicU64>` generation allocator, `PathClassifier`/`BatchCoalescer`/`RetryPolicy` owned by `AppState`.
- Commands (registered in `main.rs` + `build.rs`, allowlisted in `capabilities/default.json`): `query_status`, `remote_lifecycle`, `list_remotes`, `remote_lifecycles`, `create_remote`, `remove_remote`, `update_remote`, `overlay_support`.
- DTO boundary (`dto.rs`): `StatusDto` carries sanitized fields and wall-clock `observed_at` ms (`now_ms()`; 0 when clock unavailable); state/lifecycle mapped to fixed strings. Command failures return fixed secret-free strings. `query_status` keeps `Result` shape but degrades source failures in domain (no `Err` payload leak).

### Frontend (`apps/desktop/src`)

- `App.svelte`: selects mock (`?mock=1`) vs real clients, owns stores, auto-refreshes status/remotes every 2s, overlay fetched once; exposes mock handles only in mock mode (`window.__statusPanel/__remotesPanel/__overlayPanel`).
- Routes: `+page.ts` parses `paths` query via `lib/paths.ts`; `+layout.svelte` loads tokens/base/components CSS and applies persisted theme (`vfs-observatory-theme`); `/design-system` is the living guide.
- Stores (`lib/stores/*.svelte.ts`): Svelte 5 runes (`$state`), getter objects for reactive module-boundary reads, injected client + deterministic mock, single-flight refresh (`inFlight`), background polls do not toggle `refreshing`, idempotent `startAutoRefresh` returning stop function, failures clear presented state and record sanitized `error`.
- API (`lib/api/*.ts`): `createTauriStatusClient` validates payload shape/state/generation/observedAt; remotes/overlay clients call Tauri `invoke` and validate/sanitize.
- Design (`lib/design/states.ts`): canonical state metadata (`label/title/description/tone/icon/order`) and `STATE_ORDER`; every state carries text+icon+tone. Styles are tokenized in `lib/styles/{tokens,base,components}.css` (`--ds-*`).

## Key Directories

| Path | Purpose |
| --- | --- |
| `libs/domain/src/` | Pure model/ports/errors/services (`model.rs`, `ports.rs`, `error.rs`, `service/*`) |
| `libs/infra/src/rc/` | RC HTTP client/auth + fork/upstream contract parsing |
| `libs/infra/src/storage/` | Atomic preference store, path validation, secure file creation |
| `libs/infra/src/fake.rs` | Deterministic fake status source |
| `apps/desktop/src/lib/` | `api/`, `stores/`, `components/`, `design/`, `styles/`, `paths.ts` |
| `apps/desktop/src/routes/` | SvelteKit routes (`+page.*`, `+layout.svelte`, `design-system/`) |
| `apps/desktop/src-tauri/src/` | `main.rs`, `state.rs`, `dto.rs`, `commands/{status,remotes,overlay}.rs` |
| `apps/desktop/src-tauri/{capabilities,permissions,tauri.conf.json,build.rs}` | Tauri command manifest/ACL/config |
| `libs/*/tests/` | Domain/infra integration and property/contract-adjacent tests |
| `tests/` | Root contract fixtures + `run_conformance.rs` + `status_source_contract.rs` |
| `apps/desktop/src/**/*.spec.ts` | Vitest unit/component/store/api tests |
| `apps/desktop/tests/e2e/` | Playwright e2e specs (`?mock=1`) |
| `scripts/ci/` | Deterministic SDD/DAG/append-only/secrets gates + opt-in RC lab probes |
| `specs/`, `.specify/`, `docs/adr/`, `docs/governance/` | SDD artifacts, constitution/STATE, ADRs, gate baselines |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/` | Legacy Python/GTK tree (out of scope) |

## Development Commands

Run from repo root unless noted. `verify.sh` is the authoritative local gate (linear, `set -eu`).

```bash
# Authoritative gate
bash verify.sh
```

`verify.sh` runs, in order:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo deny check
cargo audit
python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .
npm --prefix apps/desktop ci
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e
bash scripts/ci/check_secrets.sh
```

Tauri crate is a **separate workspace** (not covered by workspace `cargo` commands above). CI checks it explicitly; run when touching `apps/desktop/src-tauri`:

```bash
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

Narrow loops:

```bash
cargo nextest run -p rclone-domain --locked
cargo nextest run -p rclone-infra --locked
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/status_store.spec.ts
npm --prefix apps/desktop run test:e2e -- tests/e2e/status_panel.spec.ts
npm --prefix apps/desktop run dev
python3 scripts/ci/check_work_order_dag.py --self-test
```

## Code Conventions & Common Patterns

### Rust

- Edition 2021, workspace resolver 2, toolchain `1.100.0` (`rust-toolchain.toml`), `rustfmt.max_width = 100`, `clippy::pedantic = "deny"` (`[workspace.lints]` + CI/verify `-D warnings`).
- `#![forbid(unsafe_code)]` in crate roots (`libs/domain/src/lib.rs`, `libs/infra/src/lib.rs`, `apps/desktop/src-tauri/src/{main,lib}.rs`); not repeated in every test file.
- No `.unwrap()`/`.expect()` in runtime code (`build.rs` uses `expect` at build time for manifest validity).
- Errors: `thiserror` domain enums (`StatusError`, `AuthError`, `OverlayError`, `StoreError`); `Result<T,E>` + `?`; Tauri commands map failures to fixed, secret-free `String`s.
- Async: ports use RPITIT `impl Future<Output = _> + Send`; domain/infra have no async runtime. `HttpRcClient` uses blocking `std::net::TcpStream` inside `async fn` signatures. Tokio is only a Tauri dev-dependency/test macro.
- DI: domain defines ports; infra implements adapters; services take generic port refs (`StatusService<'_, S: StatusSource>`, `RemoteService<'a, C: RcClient>`). `AppState` owns erased trait objects and shared generation counter. New external dependency => new port + adapter.
- Security: loopback-only RC validation before any socket (`parse_endpoint`, rejects non-http/userinfo/port 0; non-loopback requires auth); Basic auth header built per request; 5s timeouts; constant-time credential compare (`subtle::ConstantTimeEq`); secret bytes never in `Debug`/DTO/errors (`CredentialRef`, `AuthSession`, `HttpRcClient` redacts). Preference files are atomic and mode-restricted; `FileStateStore` rejects unknown JSON fields.

### Frontend (Svelte/TS)

- Svelte 5 runes only (`$state`, `$derived`, `$derived.by`, `$props`, `$effect`, `untrack`); no `export let` / legacy stores.
- Store shape: `create*Store(client, ...)` returns getter object; clone input/output defensively; `runRefresh(markBusy)` single-flights concurrent refreshes; manual refresh may set `refreshing`, background poll does not; failures clear visible state.
- Mock mode is explicit: `?mock=1` selects deterministic mock clients and installs `window.__statusPanel/__remotesPanel/__overlayPanel`; production never silently falls back.
- Paths: `?paths=` comma-separated, trimmed, deduped, order-preserved (`lib/paths.ts`); URL updated via `history.replaceState` (no reload).
- Tauri API clients validate untrusted payloads before returning (`toStatus` checks shape/state/generation/percentage/stale/observedAt).
- Styling: use `--ds-*` tokens from `lib/styles/tokens.css` (`:root` dark default, `[data-theme="light"]` override); no raw hex in components, no parallel palette, no new font. Tailwind v4 is normative but not wired (no plugin/config) — do not add casually.
- Accessibility/UX: every canonical state carries text + icon + tone (`lib/design/states.ts`), 44px targets, visible focus, `prefers-reduced-motion` respected. `/design-system` is the living reference.

### Naming / Files

- Rust: `snake_case` modules/functions, `PascalCase` types/traits. TS: `camelCase` values/functions, `PascalCase` types.
- Tests: Rust `*_contract.rs`, `*_proptest.rs`, descriptive `#[test]` names; frontend `*.spec.ts`; e2e `apps/desktop/tests/e2e/*.spec.ts`.
- SDD/task IDs: `specs/NNN-slug/`, tasks `T###`, ADRs `docs/adr/000N-*.md`.

### Workflow & Governance

- Branch model `dev -> main`; verify `origin/main` is ancestor before promotion. No force-push, no protection bypass, no gate relaxation.
- Conventional Commits (PT-BR scope common in history, e.g. `fix(ui): ...` / `docs(state): ...`). Stage explicit paths; never `git add -A` at repo root.
- Gate red blocks commit/PR. Never edit baselines/policies/timeouts/checks to get green.
- Evidence labels used in SDD/docs: `[EV]`, `[NV]`, `[INF]`, `[TRANS]`; `[NV]` never becomes `[EV]` by inference.

## Important Files

| File | Why it matters |
| --- | --- |
| `Cargo.toml` | Rust workspace members (`libs/domain`, `libs/infra`) and lint policy |
| `libs/domain/src/ports.rs` | Port contracts for all external dependencies |
| `libs/domain/src/model.rs` | Canonical states/status/observation/config/preference model |
| `libs/domain/src/service/status_service.rs` | Query orchestration, retries, degraded/unmanaged synthesis, generation allocation |
| `libs/domain/src/service/remote_lifecycle.rs` | Pure lifecycle projection for remotes |
| `libs/infra/src/rc/http_client.rs` | RC endpoint validation, HTTP exchange, config/list/mount/remote calls |
| `libs/infra/src/rc/contract/mod.rs` | Contract selection + shared state/metadata parsing rules |
| `libs/infra/src/storage/file_state_store.rs` | Preference-only atomic store and strict key allowlist |
| `libs/infra/src/storage/path_validator.rs` | Root containment + symlink/normalization safety |
| `apps/desktop/src-tauri/src/main.rs` | Runtime wiring, env vars, Tauri handler registration |
| `apps/desktop/src-tauri/src/state.rs` | Erased adapters + `AppState` service construction |
| `apps/desktop/src-tauri/src/dto.rs` | IPC sanitization / stable wire names |
| `apps/desktop/src-tauri/build.rs` | Tauri command manifest checked at build time |
| `apps/desktop/src-tauri/capabilities/default.json` | Command ACL allowlist (must match commands) |
| `apps/desktop/src/App.svelte` | UI composition, mock/real selection, polling lifecycle |
| `apps/desktop/src/lib/stores/status.svelte.ts` | Status store semantics (single-flight, polling, stale filtering) |
| `apps/desktop/src/lib/api/tauri.ts` | Tauri status payload validation boundary |
| `apps/desktop/src/lib/design/states.ts` | Canonical state labels/tones/icons/order |
| `apps/desktop/src/routes/design-system/+page.svelte` | Living design-system guide |
| `apps/desktop/package.json` | Frontend scripts/deps |
| `apps/desktop/vite.config.ts` / `playwright.config.ts` | Vitest/Playwright config |
| `verify.sh` / `.github/workflows/ci.yml` | Authoritative local/CI gates |
| `.specify/memory/constitution.md` / `.specify/memory/STATE.md` | Binding principles and current project state |
| `docs/governance/*.json` | SDD/DAG/append-only gate baselines |

## Runtime/Tooling Preferences

| Item | Value |
| --- | --- |
| Rust toolchain | `1.100.0` (`rust-toolchain.toml`, MSRV also pinned in `clippy.toml`) |
| Rust workspace | Root `Cargo.toml` members: `libs/domain`, `libs/infra`; Tauri is a separate workspace (`apps/desktop/src-tauri/Cargo.toml`) |
| Cargo tools (CI pins) | `nextest@0.9.149`, `cargo-deny@0.20.2`, `cargo-audit@0.22.2` |
| Tauri | Exact pins: `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`; `@tauri-apps/*` `2.13.0` |
| Node | CI uses Node 22; no repo-level `.nvmrc`/`engines` pin |
| Package manager | npm only (`package-lock.json` present, `npm ci` in gate/CI). No pnpm/yarn/bun lockfiles |
| Frontend stack | Svelte 5 + SvelteKit 2 + Vite 6 + Vitest 3 + TypeScript 5 (strict + `checkJs`) + Playwright 1.65.1 |
| Frontend lint/style | No ESLint/Prettier config; `svelte-check` is the static gate |
| CSS | Tokenized CSS files; Tailwind v4 deferred/not wired (`svelte.config.js` notes no Tailwind plugin) |
| Python | Python 3.12 for deterministic CI scripts (`scripts/ci/*.py`) |

Constraints: do not bump Tauri/toolchain pins casually; do not assume root `cargo` commands cover `apps/desktop/src-tauri`; do not add a second package manager or Tailwind/ESLint/Prettier wiring without an explicit decision; do not widen `deny.toml`/gate baselines to force green.

## Testing & QA

### Test Layers (verified)

| Layer | Location | Count (files) | Runner / command |
| --- | --- | ---: | --- |
| Domain | `libs/domain/tests/` | 7 | `cargo nextest run --workspace --locked` / `-p rclone-domain` |
| Infra | `libs/infra/tests/` | 11 | `cargo nextest run --workspace --locked` / `-p rclone-infra` |
| Root contract/conformance | `tests/` | 2 | wired into `rclone-infra` test targets (`status_source_contract`, `run_conformance`) |
| Tauri command tests | `apps/desktop/src-tauri/tests/` | 8 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` |
| Frontend unit/component | `apps/desktop/src/**/*.spec.ts` | 13 (74 `it`) | `npm --prefix apps/desktop run test:unit` |
| E2E | `apps/desktop/tests/e2e/*.spec.ts` | 5 (34 `test`) | `npm --prefix apps/desktop run test:e2e` |

### What Tests Cover

- Domain: path status invariants/proptests, auth session, overlay support, RC config, remote lifecycle/service behavior.
- Infra: HTTP RC client/chunked responses/mounts/status source, auth provider, bind/auth matrix, contract parsing/real vfs vectors, preference store/proptests.
- Root contracts: `tests/status_source_contract.rs` and `tests/contract/run_conformance.rs` keep adapter outputs aligned with canonical states/fixtures.
- Tauri: command-level tests for status/remotes lifecycle/list/create/update/remove and overlay support (`*_command.rs`).
- Frontend unit: API payload validation, store behavior (polling/single-flight/errors), component rendering/design contracts, path parsing, design-system route.
- Playwright e2e: runs Vite dev server on `127.0.0.1:4173`, uses `?mock=1` and window mock handles (`__statusPanel/__overlayPanel/__remotesPanel`) for deterministic UI scenarios.

### QA Expectations

- Run the smallest relevant checks during iteration, but before handoff run the checks that cover the changed surface (and `verify.sh` for broad/cross-cutting changes). Tauri changes require the explicit Tauri `cargo fmt/clippy/test` commands.
- No coverage percentage gate is configured; quality is enforced by the gate, deterministic contract/property tests, and CI.
- SDD/gov gates are part of `verify.sh`: completeness, work-order DAG, task-ID uniqueness, converge append-only, secrets scan.
- `scripts/ci/rc_lab_probe*.sh` are opt-in local/lab probes (require `rclone`/`curl`, systemd variant needs systemd tools) — never part of the default gate.
- Known `[NV]` areas from project state: real authenticated RC in product runtime, real FUSE mounts, file-manager overlays, Android SAF, full SC/R4 evidence, release/deploy.
