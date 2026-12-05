# Repository Guidelines

MDMV satellite: a cross-platform desktop GUI for rclone in the spirit of OneDrive/Google Drive. A pure Rust core (`libs/domain`) plus adapters (`libs/infra`) present a canonical, read-only view of rclone VFS state through a Tauri 2 + Svelte 5 shell (`apps/desktop`). Operational truth (remotes, config, cache, uploads) stays in rclone's config and RC API; the app never duplicates it.

Authority, highest first: `.specify/memory/constitution.md` v1.3.0 → `../../STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → `docs/adr/0001..0004` → this file. On conflict the constitution wins.

## Project Overview

- **Product contract:** `specs/001-rclone-desktop-integration/spec.md` — 4 user stories (P1 status panel, P2 file-manager overlays, P3 remote management, P4 Android documents), 22 FRs, 8 SCs.
- **Design contract:** `specs/002-design-system/spec.md` — 16 FRs, 8 SCs; "VFS Observatory" tokens, shell, ten canonical states, `/design-system` living guide. No new runtime dependencies, no Tailwind, no backend changes.
- **Tasks are not done until proven:** both `tasks.md` files are entirely unchecked (T001–T040 and T001–T020). Never flip an `[x]` without per-task `[EV]` evidence (command + output + date) or explicit operator authorization.
- **One persisted user object:** `Preference` (`theme`, `rclone_config_path`, `overlay_enabled`, `last_remote_id`, `contract`, `credential_ref`). No local DB, cache, upload or credential state.
- **Status:** `.specify/memory/STATE.md` top entry is authoritative; revalidate live with `git log -1 --oneline` before quoting SHAs — older docs and comments quote stale ones. Promotion `dev → main`, release and deploy are human-only (Tier 4).
- **Scope boundary:** `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`, `scripts/run_checks.sh`, `.pre-commit-config.yaml` are the legacy Python/GTK tree. Out of product scope and not in `verify.sh`.

## Architecture & Data Flow

Aroeira-style layering adapted to this repo: pure domain ← adapters ← thin surfaces.

```
libs/domain    pure Rust, IO-free, no rclone/OS/persistence/logging imports
libs/infra     adapters: RC HTTP, in-memory fakes, preference storage
apps/desktop   Svelte 5 + Vite/Vitest/Playwright
apps/desktop/src-tauri   autonomous crate (own [workspace] + Cargo.lock)
tests/         cross-crate contract suite, wired as [[test]] into libs/infra
```

```mermaid
flowchart LR
  RC[rclone RC JSON] --> HTTP[HttpRcClient]
  HTTP --> PARSE[parse_contract fork/upstream]
  PARSE --> SVC[StatusService]
  SVC --> DTO[StatusDto]
  DTO --> STORE[runes store]
  STORE --> UI[StatusBar / tiles / spectrum]
