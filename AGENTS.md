# Repository Guidelines

## Project Overview

MDMV satellite: cross-platform desktop GUI for rclone in the spirit of OneDrive/Google Drive. A Rust core (`libs/domain` + `libs/infra`) presents a canonical, read-only view of rclone VFS state through a Tauri 2 + Svelte 5 shell (`apps/desktop`). Operational truth (remotes, cache, uploads) stays in rclone config + RC API; the app never duplicates it.

Product contract: `specs/001-rclone-desktop-integration/spec.md` (22 FRs, 8 SCs, 4 user stories). Work order: `tasks.md` (T001–T040, **all unchecked** — `[x]` requires per-task `[EV]` or explicit B9 authorization). Spec `002-design-system` owns the visual living guide. Release/deploy are human-gated.

Authority, highest first: `.specify/memory/constitution.md` v1.3.0 (8 principles, portarias R1–R7) → `../../STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → `docs/adr/0001..0004` → this file. On conflict the constitution wins.

Verified state (2026-12-04): `dev @ 4fe0b29`, `origin/main @ 0c40d89` (PR #200 merged by the SWE), `origin/main` is an ancestor of `dev` (3 commits ahead, 0 behind after the #203 reconciliation). `.specify/memory/STATE.md` is authoritative only at its top entry; revalidate live before quoting. Promotion `dev → main`, release and deploy are Tier 4 human actions.

## Architecture & Data Flow

Aroeira layout adapted for this repo: pure domain ← adapters ← thin surfaces.

```
libs/domain    pure Rust, IO-free, #![forbid(unsafe_code)]
libs/infra     adapters: RC HTTP, storage, deterministic fakes
apps/desktop   Svelte 5 + Vite/Vitest/Playwright
apps/desktop/src-tauri   autonomous crate (own [workspace] + Cargo.lock)
tests/         cross-crate contract suite, wired as [[test]] in libs/infra
```

Five ports in `libs/domain/src/ports.rs`; every external dependency enters through one:

| Port | Purpose |
|---|---|
| `StatusSource` | canonical `PathStatus` per queried path |
| `RcClient` | config, validate, status query, remote CRUD, mount enumeration |
| `OverlayAdapter` | capabilities + apply overlay decisions |
| `StateStore` | load/save `Preference` only |
| `AuthProvider` | resolve, constant-time verify, end session |

Data flow:

```
rclone RC JSON → HttpRcClient (loopback, Basic auth, 5 s timeout)
  → parse_contract (fork | upstream) → Vec<PathStatus>
  → PathClassifier (lexical) → BatchCoalescer (50/batch, 4/cycle)
  → StatusService (retry 4x, 50→800 ms) → present-current
  → OverlayDecisionService (per-generation dedupe) | StatusDto → Svelte
```

- `PathStatus` carries path, mount_id, state, percentage, observed_at, stale, generation. `is_current_as_of(now)` rejects stale and future observations; stale data is never presented as current.
- Ten canonical states in fixed order (`libs/domain/src/model.rs:99`): `LocalAvailable, RemoteOnly, Partial, PendingUpload, Uploading, Error, Unavailable, Disconnected, CacheRestarting, Unmanaged`. Percentage exists only for upload states, capped at 100.
- `PathClassifier` normalizes and resolves symlink targets **lexically** (adapter supplies the text); outside a mount → `Unmanaged`, query skipped.
- `StatusService` retries with a streak spanning a cycle, then emits a synthetic degraded status (`Timeout → Disconnected`; `Unauthorized|Unavailable|InvalidConfig → Unavailable`).
- Overlays emit only when `generation` differs from the previous decision; unmanaged/stale/future never emit.
- Lifecycle is a pure projection (`service/remote_lifecycle.rs`): `Invalid > Connected > Disconnected` from config + current mount + current VFS at tick `now`. `project_remote_lifecycles` maps each configured remote to `Connected` when a `/mount/listmounts` entry carries that remote name in `Fs`, `Disconnected` when configured without a mount, and `Invalid` for an empty name. No RC mutation, shell-out or persisted operational state.
- `HttpRcClient` accepts only `http://`, rejects userinfo, maps localhost → 127.0.0.1, default port 5572, and validates loopback + non-empty config before opening a socket.

