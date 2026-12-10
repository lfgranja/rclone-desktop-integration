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
- Nautilus is provider-only by validated observation: the provider is loaded
  and called and `add_emblem` is accepted (host probe and an Ubuntu 24.04
  sandbox running Nautilus 46), but the current grid view does not draw the
  colored emblems (a tiny grey missing-image glyph appears instead, also with
  `scalable/emblems` icons, a local `index.theme` and a refreshed icon cache).
  The visual commitment is therefore Nemo + Caja; revalidate Nautilus if the
  shell changes (`scripts/ci/nautilus_overlay_validate.sh` is a tripwire).
  The extension therefore does not call `add_emblem` under the Nautilus
  namespace at all, avoiding the missing-image glyph on projected files.
- The extension only reads the ADR 0005 projection; it never calls rclone and
  never reads credentials.

## Validation

Opt-in lab scripts (not part of `verify.sh`):

- `scripts/ci/caja_overlay_validate.sh` — real Caja in a disposable container,
  exact emblem pixel counts; `EXT=0` runs the negative control.
- `scripts/ci/nautilus_overlay_validate.sh` — real Nautilus 46 in a disposable
  container; passes only while no colored emblems appear (the extension's
  Nautilus guard guarantees this today) and fails if they ever do.
- `scripts/ci/deb_overlay_probe.sh` — installs a release `.deb`, clicks the
  Python family button by OCR, requires the nine payload files and then checks
  the emblems in a real Nemo.
