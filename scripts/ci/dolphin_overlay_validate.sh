#!/bin/sh
# Dolphin overlay validation (P2 spike gates 1-3), rootless.
#
# Builds the KOverlayIconPlugin and its probe against the host Qt6/KF6
# development headers and asserts, against a real projection file:
#   1. a fresh projection maps canonical badges, ignores paths outside the
#      declared roots and ignores unknown paths;
#   2. an expired projection paints nothing, even with entries present;
#   3. getOverlays stays constant-time: the 100k-call median does not grow
#      when the projection carries 10k entries instead of 4.
# With --gui (Xvfb + ImageMagick + dbus-run-session + Dolphin) it additionally
# proves by image difference that Dolphin paints the badge from the per-user
# plugin directory and clears it when the projection expires.
#
# Usage: scripts/ci/dolphin_overlay_validate.sh [--gui]
# Exit: 0 pass, 1 validation failure, 77 not applicable (missing toolchain).
set -eu
umask 077

ROOT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
GUI=0
if [ "${1:-}" = "--gui" ]; then
    GUI=1
fi

WORK=$(mktemp -d "${TMPDIR:-/tmp}/rclone-dolphin-validate.XXXXXX")
cleanup() {
    # A lingering D-Bus-activated Dolphin may recreate files while we remove
    # the tree; cleanup is best-effort and never changes the exit status.
    rm -rf "$WORK" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

DEMO="$WORK/demo"
OUTSIDE="$WORK/outside.txt"
mkdir -p "$DEMO/subdir"
for name in a-local.txt b-syncing.txt c-error.txt e-no-badge.txt; do
    : > "$DEMO/$name"
done
: > "$DEMO/subdir/d-remote.txt"
: > "$OUTSIDE"

RUNTIME="$WORK/runtime"
mkdir -p "$RUNTIME/rclone-desktop-integration"
chmod 700 "$RUNTIME"
PROJECTION="$RUNTIME/rclone-desktop-integration/overlay-projection.json"
BUILD="$WORK/build"
mkdir -p "$BUILD"

skip() {
    echo "SKIP: $*"
    exit 77
}

fail() {
    echo "FAIL: $*"
    exit 1
}

command -v g++ >/dev/null 2>&1 || skip "g++ ausente"
command -v qtpaths6 >/dev/null 2>&1 || skip "qtpaths6 ausente"
MOC="$(qtpaths6 --query QT_INSTALL_LIBEXECS)/moc"
QT_HEADERS=$(qtpaths6 --query QT_INSTALL_HEADERS)
QT_LIBS=$(qtpaths6 --query QT_INSTALL_LIBS)
KF6_HEADERS=${KF6_HEADERS:-/usr/include/KF6}
[ -x "$MOC" ] || skip "moc ausente (Fedora: qt6-qtbase-devel)"
[ -d "$QT_HEADERS" ] || skip "$QT_HEADERS ausente (Fedora: qt6-qtbase-devel)"
[ -d "$KF6_HEADERS" ] || skip "$KF6_HEADERS ausente (Fedora: kf6-kio-devel)"

write_projection() {
    now=$(date +%s%3N)
    case "$1" in
        expired)
            generated=$((now - 20000))
            expires=$((now - 10000))
            generation=9
            ;;
        large)
            generated=$((now - 1000))
            expires=$((now + 300000))
            generation=2
            ;;
        *)
            generated=$((now - 1000))
            expires=$((now + 300000))
            generation=1
            ;;
    esac
    {
        printf '{"schemaVersion":1,"generatedAtMs":%s,"expiresAtMs":%s,"generation":%s,"roots":["%s"],"entries":[' \
            "$generated" "$expires" "$generation" "$DEMO"
        printf '{"path":"%s/a-local.txt","badge":"ok","state":"LocalAvailable","generation":%s},' "$DEMO" "$generation"
        printf '{"path":"%s/b-syncing.txt","badge":"syncing","state":"Uploading","generation":%s},' "$DEMO" "$generation"
        printf '{"path":"%s/c-error.txt","badge":"error","state":"Error","generation":%s},' "$DEMO" "$generation"
        printf '{"path":"%s/subdir/d-remote.txt","badge":"remote","state":"RemoteOnly","generation":%s},' "$DEMO" "$generation"
        # Outside the declared roots: must never be painted.
        printf '{"path":"%s","badge":"ok","state":"LocalAvailable","generation":%s}' "$OUTSIDE" "$generation"
        if [ "$1" = large ]; then
            index=1
            while [ "$index" -le 10000 ]; do
                printf ',{"path":"%s/many/file-%s.txt","badge":"ok","state":"LocalAvailable","generation":%s}' \
                    "$DEMO" "$index" "$generation"
                index=$((index + 1))
            done
        fi
        printf ']}\n'
    } > "$PROJECTION"
    chmod 600 "$PROJECTION"
}

