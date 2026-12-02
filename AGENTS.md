# Repository Guidelines

## Project Overview

MDMV satellite: cross-platform desktop GUI for rclone in the spirit of OneDrive/Google Drive. Rust core (`libs/domain`, `libs/infra`) plus a Tauri 2 + Svelte 5 shell (`apps/desktop`). The product presents a canonical view of rclone VFS state; operational state (remotes, cache, uploads) remains owned by rclone.

Product contract: `specs/001-rclone-desktop-integration/spec.md` (FR-001–FR-022, SC-001–SC-008, user stories P1–P4). Work order: `tasks.md` (T001–T039; **none marked `[x]`** — marking requires per-task `[EV]` or explicit B9 authorization).

Authority, highest first: `.specify/memory/constitution.md` v1.3.0 → `../../STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → ADRs 0001–0004 → this file. On conflict the constitution wins.

Verified state (2026-12-01): `dev @ a096205`, `main @ fd649d6` (PR #183 merged; `main` contains `dev`). Promotion `dev → main`, release and deploy are **human-gated**; production effect is `[NV]`. `.specify/memory/STATE.md` is authoritative at its top only after live revalidation; lower entries are dated history.

## Architecture & Data Flow

Aroeira layout adapted for this project:

```
libs/domain   pure Rust, IO-free (#![forbid(unsafe_code)])
libs/infra    adapters: RC HTTP, storage, fakes
apps/desktop  Svelte 5 + Vite/Vitest/Playwright
apps/desktop/src-tauri   autonomous crate (own Cargo.lock, Tauri 2.13.0)
```

Ports live in `libs/domain/src/ports.rs`; every external dependency enters through one:

| Port | Purpose |
|---|---|
| `StatusSource` | one canonical `PathStatus` per queried path |
| `RcClient` | config, validate, status query, remote CRUD |
| `OverlayAdapter` | capabilities + apply overlay decisions |
| `StateStore` | load/save `Preference` only |
| `AuthProvider` | resolve, constant-time verify, end session |

Data flow (read-only presentation):

```
rclone RC JSON -> parse_contract (fork | upstream)
  -> Vec<PathStatus> (canonical, mount_id, observed_at, stale, generation)
  -> StatusService: classify -> batch -> bounded retry -> present-current
  -> OverlayDecisionService (dedupe by generation) | StatusDto -> Svelte UI
```

- `PathStatus::is_current_as_of(now)` rejects `stale` and future `observed_at`; stale data may be retained for diagnostics but never presented as current.
- `generation` is monotonic per observation; overlays emit a path only when its generation differs from the previous decision (`libs/domain/src/service/overlay_decision.rs`).
- `PathClassifier` resolves symlinks **lexically** (adapter supplies target text); paths outside configured mounts become `Unmanaged`.
- Lifecycle is a pure projection in `service/remote_lifecycle.rs`: `Invalid → Connected → Disconnected`, from config + mount + VFS observations at tick `now`. No RC endpoint, shell-out or persisted operational state.
- The Tauri app configures a single mount (`RCLONE_DESKTOP_MOUNT_ROOT`, mount id `"rclone"`), so `remote_lifecycle` is panel-level, not per-remote.

Tauri bridge (`apps/desktop/src-tauri`):

- Commands: `query_status`, `remote_lifecycle`, `list_remotes`. Registered in `build.rs` (`AppManifest::commands`) and granted in `capabilities/default.json`.
- Only read operations are erased into `ErasedRcClient`; no RC mutation command is exposed.
- IPC payloads are sanitized (`dto.rs`): path, state name, optional percentage, stale, generation. No endpoint, credential or parameter values.
- Startup env: `RCLONE_CREDENTIAL_ROOT` (**required**), `RCLONE_RC_ENDPOINT` (default `http://127.0.0.1:5572`), `RCLONE_DESKTOP_MOUNT_ROOT` (default `/mnt/rclone`), `RCLONE_RC_CONTRACT` (`fork` default, or `upstream`).

Security invariants: RC must be loopback (or authenticated) — validated before any socket; Basic auth; 5 s read/write timeout; credential bytes never in `Debug`/errors/logs; `StateStore` writes atomically with `0o600` via `SecureFileCreator` + `PathValidator`.

## Key Directories

| Path | Purpose |
|---|---|
| `libs/domain/src/` | `ports.rs`, `model.rs`, `error.rs`, `service/` (status, classifier, batching, degradation, overlay, remotes, lifecycle) |
| `libs/infra/src/` | `rc/` (`HttpRcClient`, in-memory client, auth, fork/upstream contracts), `storage/` (state store, path validator, secure file), `fake.rs` |
| `apps/desktop/src/` | `lib/api` (Tauri adapters), `lib/paths.ts` (`?paths=` contract), `lib/stores` (runes stores + mocks), `lib/components` (inclui `PathManager`), `lib/design` (icons, brand, theme, state metadata), `lib/styles` (tokens/base/components), `routes` (including the living `/design-system` guide) |
| `apps/desktop/src-tauri/` | Tauri entry point, `state.rs`, `commands/`, `dto.rs`, capabilities |
| `apps/desktop/tests/e2e/` | Playwright specs against `?mock=1` |
| `tests/` | cross-crate contract suite (`status_source_contract.rs`, `contract/` fixtures), wired through `libs/infra/Cargo.toml` |
| `scripts/ci/` | deterministic SDD and secrets gates |
| `.specify/` | constitution, STATE, Spec Kit workflows/templates, validations |
| `specs/001-rclone-desktop-integration/` | spec, plan, tasks, clarify, analyze, converge (append-only) |
| `docs/adr/`, `docs/governance/` | ADRs and gate baselines |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock` | legacy Python/GTK; **out of product scope**, not part of `verify.sh` |

## Development Commands

Authoritative gate at repo root:

```bash
bash verify.sh
# fmt -> clippy -> nextest -> deny -> audit -> 4 SDD gates
# -> npm ci -> svelte-check -> Vitest -> Playwright -> secrets scan
```

Rust workspace (`libs/domain`, `libs/infra`):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo deny check && cargo audit
```

Tauri crate is **outside** the root workspace and is checked separately (CI does this before `verify.sh`):

```bash
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

Frontend:

```bash
npm --prefix apps/desktop ci        # never npm install
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e
npm --prefix apps/desktop run dev
```

SDD gates (stdlib Python 3.12; no network):

```bash
python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .
bash scripts/ci/check_secrets.sh
```

## Code Conventions & Common Patterns

- **Rust**: edition 2021, toolchain pinned `1.100.0`, `max_width = 100`, `clippy::pedantic = "deny"`, `-D warnings`, `#![forbid(unsafe_code)]`. No `.unwrap()`/`.expect()` in production code.
- **Errors**: `thiserror` enums in domain (`StatusError`, `AuthError`, `OverlayError`, `StoreError`); `Result<T, E>` + `?`. Error payloads never contain secrets.
- **Async**: ports use `impl Future<Output = ...> + Send` (RPITIT) and are `Send + Sync`. Domain/infra have no async runtime; `HttpRcClient` is synchronous `std` exposed through `async fn`. Tokio exists only as a Tauri dev-dependency.
- **Dependency injection**: domain defines ports, infra implements adapters, `AppState` receives erased trait objects. Domain must not import rclone, OS, persistence, logging, auth or concrete providers.
- **Naming**: `snake_case`/`PascalCase`/`SCREAMING_SNAKE_CASE`; tests `*_contract.rs`, `*_proptest.rs`, `*.spec.ts`; specs `NNN-slug/`; tasks `T###`; ADRs `NNNN-slug.md`.
- **State/DTO**: `Preference` is the only persisted user state; no local DB. `AppState` shares an `Arc<AtomicU64>` generation allocator. `StatusDto` is the only status shape crossing IPC.
- **Svelte 5**: runes only (`$state`, `$derived`, `$props`, `$effect`), never `export let`. TS is `strict`. Stores expose getters so reactivity survives module boundaries. Mock clients are selected only by `?mock=1`; production never falls back silently. The status store starts a 2 s single-flight auto-refresh from `onMount` and returns its stop function; the manual refresh button remains.
- **Design system**: `VFS Observatory` extends the ratified MDMV system. Use only `--ds-*` tokens from `lib/styles/tokens.css`; no raw hex, parallel palette, new font dependency or Tailwind in this feature. `lib/styles/components.css` owns the double-bezel, buttons, chips, badges, progress and empty-state vocabulary. Every canonical state carries text + icon + tone (`lib/design/states.ts`); targets are 44 px, focus is visible, and `prefers-reduced-motion` is honored. `/design-system` is the living guide; `PRODUCT.md`/`DESIGN.md` are the product/visual SSOT.
- **Testing discipline**: TDD (RED before GREEN), `proptest` for invariants (ten canonical states, percentage 0–100, generation monotonicity, `Unmanaged` immutability, contract symmetry, batch limits), `tempfile` for I/O, explicit symlink/path-traversal cases.
- **Process**: SDD order `constitution → ... → implement → converge → validate → release`; `converge.md` is append-only; R4 validation precedes R7 release; LLM review is advisory, never a gate. Evidence is `[EV]` (command + output + date), `[NV]` (not verified), `[INF]` (inference) — `[NV]` never becomes `[EV]` by inference.
- **Git**: work on `dev`; keep `main` an ancestor before promoting; no force-push, protection bypass or gate relaxation. Conventional Commits in PT-BR with repo prefix.

## Important Files

| File | Why |
|---|---|
| `libs/domain/src/ports.rs` | All five port contracts |
| `libs/domain/src/model.rs` | `CanonicalState`, `PathStatus`, `Preference`, `RcConfig`, `RemoteConfig`, `OverlayDecision` |
| `libs/domain/src/service/status_service.rs` | Batch/retry/present orchestration |
| `libs/domain/src/service/overlay_decision.rs` | Generation-based overlay planning |
| `libs/domain/src/service/remote_lifecycle.rs` | Pure lifecycle projection |
| `libs/infra/src/rc/http_client.rs` | Loopback RC transport and remote CRUD endpoints |
| `libs/infra/src/rc/contract/mod.rs` | Fork/upstream parsing to canonical state |
| `libs/infra/src/storage/{file_state_store,path_validator,secure_file}.rs` | Atomic `0o600` persistence |
| `apps/desktop/src-tauri/src/main.rs` | Env wiring, `AppState`, command registration |
| `apps/desktop/src-tauri/src/commands/` | `query_status`, `remote_lifecycle`, `list_remotes` |
| `apps/desktop/src/lib/api/` | Tauri client + payload validation |
| `apps/desktop/src/lib/stores/` | Runes stores and deterministic mocks |
| `apps/desktop/src/lib/components/PathManager.svelte` | Editor de paths monitorados, sem descoberta automática |
| `apps/desktop/src/lib/styles/{tokens,base,components}.css` | Design tokens, base layer and shared component vocabulary |
| `apps/desktop/src/lib/design/` | `states.ts` canonical metadata; brand mark, icon system, theme toggle |
| `apps/desktop/src/routes/design-system/+page.svelte` | Living design system guide |
| `PRODUCT.md`, `DESIGN.md`, `docs/design-system/*.webp` | Product/visual SSOT and observed captures |
| `verify.sh`, `.github/workflows/ci.yml` | Authoritative local gate and CI |
| `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml` | Workspace, toolchain, lint, supply chain |
| `apps/desktop/package.json`, `vite.config.ts`, `playwright.config.ts` | Frontend scripts and test config |
| `.specify/memory/constitution.md` | Binding principles and portarias R1–R7 |

## Runtime/Tooling Preferences

- **Rust**: workspace members `libs/domain`, `libs/infra` (`publish = false`); Tauri crate has its own workspace and lockfile. MSRV/toolchain `1.100.0`.
- **Node**: Node 22 in CI; **npm** with `package-lock.json` v3 — do not use Bun, pnpm or yarn. Svelte 5, Vite 6, Vitest 3, TypeScript 5, Playwright 1.65.1.
- **Tauri**: exact pins `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`; no Tailwind plugin yet (deferred); no ESLint/Prettier configured.
- **Python**: only for deterministic gates (`python3`, stdlib) and the legacy tree. The legacy `scripts/run_checks.sh`, `pyproject.toml`, `uv.lock` are not the product gate.
- **CI tools**: `cargo-nextest 0.9.149`, `cargo-deny 0.20.2`, `cargo-audit 0.22.2`; CI checks the Tauri crate before invoking `verify.sh`.
- **Spec Kit**: `.specify/feature.json` points to `specs/001-rclone-desktop-integration`; extensions `github`, `bug`, `assess`.

## Testing & QA

- **Authoritative gate**: `bash verify.sh`. A red gate blocks commit/PR; never edit policy, baseline or timeout to obtain green.
- **Rust**: nextest workspace currently reports **144 tests**; Tauri crate has **10 integration tests** (2 status, 5 lifecycle, 3 list remotes) plus inline unit tests in domain/infra.
- **Root contract suite**: `tests/status_source_contract.rs` and `tests/contract/run_conformance.rs` (fork/upstream fixtures) are wired as `[[test]]` entries in `libs/infra/Cargo.toml`.
- **Frontend**: Vitest discovers `src/**/*.spec.ts` (currently 9 files / 25 tests, including tokens/states, panel/filters, paths and the living guide); Playwright runs `tests/e2e` at `127.0.0.1:4173` using `?mock=1` (currently 16 tests). `vite.config.ts` excludes `tests/e2e` from Vitest.
- **Coverage**: no tarpaulin/llvm-cov/grcov configuration or threshold exists; coverage is asserted by suite scope, not a numeric gate.
- **Deterministic gates**: SDD completeness (spec artifacts + evidence, with strict ratchet), work-order DAG (unique `T###`, no cycles/orphans), task-ID uniqueness, converge append-only prefix hash, secrets hygiene.
- **Known `[NV]`**: real authenticated RC in product, real FUSE/mount, five file-manager overlays, Android SAF, complete SC-001–SC-008/R4 evidence, release/R7, deploy. The original RED state of T005/T006/T008/T010/T028 is permanently `[NV]`.