```

Five ports in `libs/domain/src/ports.rs`; every external dependency enters through one:

| Port | Contract | Adapters |
|---|---|---|
| `StatusSource` | `query(&[ManagedPath]) -> Result<Vec<PathStatus>, StatusError>` | `FakeStatusSource`, `HttpRcClient` (wrapped by `SharedStatusSource`) |
| `RcClient` | config/validate/status/list remotes/list mounts/remote CRUD | `InMemoryRcClient`, `HttpRcClient` |
| `OverlayAdapter` | `capabilities`, `apply` | **None compiled** — `COMPILED_OVERLAY_ADAPTERS` is empty (FR-007 limitation) |
| `StateStore` | `load_preferences`, `save_preferences` | `FileStateStore` |
| `AuthProvider` | `resolve`, `verify`, `end` | `FileAuthProvider` |

Data flow, in real symbols:

1. `HttpRcClient::query_status` validates the endpoint, then `exchange` opens a loopback `TcpStream` with 5 s read/write timeouts, Basic auth, and chunked-response de-framing (`decode_chunked`).
2. `parse_contract` dispatches on `RcContractConfig` (`RCLONE_RC_CONTRACT`) to `parse_fork` (`paths[].statuses`) or `parse_upstream` (`cases[].status` / nested `vfs/dir-status`); both converge on `build_status` → `PathStatus`.
3. `StatusService::query` → `plan_candidates` (`PathClassifier` lexical containment) → `BatchCoalescer::plan_cycle` (dedupe, ≤50 per batch, ≤4 batches) → retries via `RetryPolicy` → `present_current` (drops stale/future) → synthetic `Unmanaged` entries.
4. `query_status_impl` maps results through `StatusDto::observed` (wall-clock `observed_at` in ms) to the webview.
5. Frontend: `createTauriStatusClient` validates DTOs → `createStatusStore` (runes, single-flight refresh) → `StatusBar`/`StatusTile`/`StateSpectrum`.

Domain shapes:

- **`CanonicalState`** (`libs/domain/src/model.rs`): fixed order `LocalAvailable, RemoteOnly, Partial, PendingUpload, Uploading, Error, Unavailable, Disconnected, CacheRestarting, Unmanaged`. Percentage exists only for `PendingUpload`/`Uploading`, capped at 100.
- **`PathStatus`**: `path`, `mount_id`, `state`, `percentage`, `observed_at` (adapter tick, not wall clock), `stale`, `generation`; `is_current_as_of(now)` rejects stale and future observations.
- **`OverlayDecision`**: `badge`, optional `percentage_label`, `source_generation`, `decided_at`; `None` for stale/future/`Unmanaged`; changes compare only `generation`.
- **`RemoteLifecycle`**: `Invalid > Connected > Disconnected`, projected from config + current mounts + current VFS. `project_remote_lifecycles` matches `MountEntry::remote_name()` (text before `:`). `remote_lifecycle` synthesizes provider `"rclone"` because RC only exposes names.

Tauri bridge (`apps/desktop/src-tauri`): exactly eight commands — five read-only plus `remove_remote`, `create_remote` and `update_remote` — declared in `main.rs` + `build.rs`, allowlisted in `capabilities/default.json`.

| Command | Returns |
|---|---|
| `query_status(paths)` | `StatusDto[]` — path, state, optional percentage, stale, generation, observed_at |
| `remote_lifecycle(name, paths)` | `"Invalid" \| "Connected" \| "Disconnected"` |
| `list_remotes()` | `string[]` |
| `remote_lifecycles()` | `{ name, lifecycle }[]` |
| `overlay_support()` | `{ available, badge, percentage }` |
| `remove_remote(name)` | `null` — deletes one configured remote via `/config/delete`; fixed, secret-free errors |
| `create_remote(name, provider, parameters)` | `null` — creates a remote via `/config/create`; `parameters` may carry credentials and is never logged, echoed or persisted |
| `update_remote(name, parameters)` | `null` — merges parameters into one configured remote via `/config/update`; values are opaque and never logged, echoed or persisted |

No endpoint, credential or raw RC payload crosses IPC. Mutations are limited to `remove_remote` (name only), `create_remote` (name, provider and an opaque parameter map) and `update_remote` (name and an opaque parameter map); `RemoteService::update` and `OverlayDecisionService` exist and are unit-tested but have **no production caller**.

## Key Directories

| Path | Purpose |
|---|---|
| `libs/domain/src/` | `ports.rs`, `model.rs`, `error.rs`, `service/` (status, classifier, batching, degradation, overlay, remotes, lifecycle) |
| `libs/infra/src/rc/` | `http_client.rs`, `auth.rs`, `client.rs`, `contract/{fork,upstream,config}` |
| `libs/infra/src/storage/` | `file_state_store.rs`, `path_validator.rs`, `secure_file.rs` |
| `libs/infra/src/fake.rs` | deterministic `FakeStatusSource` |
| `apps/desktop/src/lib/api` | Tauri clients + DTO validation (`tauri.ts`, `remotes.ts`, `overlay.ts`) |
| `apps/desktop/src/lib/stores` | runes stores + deterministic mocks (`*.svelte.ts`) |
| `apps/desktop/src/lib/components` | `StatusBar`, `StatusTile`, `StateSpectrum`, `RemoteManager`, `OverlayNotice`, `PathManager` |
| `apps/desktop/src/lib/design` | `states.ts` (label/tone/icon per state), `Icon`, `ThemeToggle`, `BrandMark` |
| `apps/desktop/src/lib/styles` | `tokens.css` (`--ds-*`), `base.css`, `components.css` |
| `apps/desktop/src/routes` | `+page.ts` (`?paths=`), `+layout.svelte`, `/design-system` guide |
| `apps/desktop/src-tauri/src` | `main.rs` wiring, `state.rs`, `commands/`, `dto.rs` |
| `apps/desktop/tests/e2e/` | Playwright specs against `?mock=1` |
| `tests/` | `status_source_contract.rs`, `contract/` fixtures + conformance runner |
| `scripts/ci/` | deterministic SDD/DAG/append-only/secrets gates + opt-in RC lab probes |
| `specs/`, `.specify/`, `docs/adr/`, `docs/governance/` | SDD artifacts, constitution, STATE, ADRs, gate baselines |

## Development Commands

Authoritative gate at repo root — linear, `set -eu`, no conditionals:

```bash
bash verify.sh
```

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
npm --prefix apps/desktop ci            # never npm install
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e
bash scripts/ci/check_secrets.sh
```