echo "== build (plugin + probe) from $ROOT_DIR"
"$MOC" "$ROOT_DIR/shell_integration/dolphin/rcloneoverlayplugin.cpp" -o "$BUILD/rcloneoverlayplugin.moc"
g++ -std=c++20 -fPIC -shared -O2 -I"$BUILD" \
    -I"$QT_HEADERS" -I"$QT_HEADERS/QtCore" -I"$QT_HEADERS/QtGui" \
    -I"$KF6_HEADERS" -I"$KF6_HEADERS/KIO" -I"$KF6_HEADERS/KIOCore" -I"$KF6_HEADERS/KCoreAddons" \
    "$ROOT_DIR/shell_integration/dolphin/rcloneoverlayplugin.cpp" -o "$BUILD/rcloneoverlay.so" \
    -L"$QT_LIBS" -lKF6KIOCore -lQt6Core -lQt6Gui
g++ -std=c++20 -O2 \
    -I"$QT_HEADERS" -I"$QT_HEADERS/QtCore" \
    -I"$KF6_HEADERS" -I"$KF6_HEADERS/KIO" -I"$KF6_HEADERS/KIOCore" \
    "$ROOT_DIR/shell_integration/dolphin/probe/plugin_probe.cpp" -o "$BUILD/plugin_probe" \
    -L"$QT_LIBS" -lKF6KIOCore -lQt6Core
echo "PASS build"

export XDG_RUNTIME_DIR="$RUNTIME"
export DOLPHIN_PROBE_ROOT="$DEMO"

echo "== fresh projection mapping (incl. outside-root path)"
write_projection fresh
"$BUILD/plugin_probe" "$BUILD/rcloneoverlay.so" || fail "fresh projection mapping"

echo "== expired projection paints nothing (entries still present)"
write_projection expired
"$BUILD/plugin_probe" "$BUILD/rcloneoverlay.so" --expect-expired \
    || fail "expired projection must paint nothing"

echo "== constant-time benchmark (4 vs 10k entries)"
write_projection fresh
"$BUILD/plugin_probe" "$BUILD/rcloneoverlay.so" --bench > "$WORK/bench-small.log" || fail "bench probe (small)"
write_projection large
"$BUILD/plugin_probe" "$BUILD/rcloneoverlay.so" --bench > "$WORK/bench-large.log" || fail "bench probe (large)"
small=$(sed -n 's/.*mediana \([0-9.,]*\) .*/\1/p' "$WORK/bench-small.log" | tr ',' '.')
large=$(sed -n 's/.*mediana \([0-9.,]*\) .*/\1/p' "$WORK/bench-large.log" | tr ',' '.')
hits=$(grep -c '(100000 hits)' "$WORK/bench-small.log" "$WORK/bench-large.log" | awk -F: '{sum += $2} END {print sum}')
[ "$hits" = 6 ] || fail "expected 6 benchmark runs with 100000 hits, got $hits"
awk -v value="$small" 'BEGIN { exit !(value != "" && value + 0 < 100) }' \
    || fail "small median ${small:-?} us/call above the 100 us bound"
