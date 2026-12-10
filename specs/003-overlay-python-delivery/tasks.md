# Tasks: Embedded Python overlay payload

**Input**: `spec.md`, `plan.md` | **Branch**: `feature/089-embed-overlay-payload`

## Phase 1 — Infrastructure

- [x] **T001** Refactor `copy_atomic` into `write_atomic(destination, bytes, mode)` keeping Dolphin's behavior identical, with the existing tests green.
- [x] **T002** Add `install_python_overlay_bytes(extension, icons, paths)` sharing validation/atomicity/rollback with the path installer; tests: 9 files installed, idempotent remove, partial install not advertised.

## Phase 2 — Tauri

- [x] **T003** Add the embedded payload constants (`include_bytes!` for the script and six SVGs).
- [x] **T004** Implement the precedence resolver: explicit valid `RCLONE_OVERLAY_PAYLOAD_DIR` → embedded; invalid override ⇒ fixed error; document that XDG is legacy/unreachable.
- [x] **T005** Wire `install_python_overlay` to install from embedded bytes by default; tests: no payload dir/env works, override wins with distinguishable bytes, invalid override fails.

## Phase 3 — Evidence and delivery

- [x] **T006** Update command docs/README with the precedence and the source-tarball caveat; add validation roadmap/evidence.
- [ ] **T007** Run crate fmt/clippy/test, Python suite, Nemo lab validator and `verify.sh`; open PR with `Closes` for the issue mapping.

## Dependencies

T001 → T002 → T003/T004 → T005 → T006 → T007. T003 can start after T001.