The Tauri crate is a **separate workspace** and is not covered by those `cargo` steps. CI checks it before `verify.sh`; run these when touching `src-tauri`:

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
npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/status_store.spec.ts
npm --prefix apps/desktop run dev        # Vite dev server
python3 scripts/ci/check_work_order_dag.py --self-test
```

`scripts/ci/rc_lab_probe*.sh` are opt-in lab probes; the plain probe needs `rclone` + `curl`, and the systemd wrapper also needs `systemd-run`/`systemctl`/`pgrep`/`timeout`. Never part of the gate. A red gate blocks commit/PR — never edit policy, a baseline, a timeout or a check to get green.

## Code Conventions & Common Patterns

**Rust.** Edition 2021, resolver 2, toolchain `1.100.0`, `max_width = 100`, `clippy::pedantic = "deny"` in `[workspace.lints]` plus `-D warnings` on the CLI. `#![forbid(unsafe_code)]` in the crate roots (`libs/domain/src/lib.rs`, `libs/infra/src/lib.rs`, `apps/desktop/src-tauri/src/{main,lib}.rs`) — not in every test file. No `.unwrap()`/`.expect()` in runtime code (`build.rs` uses one at build time). `publish = false` everywhere.

**Errors.** `thiserror` enums in domain (`StatusError`, `AuthError`, `OverlayError`, `StoreError`); `Result<T, E>` + `?`. Tauri commands convert every failure to a fixed, secret-free `String`. `query_status` keeps a `Result` shape for IPC stability but never returns `Err`; source failures become degraded canonical states.

**Async.** Ports use RPITIT (`impl Future<Output = …> + Send`); domain and infra have no async runtime. `HttpRcClient` implements `async fn` over synchronous `std`. `StateStore`/`AuthProvider` are synchronous. Tokio appears only as a Tauri dev-dependency/test macro.

**Dependency injection.** Domain defines ports; infra implements adapters; `AppState` holds `Arc<dyn ErasedStatusSource>` / `Option<Arc<dyn ErasedRcClient>` plus a shared `Arc<AtomicU64>` generation allocator. Services take ports as generic parameters (`StatusService<'_, S>`), never construct adapters. New external dependency ⇒ new port + adapter pair.

**Svelte 5.** Runes only (`$state`, `$derived`, `$derived.by`, `$props`, `$effect`, `untrack`); never `export let`. Stores return getter objects so reactivity survives module boundaries. Store shape: injected client + deterministic mock, single-flight `inFlight`, background polls that do not toggle `refreshing`, idempotent `startAutoRefresh` returning a stop function, state cleared on failure. Polling: status 2 s (`App.svelte`), remotes store defaults to 5 s and is overridden to 2 s in `App.svelte`, overlay has no auto-refresh.

**Query contracts.** `?mock=1` is the only mock selector (`App.svelte`); production never falls back silently. `?paths=` is comma-separated, trimmed, deduped in order; edits use `history.replaceState`, never a reload; `PathManager` rejects commas and duplicates; no automatic path discovery.

**Design system.** Only `--ds-*` tokens from `lib/styles/tokens.css` (dark `:root`, light `[data-theme="light"]`). No raw hex in components, no parallel palette, no new font. Tailwind v4 is normative but **deferred** — no plugin or stylesheet is configured; do not add one casually. Every canonical state carries text + icon + tone (`lib/design/states.ts`). 44 px targets, visible focus, `prefers-reduced-motion` honored. `/design-system` is the living guide.

