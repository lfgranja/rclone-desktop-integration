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
- Caja support is prepared (same script in `caja-python/extensions`) but the
  host loader (`python3-caja`) is not validated.
- The extension only reads the ADR 0005 projection; it never calls rclone and
  never reads credentials.
