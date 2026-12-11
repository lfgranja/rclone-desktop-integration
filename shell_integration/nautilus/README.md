# Python overlay extension (Nautilus/Nemo/Caja)

The payload is first-party and MIT-licensed (`SPDX` header in the script); the
binary embeds and installs those same bytes.

The app compiles this payload (the script and the six `icons/rclone-*.svg`) into
the binary and installs it from memory when the user enables the Python family.
No payload directory and no network are required.

## Payload precedence

1. `RCLONE_OVERLAY_PAYLOAD_DIR` — explicit development/distro override. It must
   point at a directory containing `rclone_overlay.py` and the six icons; an
   incomplete override fails with the fixed `overlay payload is not available`
   error instead of silently falling back.
2. The **embedded payload** — the default for shipped builds.
3. An XDG payload directory (`<data dir>/rclone-desktop-integration/overlay-payload`)
   is legacy: a build without the embedded assets fails at compile time, so this
   path is unreachable in shipped binaries.

The Dolphin plugin keeps its own path-based payload installer.

## Adding or changing assets

Edit the files here and rebuild; `include_bytes!` in
`apps/desktop/src-tauri/src/commands/overlay.rs` picks them up. A source tarball
or distro packaging that omits `shell_integration/nautilus/` fails the build on
purpose (the payload is versioned with the app).

## Runtime notes

- The manager loads the extension on restart (`nautilus -q` / `nemo -q`).
- Caja runtime is validated in a disposable Ubuntu 24.04 sandbox with
  `python3-caja` (all three emblems painted; a control without the extension
  paints nothing). The host still needs the `python3-caja` package; the app
  never installs host packages.
- Nautilus draws the emblems when sized PNGs are present: cycle 093 proved
  (GNOME 46.4 sources + sandbox experiments) that the grid view gates drawing
  on `GtkIconTheme` resolving the emblem name, and SVG-only scalable installs
  do not resolve at display size — the installer therefore also writes
  pre-rendered PNGs (`png/<size>/`) into `hicolor/<size>/{emblems,apps}`.
  Validated visually in an Ubuntu 24.04 sandbox (Nautilus 46, Adwaita);
  non-default themes and list view remain `[NV]`.
- The extension only reads the ADR 0005 projection for emblems; it never calls
  rclone directly and never reads credentials. Since spec 005 (cycle 105), the
  Nautilus namespace also gets a `MenuProvider` ("Atualizar listagem" /
  "Copiar link público") that talks verb+paths-only to the app-side broker
  socket; Nemo/Caja stay emblem-only. No menu appears when the app is closed.

## Validation

Opt-in lab scripts (not part of `verify.sh`):

- `scripts/ci/caja_overlay_validate.sh` — real Caja in a disposable container,
  exact emblem pixel counts; `EXT=0` runs the negative control.
- `scripts/ci/nautilus_overlay_validate.sh` — real Nautilus 46 in a disposable
  container; asserts the colored emblems are drawn (positive assertion).
- `scripts/ci/deb_overlay_probe.sh` — installs a release `.deb`, clicks the
  Python family button by OCR, requires the 57 payload files and then checks
  the emblems in a real Nemo.