**Security invariants.**
- RC endpoint must be loopback (`localhost`, `127.0.0.1`, `::1`) and validated **before any socket**; `parse_endpoint` accepts only `http://`, rejects userinfo and port 0; non-loopback requires auth.
- Basic auth; 5 s read/write timeouts; credential files rejected when `mode & 0o077 != 0`.
- Constant-time credential compare via `subtle::ConstantTimeEq`.
- `PathValidator` resolves symlinks with a 40-hop cap and rejects escapes; persistence uses atomic `0o600` files in `0o700` directories.
- `FileStateStore` accepts exactly the six preference keys and rejects foreign JSON fields.
- Credential **values** never appear in `Debug`, DTOs or errors (`CredentialRef`, `AuthSession`, `HttpRcClient` redaction). Endpoints and filesystem paths do still appear in some `Debug` impls and `StoreError` payloads — do not assume otherwise when adding logging.

**Process.** SDD order `constitution → … → implement → converge → validate → release`; `converge.md` is append-only and hash-baselined. Portarias R1, R3–R7 apply (R1 `Veredito: go`; R3 max three clarifications; R4 approved `validate.md` before R7; R5 only with a reported bug; R6 `T###` → issue after `analyze`; R7 SemVer + changelog + rollback + communication). Evidence labels: `[EV]`, `[NV]`, `[INF]`, `[TRANS]`; `[NV]` never becomes `[EV]` by inference. LLM review is advisory, never a gate.

**Git.** Work on `dev`; verify `origin/main` is an ancestor before promoting; no force-push, protection bypass or gate relaxation. Stage explicit paths, one nested repo per task. Conventional Commits in PT-BR with repo scope (e.g. `fix(cycle-035): …`). Naming: `snake_case`/`PascalCase`; tests `*_contract.rs`, `*_proptest.rs`, `*.spec.ts`; specs `NNN-slug/`; tasks `T###`; ADRs `NNNN-slug.md`; branches `feature/<NNN>-<slug>`.

## Important Files

| File | Why |
|---|---|
| `libs/domain/src/ports.rs` | all five port contracts |
| `libs/domain/src/model.rs` | `CanonicalState`, `PathStatus`, `Preference`, `RcConfig`, `OverlayDecision`, `OverlaySupport`, constant-time verify |
| `libs/domain/src/service/status_service.rs` | batch/retry/present orchestration |
| `libs/domain/src/service/remote_lifecycle.rs` | pure lifecycle projection (panel + per-remote) |
| `libs/domain/src/service/{path_classifier,batch_coalescer,degradation}.rs` | containment, 50×4 batching, retry→state mapping |
| `libs/infra/src/rc/http_client.rs` | RC transport, endpoint parsing, remote endpoints |
| `libs/infra/src/rc/contract/mod.rs` | fork/upstream parsing, state priority table |
| `libs/infra/src/storage/*.rs` | atomic `0o600` persistence, containment, preference allowlist |
| `apps/desktop/src-tauri/src/main.rs` | env wiring, `AppState`, handler registration |
| `apps/desktop/src-tauri/{build.rs,capabilities/default.json}` | command manifest + ACL allowlist (must match) |
| `apps/desktop/src-tauri/src/dto.rs` | IPC sanitization and state/lifecycle name mapping |
| `apps/desktop/src/lib/stores/status.svelte.ts` | presentation filtering, single-flight refresh, mock |
| `apps/desktop/src/lib/design/states.ts` | canonical state metadata (label/tone/icon) |
| `apps/desktop/src/routes/design-system/+page.svelte` | living design-system guide |
| `verify.sh`, `.github/workflows/ci.yml` | authoritative local gate and CI |
| `.specify/memory/{constitution.md,STATE.md}` | binding principles; current verified state |
| `docs/governance/*.json` | completeness, task-ID and converge baselines |

## Runtime/Tooling Preferences