Tauri bridge (`apps/desktop/src-tauri`): exactly five read-only commands — `query_status`, `remote_lifecycle`, `list_remotes`, `remote_lifecycles`, `overlay_support` — registered in `build.rs` and allowlisted in `capabilities/default.json`. `StatusDto` is the only status shape crossing IPC: path, state name, optional percentage, stale, generation and the query's wall-clock observation time in milliseconds. `RemoteLifecycleDto` carries only `{name, lifecycle}`; `OverlaySupportDto` carries only `{available, badge, percentage}`. No endpoint, credential or raw RC payload.

## Key Directories

| Path | Purpose |
|---|---|
| `libs/domain/src/` | `ports.rs`, `model.rs`, `error.rs`, `service/` (status, classifier, batching, degradation, overlay, remotes, lifecycle) |
| `libs/infra/src/rc/` | `http_client.rs`, `auth.rs`, `client.rs`, `contract/{fork,upstream,config}` |
| `libs/infra/src/storage/` | `file_state_store.rs`, `path_validator.rs`, `secure_file.rs` |
| `libs/infra/src/fake.rs` | deterministic `FakeStatusSource` |
| `apps/desktop/src/` | `lib/api` (Tauri adapters), `lib/paths.ts` (`?paths=` contract), `lib/stores` (runes + mocks), `lib/components`, `lib/design`, `lib/styles`, `routes` (incl. `/design-system`) |
| `apps/desktop/src-tauri/src/` | `main.rs` env wiring, `state.rs`, `commands/`, `dto.rs` |
| `apps/desktop/tests/e2e/` | Playwright specs against `?mock=1` |
| `tests/` | `status_source_contract.rs`, `contract/` fixtures + conformance runner |
| `scripts/ci/` | deterministic SDD, DAG, append-only, secrets gates + RC lab probes |
| `.specify/`, `specs/001-*`, `specs/002-*` | constitution, STATE, Spec Kit artifacts |
| `docs/adr/`, `docs/governance/` | ADRs and gate baselines |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`, `scripts/run_checks.sh` | legacy Python/GTK; **out of product scope**, not in `verify.sh` |

## Development Commands

Authoritative gate at repo root:

```bash
bash verify.sh
# fmt → clippy → nextest → deny → audit → 4 SDD gates
# → npm ci → svelte-check → Vitest → Playwright → secrets scan
```

It is linear under `set -eu` with no conditional steps:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo deny check && cargo audit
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

The Tauri crate is **outside** `verify.sh`; CI checks it first (bounded), so run these when touching `src-tauri`:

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
npm --prefix apps/desktop run dev       # Vite dev server
python3 scripts/ci/check_work_order_dag.py --self-test
```

`scripts/ci/rc_lab_probe*.sh` are opt-in lab probes (need `rclone` + `curl`, systemd variant); they are not part of `verify.sh`.

## Code Conventions & Common Patterns

