# Requirements Quality Checklist — Embedded Python overlay payload

- [x] Each FR is testable and has an observable outcome (install/remove/state, precedence).
- [x] The precedence is decided (env > embedded > XDG) and the invalid-override behavior is explicit (fail, no silent fallback).
- [x] Success criteria are measurable without naming implementation internals.
- [x] Edge cases cover missing HOME/XDG, read-only destination, partial install, missing build assets.
- [x] Non-goals are explicit: no runtime download, no new persistent state, no Windows/macOS, no loader packaging.
- [x] Rollback is concrete (revert the PR; files removed by the existing uninstall).
- [x] The Tauri-crate gate and the opt-in lab validator are named; neither is silently skipped.
