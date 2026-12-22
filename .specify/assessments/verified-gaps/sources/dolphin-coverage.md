# Source: dolphin-coverage

Read-only search (2026-12-22). `ROOT` = main checkout.

- **Implemented**: overlay plugin (`KOverlayIconPlugin`, O(1) from the projection), action plugin (broker-gated menu), probes not installed; Dolphin integration is a **spike**, not packaged (`shell_integration/dolphin/README.md:9-12`); `verify.sh` never covers it.
- **Proven [EV]**: overlay mapping/expiry/bench/GUI diff on Fedora 44 / Dolphin 26.08.3 (`README.md:33-38`); action menu items with/without broker (OCR), click-throughs on fedora:45 and fedora:44 under Xvfb (`dolphin-menu-gui/evidence.md:9-23`); Fusion widget style (`:27`); **list view** via the real UI mechanism (`:44-48`).
- **Open [NV]**: full color theme / other desktop environment (`AGENTS.md:132`), other Qt/KDE versions beyond the fedora:44/45 pair, per-user plugin loading. **The register is stale for list view** (`AGENTS.md:132`, media table) though `evidence.md:44-48` proves it.
- **Would need**: the containerized menu lab (docker, Fedora + Dolphin + Qt/KF6 dev, Xvfb, xdotool, tesseract, ImageMagick, dbus) for theme variants; `--gui` overlay lab for painting; no operator window needed.
- **Effort/risk** `[INF]`: low for extra style/color variants, medium for a second DE; product risk low (display-only spike); the real risk is false confidence from OCR/coordinate drivers (already demonstrated). CI runs only the build; a GUI job would be slow/flaky - at most scheduled/manual.
- **Assessment**: not worth a new cycle now; update the `[NV]` register and media table for list view; defer theme/DE coverage until the plugin leaves spike status, then reuse the lab as a non-blocking job.
