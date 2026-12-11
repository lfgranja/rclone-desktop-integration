# Dolphin overlay spike (Linux, KDE)

Thin Dolphin extension reading the ephemeral overlay projection published by the
app (ADR 0005). It answers O(1) from an in-memory cache fed by a
`QFileSystemWatcher`; `getOverlays()` never queries rclone, spawns a process or
touches the network. Badges come from `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json`
and disappear when the snapshot expires (TTL) or the app stops publishing.

This is a **spike**: it is not installed by the app, not packaged, and it does
not make the platform "supported". The assessment in
`.specify/assessments/overlay-integrations/` records the gates that must pass
before any of that.

## Lite actions plugin (spec 005, cycle 106)

`rcloneactionplugin.cpp` adds the file-item actions ("Atualizar listagem" /
"Copiar link público") to Dolphin's context menu, gated by the app-side
broker over the same Unix socket the Nautilus menu uses. It is installed
by the app only when the payload carries `rcloneaction.so`; older payloads
simply keep emblems without actions. Validate it with
`scripts/ci/dolphin_menu_validate.sh` (containerized Fedora 45 build +
real Dolphin + fake broker; menu shown with broker, absent without).

## Validate (rootless, reproducible)

With the Fedora development packages installed (`sudo dnf install qt6-qtbase-devel kf6-kio-devel`):

```sh
scripts/ci/dolphin_overlay_validate.sh        # build + mapping + expiry + O(1) bench
scripts/ci/dolphin_overlay_validate.sh --gui  # also proves Dolphin paints and clears the badge
```

Measured on Fedora 44 / Dolphin 26.08.3 (2026-12-09): mapping 6/6 and expired 6/6 on the
probe; the 100k-call median stays in the microsecond range with 4 and with 10k entries
(constant-time lookup, run-to-run timing variance); and in the GUI proof an identical
projection rewrite changes **0 px** while expiry changes hundreds of pixels. The script
asserts the total changed pixels, not their geometry. It exits 77 when the toolchain is
absent, so it is safe to call from any host.

## Build without root (headers extracted from distro RPMs)

The host needs the Dolphin runtime (already present on KDE systems), but the
Qt6/KF6 development headers are extracted to a local prefix instead of being
installed system-wide:

```sh
mkdir -p /tmp/dolphin-spike/rpms /tmp/dolphin-spike/prefix
cd /tmp/dolphin-spike/rpms
dnf download --resolve --destdir . kf6-kio-devel qt6-qtbase-devel extra-cmake-modules
for r in *.x86_64.rpm *.noarch.rpm; do rpm2cpio "$r" | (cd ../prefix && cpio -idm --quiet); done
mkdir -p ../prefix/usr/lib64/qt6/bin
ln -sf /usr/lib64/qt6/bin/qtpaths ../prefix/usr/lib64/qt6/bin/qtpaths
```

The extracted CMake configs expect every Qt library file inside the prefix; for
a one-file plugin it is simpler and more reliable to drive `moc` + `g++`
directly. The CMake project in this directory follows KDE conventions
(`ECM` + `KDECMakeSettings`) but **was not configured on this host** `[NV]`:
the extracted prefix is not a complete Qt installation, so only the direct
command below was verified here.

```sh
P=/tmp/dolphin-spike/prefix/usr; B=/tmp/dolphin-spike/build; mkdir -p $B
$P/lib64/qt6/libexec/moc rcloneoverlayplugin.cpp -o $B/rcloneoverlayplugin.moc
g++ -std=c++20 -fPIC -shared -O2 -I$B \
  -I$P/include/qt6 -I$P/include/qt6/QtCore -I$P/include/qt6/QtGui \
  -I$P/include/KF6 -I$P/include/KF6/KIO -I$P/include/KF6/KIOCore -I$P/include/KF6/KCoreAddons \
  rcloneoverlayplugin.cpp -o $B/rcloneoverlay.so \
  -L$P/lib64 -lKF6KIOCore -lQt6Core -lQt6Gui
```

## Per-user install (no root)

```sh
install -Dm755 /tmp/dolphin-spike/build/rcloneoverlay.so \
  ~/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so
install -Dm644 icons/rclone-*.svg -t ~/.local/share/icons/hicolor/scalable/apps/
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor || true
```

**Measured limitation (Fedora 44, Dolphin 26.08.3):** Dolphin only scans
`~/.local/share/qt6/plugins` when the session exports
`QT_PLUGIN_PATH=$HOME/.local/share/qt6/plugins`; without it the plugin is not
loaded (the system plugin directory still works). This is the distro-dependent
packaging gate recorded as `[NV]` in the assessment.

Uninstall: remove the `.so`, the `rclone-*.svg` icons and the `QT_PLUGIN_PATH`
export; the projection file expires by TTL on its own.

## Probe (diagnostic oracle)

`probe/plugin_probe.cpp` loads the built plugin with `QPluginLoader` and asserts
the badge mapping for a fixed scenario (`DOLPHIN_PROBE_ROOT` selects the demo
root); `--expect-expired` asserts that nothing is painted (expired/future/
regressive snapshot); `--bench` times 100k calls in three repetitions. The
validation script above builds and drives it; to run it by hand, build it like
the plugin (same flags, linking `-lKF6KIOCore -lQt6Core`) and run:

```sh
plugin_probe ~/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so
plugin_probe ... --expect-expired
plugin_probe ... --bench
```

## Trust boundary

The projection is written by the same user into a `0700` runtime directory as a
`0600` file, and contains display-only badge names. The plugin nevertheless
whitelists the six badge families, requires `schemaVersion == 1`, rejects
snapshots that are expired, future-dated or generation-regressive, and only
paints paths inside the declared `roots`. A stale or forged projection can
therefore at most paint a known badge on a managed path.