| Item | Value |
|---|---|
| Rust | channel `1.100.0` (`rust-toolchain.toml`, `clippy.toml` msrv), edition 2021, lockfile v4 |
| Cargo tools | nextest `0.9.149`, cargo-deny `0.20.2`, cargo-audit `0.22.2` (CI pins) |
| Tauri | `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"` — exact pins, keep them |
| Node | CI uses 22; **no repo-level pin** (`engines`/`.nvmrc` absent) |
| Package manager | npm only, `package-lock.json` v3; `npm ci` for gates; no pnpm/yarn/bun |
| Frontend | Svelte 5, SvelteKit 2, Vite 6, Vitest 3, TypeScript 5 (strict + `checkJs`), svelte-check 4, Playwright `1.65.1` |
| Frontend lint | none configured — `svelte-check` is the static gate; no ESLint/Prettier |
| Python | 3.12, stdlib-only for `scripts/ci/` gates |
| Supply chain | `deny.toml` has only `[licenses]` (MIT, Apache-2.0, Unicode-3.0, BSD-3-Clause); no bans/sources blocks |
| Other | no `.cargo/config.toml`; `svelte.config.js` uses `adapter-auto`, no Tailwind |

Constraints that are easy to break: don't bump the Tauri pins or toolchain casually; don't run `cargo` gate commands expecting Tauri coverage — use `--manifest-path`; don't add a second package manager, ESLint/Prettier, Tailwind wiring or `.cargo/config.toml` without a deliberate decision; don't widen `deny.toml` to make a new dependency pass. `README.md`, `CONTRIBUTING.md`, `WORKFLOW.md`, `AGENTIC.md`, `scripts/run_checks.sh` and `.pre-commit-config.yaml` describe the legacy Python/GTK project or generic templates — trust `verify.sh` and this file, not their commands.

## Testing & QA

| Layer | Runner | Command | Size |
|---|---|---|---|
| Domain + infra + root contract | cargo-nextest | `cargo nextest run --workspace --locked` | `libs/domain/tests` 7 files, `libs/infra/tests` 11 files, root 2 files |
| Tauri IPC crate | `cargo test` | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | 8 files / 33 scenarios |
| Frontend unit | Vitest (Node, SSR) | `npm --prefix apps/desktop run test:unit` | 13 files / 74 `it` |
| Browser E2E | Playwright | `npm --prefix apps/desktop run test:e2e` | 5 files / 33 tests |
| Static frontend | svelte-check | `npm --prefix apps/desktop run check` | — |

- **Vitest** picks up `src/**/*.spec.ts` (`vite.config.ts`) and excludes `tests/e2e`; components are rendered with `svelte/server` and asserted on markup/`data-testid`/ARIA, with `vi.useFakeTimers()` and `Promise.withResolvers` for concurrency.
- **Playwright** starts `npm run dev -- --port 4173 --host 127.0.0.1`, base URL `http://127.0.0.1:4173`, `reuseExistingServer: true`; every spec navigates to `/?mock=1` and drives mocks through `window.__statusPanel` / `__overlayPanel` / `__remotesPanel`.
- **Property tests:** `proptest` at 256 cases for domain invariants (canonical state set/order, upload-only 0–100 percentage, `Unmanaged` immutability, generation monotonicity, lifecycle totality) and 64 for preference round-trip + exact six-key persistence.
- **Contract conformance:** `tests/contract/run_conformance.rs` compiles fixtures via `include_str!` and asserts fork == upstream on 20 cases (10 states × 2 mounts), hard-failing on count drift.
- **Test conventions:** RED before GREEN with captured RED evidence in test headers; `tempfile` or RAII `TestDir` for I/O; loopback `TcpListener` fakes instead of live rclone; manual `block_on` with `Waker::noop()` because domain/infra have no runtime; assertions that errors and `Debug` never leak credentials/tokens.
- **Coverage:** no tarpaulin/llvm-cov/grcov config, no numeric threshold, no coverage step in `verify.sh` or CI. Coverage is asserted by suite scope.
- **Tauri tests target `*_impl` functions** rather than Tauri IPC, with `FakeStatusSource` and a read-only `FakeRcBridge` carrying call counters.
- **Known `[NV]`:** real authenticated RC in the product, real FUSE mounts, file-manager overlays, Android SAF, full SC-001–SC-008/R4 evidence, release/R7, deploy. Some early tasks' original RED states are permanently unverifiable.