awk -v value="$large" 'BEGIN { exit !(value != "" && value + 0 < 100) }' \
    || fail "large median ${large:-?} us/call above the 100 us bound"
echo "PASS median ${small} us/call (4 entries) vs ${large} us/call (10k entries)"

if [ "$GUI" = 1 ]; then
    for tool in xvfb-run dbus-run-session dolphin import compare; do
        command -v "$tool" >/dev/null 2>&1 || skip "--gui requires $tool"
    done
    HOME_DIR="$WORK/home"
    PLUGIN_DIR="$HOME_DIR/.local/share/qt6/plugins/kf6/overlayicon"
    ICON_DIR="$HOME_DIR/.local/share/icons/hicolor/scalable/apps"
    mkdir -p "$PLUGIN_DIR" "$ICON_DIR" "$WORK/shots"
    cp "$BUILD/rcloneoverlay.so" "$PLUGIN_DIR/"
    cp "$ROOT_DIR"/shell_integration/dolphin/icons/*.svg "$ICON_DIR/"

    cat > "$WORK/gui.sh" <<'GUI'
#!/bin/sh
set -eu
OUT=$1
RT=$2
DEMO=$3
PROJECTION="$RT/rclone-desktop-integration/overlay-projection.json"
dolphin "$DEMO" &
app=$!
sleep 12
import -window root "$OUT/fresh.png"
# Control: identical rewrite (new mtime, same content) must change nothing.
cp "$PROJECTION" "$PROJECTION.tmp" && mv "$PROJECTION.tmp" "$PROJECTION"
sleep 2
import -window root "$OUT/control.png"
# Expire: the same entries with a past TTL must clear every badge.
now=$(date +%s%3N)
cat > "$PROJECTION" <<EOF
{"schemaVersion":1,"generatedAtMs":$((now - 20000)),"expiresAtMs":$((now - 10000)),"generation":10,"roots":["$DEMO"],"entries":[{"path":"$DEMO/a-local.txt","badge":"ok","state":"LocalAvailable","generation":10}]}
EOF
sleep 2
import -window root "$OUT/expired.png"
kill "$app" 2>/dev/null || true
pkill -f "dolphin $DEMO" 2>/dev/null || true
GUI

    write_projection fresh
    HOME="$HOME_DIR" XDG_RUNTIME_DIR="$RUNTIME" \
        XDG_CONFIG_HOME="$HOME_DIR/.config" XDG_DATA_HOME="$HOME_DIR/.local/share" \
        XDG_CACHE_HOME="$HOME_DIR/.cache" QT_QPA_PLATFORM=xcb \
        QT_PLUGIN_PATH="$HOME_DIR/.local/share/qt6/plugins" \
        timeout 120 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" \
        sh "$WORK/gui.sh" "$WORK/shots" "$RUNTIME" "$DEMO" > "$WORK/gui.log" 2>&1 \
        || fail "GUI run did not finish (see log)"
    for shot in fresh control expired; do
        [ -s "$WORK/shots/$shot.png" ] || fail "missing screenshot $shot"
    done
    control=$(LC_ALL=C compare -metric AE -fuzz 2% "$WORK/shots/fresh.png" "$WORK/shots/control.png" null: 2>&1 || true)
    target=$(LC_ALL=C compare -metric AE -fuzz 2% "$WORK/shots/control.png" "$WORK/shots/expired.png" null: 2>&1 || true)
    control=${control%% *}
    target=${target%% *}
    for metric in "$control" "$target"; do
        case "$metric" in
            '' | *[!0-9.eE+-]*) fail "compare returned a non-numeric metric: $metric" ;;
        esac
    done
    echo "gui control diff: $control | expired diff: $target"
    awk -v c="$control" -v t="$target" 'BEGIN { exit !(c + 0 == 0 && t + 0 > 50) }' \
        || fail "GUI proof failed: control=$control target=$target"
    echo "PASS Dolphin paints badges and clears them on expiry"
fi

echo "DOLPHIN_VALIDATE: PASS"
