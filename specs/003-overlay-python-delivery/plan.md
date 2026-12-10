# Implementation Plan: Embedded Python overlay payload

**Branch**: `feature/089-embed-overlay-payload` | **Date**: 2026-12-10 | **Spec**: `spec.md`

**Input**: Feature specification from `specs/003-overlay-python-delivery/spec.md`; authority `.specify/assessments/overlay-python-delivery/decision.md` (Option A).

## Summary

Compile the Python overlay payload (script + six SVGs, ~13 KB) into the Tauri binary with `include_bytes!`, and install it from memory when the user enables the family. Precedence: `RCLONE_OVERLAY_PAYLOAD_DIR` (explicit dev override, must be complete/readable; invalid ⇒ fixed error, no silent fallback) → embedded payload → XDG payload dir (legacy, no code branch; unreachable because a build without the embedded assets fails at compile time). No network, no new persistent state, no new permission.

## Technical Context

**Language/Version**: Rust 1.100 (root workspace + separate Tauri crate), Svelte 5 frontend unchanged, Python 3 extension unchanged.

**Primary Dependencies**: `rclone-infra` overlay installer, `tauri` 2.13 (crate), `include_bytes!` (std).

**Storage**: per-user extension dirs + hicolor icons only; nothing new persisted.

**Testing**: `cargo nextest` (root), Tauri crate `cargo test`, Python contract suite, `scripts/ci/nemo_overlay_validate.sh` lab, `verify.sh`.

**Target Platform**: Linux (deb); dev builds.

**Constraints**: `#![forbid(unsafe_code)]`; no `unwrap/expect` in runtime; fixed secret-free error strings; atomic writes with rollback; Tauri three registrations unchanged (no new command).

**Scale/Scope**: ~13 KB embedded; one command behavior change; no UI change.

## Constitution Check

- Read-only/rclone as source of truth: unchanged; the payload is display-only code.
- No secrets: unchanged; errors fixed.
- No new persistent state: unchanged.
- Tauri crate is a separate workspace: run its fmt/clippy/test in addition to the root gate.
- Lab tooling stays opt-in (`nemo_overlay_validate.sh`), not in `verify.sh`.

## Project Structure

### Documentation

```text
specs/003-overlay-python-delivery/
├── spec.md
├── plan.md
├── checklists/requirements-quality.md
├── tasks.md
└── evidence (validations/overlay-embed-payload)
```

### Source changes

```text
apps/desktop/src-tauri/src/commands/overlay.rs   # embedded bytes, precedence, install-from-bytes
libs/infra/src/overlays/setup.rs                 # byte-based atomic install (shared helper)
apps/desktop/src-tauri/src/commands/overlay.rs   # tests
```

`include_bytes!` paths are relative to the source file:
`../../../../../shell_integration/nautilus/rclone_overlay.py` and the six SVGs.

## Phase 0 — Research decisions

- Embedded assets by `include_bytes!` (no Tauri resources): works in dev and deb, no path resolution, no bundle config.
- Precedence decided by the operator: env > embedded > XDG (legacy).
- Invalid explicit override fails (no silent fallback) — matches the "explicit override is intentional" rule.
- The existing path-based installer stays for Dolphin; the Python path gains a bytes-based variant sharing `write_atomic`.

## Phase 1 — Design

1. Infra: refactor `copy_atomic(source, dest, mode)` into `write_atomic(dest, bytes, mode)`; keep `copy_atomic` as a thin wrapper (Dolphin unchanged).
2. Infra: add `install_python_overlay_bytes(extension: &[u8], icons: &[(&str, &[u8])], paths) -> Result<Vec<PathBuf>>` with the same validation (six known icon names), atomicity, rollback (created-only), idempotency.
3. Tauri: constants `EMBEDDED_PYTHON_EXTENSION: &[u8]` and `EMBEDDED_PYTHON_ICONS: [(&str, &[u8]); 6]`.
4. Tauri: `resolve_python_payload_source`: if `RCLONE_OVERLAY_PAYLOAD_DIR` set → validate complete+readable, else error; else embedded. No XDG for Python (documented; legacy unreachable).
5. Command: install either from the override directory (existing path function) or from the embedded bytes.
6. Tests: embedded payload completeness (non-empty script, six icons); install-from-bytes writes 9 files; remove is idempotent; override wins with distinguishable bytes; invalid override fails with the fixed error; embedded install works with no payload dir/env.

## Phase 2 — Implementation order

1. Infra `write_atomic` + bytes installer + tests.
2. Tauri embedded constants + resolver + command + tests.
3. Docs: command doc/README note on precedence.
4. Validation: crate tests, Python suite, Nemo lab validator, `verify.sh`.

## Risks & Mitigations

- **Build path fragility**: `include_bytes!` outside the crate; CI checks out the full repo. A source tarball must include `shell_integration/` (documented). If missing, compile fails (desired).
- **Binary size**: +13 KB, negligible.
- **Stale embedded payload vs app**: versioned with the app by design; no runtime update (assess DEFER).
- **XDG subpackage becomes legacy**: documented; distro can still ship the app without changes.

## Complexity Tracking

No constitution violations. One new infra function and one command branch; no new command/permission/state.