- **Rust**: edition 2021, toolchain pinned `1.100.0` (`rust-toolchain.toml`), `max_width = 100`, `clippy::pedantic = "deny"` + `-D warnings`, `#![forbid(unsafe_code)]` in every crate/test root. No `.unwrap()`/`.expect()` in production code.
- **Errors**: `thiserror` enums in domain (`StatusError`, `AuthError`, `OverlayError`, `StoreError`); `Result<T, E>` + `?`. Error payloads and `Debug` output never contain endpoints, credentials, paths or secrets.
- **Async**: ports use `impl Future<Output = …> + Send` (RPITIT) and are `Send + Sync`. Domain and infra have no async runtime; `HttpRcClient` is synchronous `std` behind `async fn`. Tokio appears only as a Tauri dev-dependency/test macro.
- **Dependency injection**: domain defines ports; infra implements adapters; `AppState` holds erased trait objects plus a shared `Arc<AtomicU64>` generation allocator. Domain must not import rclone, OS, persistence, logging, auth or concrete providers.
- **Ports over shortcuts**: new external dependencies always enter as a port + adapter pair. Provider/model choices route through interfaces, never hardcoded.
- **Naming**: `snake_case` / `PascalCase` / `SCREAMING_SNAKE_CASE`; tests `*_contract.rs`, `*_proptest.rs`, `*.spec.ts`; specs `NNN-slug/`; tasks `T###`; ADRs `NNNN-slug.md`; Conventional Commits in PT-BR with repo prefix (e.g. `docs(cycle-029): …`).
- **State**: `Preference` is the only persisted user data (`theme, rclone_config_path, overlay_enabled, last_remote_id, contract, credential_ref`). Writes are atomic, `0o600`, through `SecureFileCreator` + `PathValidator`; foreign JSON keys are rejected on load. No local DB, cache or upload state.
- **Svelte 5**: runes only (`$state`, `$derived`, `$props`, `$effect`), never `export let`. TS `strict` (plus `checkJs`). Stores expose getters so reactivity survives module boundaries. Mocks are selected only by `?mock=1`; production never falls back silently.
- **Paths UX**: `?paths=` is comma-separated, trimmed, deduped preserving order; edits use `history.replaceState`, never a reload. `PathManager` rejects commas and duplicates; no automatic discovery.
- **Design system (VFS Observatory)**: use only `--ds-*` tokens from `lib/styles/tokens.css` (dark `:root`, light `[data-theme="light"]`). No raw hex in components, no parallel palette, no new font dependency. Tailwind v4 is normative but **deferred** — no plugin or stylesheet is configured; do not add one casually. Every canonical state carries text + icon + tone (`lib/design/states.ts`); 44 px targets, visible focus, `prefers-reduced-motion` honored. `/design-system` is the living guide.
- **Security invariants**: RC must be loopback (or authenticated) before any socket; Basic auth; 5 s read/write timeout; `FileAuthProvider` rejects credential files with group/other bits (`mode & 0o077 != 0`); `PathValidator` resolves symlinks with a 40-hop cap and rejects escapes; atomic writes use `0o600` files in `0o700` dirs. Never log or serialize secrets; Tauri commands return fixed, secret-free error strings.
- **Process**: SDD order `constitution → … → implement → converge → validate → release`; `converge.md` is append-only (hash-baselined in `docs/governance/converge-append-only-baseline.json`); R4 validation precedes R7 release; LLM review is advisory, never a gate. Evidence is `[EV]` (command + output + date), `[NV]`, `[INF]`, `[TRANS]`/`[RELATO]`; `[NV]` never becomes `[EV]` by inference.
- **Git**: work on `dev`; verify `origin/main` is an ancestor before promoting; no force-push, protection bypass or gate relaxation. One nested repo per task; stage explicit paths only.

## Important Files

| File | Why |
|---|---|
| `libs/domain/src/ports.rs` | all five port contracts |
| `libs/domain/src/model.rs` | `CanonicalState`, `PathStatus`, `Preference`, `RcConfig`, `OverlayDecision`, constant-time verify |
| `libs/domain/src/service/status_service.rs` | batch/retry/present orchestration |
| `libs/domain/src/service/overlay_decision.rs` | generation-based overlay planning |
| `libs/domain/src/service/remote_lifecycle.rs` | pure lifecycle projection (panel-level and per-remote from mounts) |
| `libs/domain/src/model.rs` | canonical models; `OverlaySupport` aggregates adapter capabilities |
| `libs/infra/src/rc/http_client.rs` | RC transport, endpoint parsing, remote endpoints |
| `libs/infra/src/rc/contract/mod.rs` | fork/upstream parsing to canonical state |
| `libs/infra/src/storage/{file_state_store,path_validator,secure_file}.rs` | atomic `0o600` persistence, containment |
| `apps/desktop/src-tauri/src/main.rs` | env wiring, `AppState`, command registration |
| `apps/desktop/src-tauri/src/{dto.rs,commands/}` | IPC sanitization; `query_status`, `remote_lifecycle`, `list_remotes`, `remote_lifecycles`, `overlay_support` |
| `apps/desktop/src/lib/api/{tauri,remotes}.ts` | Tauri clients + payload validation |
| `apps/desktop/src/lib/stores/*.svelte.ts` | runes stores, 2 s single-flight auto-refresh, deterministic mocks |
| `apps/desktop/src/lib/styles/{tokens,base,components}.css` | design tokens and shared component vocabulary |
| `apps/desktop/src/lib/design/states.ts` | canonical state metadata (label/tone/icon) |
| `apps/desktop/src/routes/design-system/+page.svelte` | living design-system guide |
| `verify.sh`, `.github/workflows/ci.yml` | authoritative local gate and CI |
| `.specify/memory/{constitution.md,STATE.md}` | binding principles; current verified state |
| `docs/adr/0001..0004` | stack, persistence/identity, egui spike, satellite adoption |

