# Source: android-status

Read-only search in the main checkout (2026-12-22).

- **Exists**: SAF DocumentsProvider with roots per remote, proxy-FD reads, staged writes (spec 012, validated on device 2201117TY); status travels in `mdmv_state`/`mdmv_percentage` (`RcloneDocumentsProvider.kt:286-287`), `FLAG_PARTIAL` for partial; `StatusBridge` maps `outside_any_mount` → `UNMANAGED`, errors → `UNAVAILABLE`; `GomobileStatusBridge` delegates status; tested mirrors: Rust reference `libs/domain/src/android.rs` (proptest over 212 pairs) and Kotlin `SafStatusMapper.kt`; 80 `@Test` (69 JVM + 11 instrumented).
- **"~50%"**: `ROADMAP.md:52` lists installable app, write, per-file status UI (blocked), interactive DocumentsUI `[NV]`; the first two are stale (app exists, write shipped). Remaining: per-file status UI and DocumentsUI. Contract gaps vs `android-saf-status-mapping/decision.md`: `mdmv_observed_at`/`mdmv_stale` not implemented; summary column not localized.
- **C3**: engine = Go in-process; per-file status = `defer` with trigger "quando o fork expuser uma forma de criar/registrar instância VFS sem mount nativo (ou um método RC de status que não dependa de mount)" (`android-open-document-data-path/decision.md:60-72`). **Trigger NOT satisfied** (`STATE.md:17`; fork-source read 2026-12-18).
- **Would need**: fork-side Go work first; no new Android dependency; a device for real proof; then columns (observed_at/stale, localized summary) and picker verification.
- **Effort/risk** `[INF]`: column/UI part small; the blocking part is outside this repo. Risks: never fake state, never duplicate the mapping; Android workflow non-hermetic failure at #686; custom columns may not survive DocumentsUI.