## Runtime/Tooling Preferences

- **Rust**: channel `1.100.0`; workspace members `libs/domain`, `libs/infra` (`publish = false`); Tauri crate is a separate workspace with its own `Cargo.lock`. `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"` — exact pins, keep them.
- **Node**: Node 22 in CI; **npm** with `package-lock.json` v3. No Bun, pnpm or yarn in `apps/desktop` — do not introduce a second package manager.
- **Frontend tooling**: SvelteKit 2 / Svelte 5 / Vite 6 / Vitest 3 / TypeScript 5 / Playwright 1.65.1 / svelte-check 4. **No ESLint or Prettier configured** — `svelte-check` is the frontend static gate.
- **CI tools**: `cargo-nextest 0.9.149`, `cargo-deny 0.20.2`, `cargo-audit 0.22.2`; CI installs Node, Playwright Chromium and Tauri Linux prerequisites, then checks the Tauri crate before `bash verify.sh`.
- **Python**: 3.12, stdlib-only, for deterministic gates in `scripts/ci/` and `scripts/ci/check_secrets_hygiene.py`. The root `pyproject.toml`, `uv.lock`, `requirements*.txt` belong to the legacy GTK tree and are not used by `verify.sh` or CI.
- **`.pre-commit-config.yaml` targets the legacy Python tree** (poetry, ruff, pytest, a hardcoded venv path); it is not the product gate. Prefer `verify.sh`.
- **Docs caution**: `README.md`, `CONTRIBUTING.md`, `WORKFLOW.md`, `AGENTIC.md` and `scripts/run_checks.sh` describe the legacy Python/GTK project or generic templates (`poetry`, `pytest`, `npm run lint`, file-manager extensions). Trust `verify.sh` + this file, not their commands.

## Testing & QA

- **Gate**: `bash verify.sh`; red blocks commit/PR. Never edit policy, baseline, timeout or check to obtain green.
- **Rust workspace**: `cargo nextest run --workspace --locked`. Suites: `libs/domain/tests/` (auth session, RC config, lifecycle + mount lifecycle, remote service, status proptests), `libs/infra/tests/` (HTTP client and mounts over loopback fakes, bind/auth matrix, preference proptests, secure-file permissions, state store), root `tests/status_source_contract.rs` + `tests/contract/run_conformance.rs` (20 fork/upstream cases must agree), plus inline `#[cfg(test)]` modules in domain/infra services.
- **Tauri crate**: 5 integration files / 18 scenarios (`query_status`, `remote_lifecycle`, `list_remotes`, `remote_lifecycles`, `overlay_support`), asserting DTO sanitization, fixed error strings, call counts and no config leakage. Run with `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
- **Frontend**: Vitest discovers `src/**/*.spec.ts` (13 files: paths, state metadata, status/remotes/overlay stores, Tauri clients, components, living guide), excluding `tests/e2e`. Playwright runs 5 spec files in `tests/e2e` against `http://127.0.0.1:4173` with `?mock=1`; `playwright.config.ts` starts `npm run dev -- --port 4173`.
- **Coverage**: no tarpaulin/llvm-cov/grcov config or numeric threshold exists; coverage is asserted by suite scope, not a percentage gate.
- **Deterministic gates**: SDD completeness (artifact ratchet, strict from spec 088), work-order DAG (unique `T###`, no self-edge/orphan/cycle), task-ID uniqueness, converge append-only prefix hash, secrets hygiene (private keys, PATs, AWS/Slack tokens, assignment patterns).
- **Conventions**: TDD (RED before GREEN), `proptest` for invariants (canonical states, upload-only 0–100 percentage, `Unmanaged` immutability, generation monotonicity, lifecycle totality, preference key allowlist), `tempfile` for I/O, explicit symlink/path-traversal cases that assert no secret/path leakage. Fakes and loopback TCP servers are preferred over live rclone.
- **Known `[NV]`**: real authenticated RC in product, real FUSE/mount, file-manager overlays, Android SAF, complete SC-001–SC-008/R4 evidence, release/R7, deploy. Original RED states of some early tasks are permanently `[NV]`.
