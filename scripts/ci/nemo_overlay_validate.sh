#!/bin/sh
# Nemo Python overlay lifecycle validation (cycle 085), rootless.
#
# Proves, with a real Nemo on a virtual display and a real ADR 0005
# projection, the lifecycle the unit tests can only fake:
#   1. fresh: a fresh projection paints the remote/ok/syncing emblems;
#   2. expired: the same entries with a past TTL paint nothing;
#   3. swap: the same file that showed remote now projects ok, and the
#      restarted manager shows green with no stale blue;
#   4. no-extension: a Nemo without our extension opens, shows no rclone
#      emblem and logs no traceback.
# Every stage asserts the manager is alive when the screenshot is taken and
# that the screenshot is not a blank root, so a dead Nemo cannot pass a
# negative stage. With --live it also attempts one single-process repaint
# (informational, never asserted: the repaint policy belongs to the shell).
#
# Usage: scripts/ci/nemo_overlay_validate.sh [--live]
# Env:   KEEP=1 preserves the sandbox; MUTATE_DIE=1 kills Nemo before the
#        final capture (mutation check); ONLY_STAGE=fresh|expired|swap|noext
#        runs a single stage (used with MUTATE_DIE to test a negative stage).
# Exit: 0 pass, 1 validation failure, 77 not applicable (missing tool).
set -eu
umask 077

ROOT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
LIVE=0
if [ "${1:-}" = "--live" ]; then
    LIVE=1
fi

WORK=$(mktemp -d "${TMPDIR:-/tmp}/rclone-nemo-validate.XXXXXX")
KEEP=${KEEP:-0}
ONLY=${ONLY_STAGE:-all}
case "$ONLY" in
    all | fresh | expired | swap | noext) ;;
    *) echo "FAIL: ONLY_STAGE invalido: $ONLY"; exit 1 ;;
esac
run_stage() {
    [ "$ONLY" = all ] || [ "$ONLY" = "$1" ]
}
cleanup() {
    if [ "$KEEP" != 1 ]; then
        rm -rf "$WORK" 2>/dev/null || true
    else
        echo "kept workdir: $WORK"
    fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

skip() { echo "SKIP: $*"; exit 77; }

fail() {
    echo "FAIL: $*"
    for log in "$WORK"/*.log; do
        [ -f "$log" ] || continue
        echo "--- $log"
        tail -20 "$log"
    done
    exit 1
}

for tool in xvfb-run Xvfb dbus-run-session dbus-daemon nemo import python3 timeout cmp; do
    command -v "$tool" >/dev/null 2>&1 || skip "$tool ausente"
done
python3 -c 'import PIL' >/dev/null 2>&1 || skip "PIL ausente (python3-pillow)"
python3 -c 'import gi; gi.require_version("Nemo", "3.0"); from gi.repository import Nemo' >/dev/null 2>&1 \
    || skip "typelib Nemo 3.0 ausente (nemo-python)"
loader=0
for candidate in /usr/lib64/nemo/extensions-3.0/libnemo-python.so \
    /usr/lib/nemo/extensions-3.0/libnemo-python.so \
    /usr/lib/*/nemo/extensions-3.0/libnemo-python.so; do
    [ -e "$candidate" ] && loader=1
done
[ "$loader" = 1 ] || skip "loader libnemo-python.so ausente"

DEMO="$WORK/demo"
mkdir -p "$DEMO"
for name in a-remote.txt b-ok.txt c-syncing.txt; do : > "$DEMO/$name"; done

RUNTIME="$WORK/runtime"
mkdir -p "$RUNTIME/rclone-desktop-integration"
chmod 700 "$RUNTIME"
PROJECTION="$RUNTIME/rclone-desktop-integration/overlay-projection.json"
ICONS="$ROOT_DIR/shell_integration/nautilus/icons"

install_extension() {
    ext_data_home=$1
    mkdir -p "$ext_data_home/nautilus-python/extensions" "$ext_data_home/nemo-python/extensions" \
        "$ext_data_home/icons/hicolor/scalable/apps"
    for dir in "$ext_data_home/nautilus-python/extensions" "$ext_data_home/nemo-python/extensions"; do
        cp "$ROOT_DIR/shell_integration/nautilus/rclone_overlay.py" "$dir/rclone_overlay.py"
    done
    cp "$ICONS"/rclone-*.svg "$ext_data_home/icons/hicolor/scalable/apps/"
}

# write_projection <stage>: fresh | expired | swap
write_projection() {
    python3 - "$PROJECTION" "$DEMO" "$1" <<'PY'
import json, sys, time
path, demo, stage = sys.argv[1:4]
now = int(time.time() * 1000)
if stage == "expired":
    generated, expires, generation = now - 20000, now - 10000, 9
    entries = [
        {"path": f"{demo}/a-remote.txt", "badge": "remote", "state": "RemoteOnly", "generation": generation},
        {"path": f"{demo}/b-ok.txt", "badge": "ok", "state": "LocalAvailable", "generation": generation},
        {"path": f"{demo}/c-syncing.txt", "badge": "syncing", "state": "Uploading", "generation": generation},
    ]
elif stage == "swap":
    generated, expires, generation = now - 1000, now + 300000, 2
    entries = [{"path": f"{demo}/a-remote.txt", "badge": "ok",
                "state": "LocalAvailable", "generation": generation}]
else:
    generated, expires, generation = now - 1000, now + 300000, 1
    entries = [
        {"path": f"{demo}/a-remote.txt", "badge": "remote", "state": "RemoteOnly", "generation": generation},
        {"path": f"{demo}/b-ok.txt", "badge": "ok", "state": "LocalAvailable", "generation": generation},
        {"path": f"{demo}/c-syncing.txt", "badge": "syncing", "state": "Uploading", "generation": generation},
    ]
roots = [demo]
with open(path, "w", encoding="utf-8") as fh:
    json.dump({"schemaVersion": 1, "generatedAtMs": generated,
               "expiresAtMs": expires, "generation": generation,
               "roots": roots, "entries": entries}, fh)
PY
    chmod 600 "$PROJECTION"
}

# capture <stage> <demo-dir> <home>: run Nemo, require a live non-blank
# screenshot, save $WORK/<stage>.png and logs.
capture() {
    cap_stage=$1
    cap_demo=$2
    cap_home=$3
    mkdir -p "$cap_home/.cache" "$cap_home/.config"
    cat > "$WORK/gui-$cap_stage.sh" <<'GUI'
#!/bin/sh
set -eu
out=$1
base=$2
demo=$3
log=$4
import -display "$DISPLAY" -window root "$base" 2>/dev/null || true
nemo --no-desktop "$demo" >"$log" 2>&1 &
pid=$!
trap 'kill -9 "$pid" 2>/dev/null || true' EXIT
attempt=0
ready=0
while [ "$attempt" -lt 45 ]; do
    kill -0 "$pid" 2>/dev/null || { echo "NEMO_DIED" >&2; exit 3; }
    import -display "$DISPLAY" -window root "$out" 2>/dev/null || true
    if [ -s "$out" ] && [ -s "$base" ] && ! cmp -s "$out" "$base"; then
        ready=1
        break
    fi
    sleep 1
    attempt=$((attempt + 1))
done
[ "$ready" = 1 ] || { echo "NEMO_NOT_READY" >&2; exit 4; }
sleep 2
import -display "$DISPLAY" -window root "$out"
if [ "${MUTATE_DIE:-0}" = 1 ]; then
    kill -9 "$pid" 2>/dev/null || true
    sleep 1
fi
kill -0 "$pid" 2>/dev/null || { echo "NEMO_DIED_BEFORE_CAPTURE" >&2; exit 5; }
kill "$pid" 2>/dev/null || true
sleep 1
GUI
    chmod +x "$WORK/gui-$cap_stage.sh"
    if HOME="$cap_home" XDG_DATA_HOME="$cap_home/.local/share" \
        XDG_CONFIG_HOME="$cap_home/.config" XDG_CACHE_HOME="$cap_home/.cache" \
        XDG_RUNTIME_DIR="$RUNTIME" LC_ALL=C MUTATE_DIE="${MUTATE_DIE:-0}" \
        timeout 150 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" \
        sh "$WORK/gui-$cap_stage.sh" "$WORK/$cap_stage.png" "$WORK/$cap_stage.base.png" \
        "$cap_demo" "$WORK/$cap_stage.log" > "$WORK/$cap_stage.xvfb.log" 2>&1; then
        :
    else
        if grep -q NEMO_DIED_BEFORE_CAPTURE "$WORK/$cap_stage.xvfb.log" 2>/dev/null; then
            fail "$cap_stage: Nemo died before the final capture"
        elif grep -q NEMO_DIED "$WORK/$cap_stage.xvfb.log" 2>/dev/null; then
            fail "$cap_stage: Nemo died while loading"
        fi
        fail "$cap_stage: Nemo did not reach a live, painted window (see logs)"
    fi
    [ -s "$WORK/$cap_stage.png" ] || fail "$cap_stage: missing screenshot"
    if grep -q 'Traceback (most recent call last)' "$WORK/$cap_stage.log"; then
        fail "$cap_stage: python traceback in Nemo log"
    fi
    if grep -Eqi 'error loading extension|failed to load extension|rclone_overlay\.py.*(error|exception)' \
        "$WORK/$cap_stage.log"; then
        fail "$cap_stage: extension load/update error in Nemo log"
    fi
    if grep -Eqi 'segmentation fault|core dumped' "$WORK/$cap_stage.xvfb.log"; then
        fail "$cap_stage: Nemo crashed (segfault in the Xvfb log)"
    fi
}

# counts <stage>: exact pixel counts for the six badge colors, cached.
counts() {
    cnt_stage=$1
    python3 - "$WORK/$cnt_stage.png" "$WORK/$cnt_stage.counts" <<'PY'
import sys
from PIL import Image

source, target = sys.argv[1:3]
colors = {
    "remote": (0x38, 0xBD, 0xF8),
    "ok": (0x10, 0xB9, 0x81),
    "syncing": (0x00, 0x77, 0xB6),
    "partial": (0xF5, 0x9E, 0x0B),
    "error": (0xEF, 0x44, 0x44),
    "unavailable": (0x9C, 0xA3, 0xAF),
}
img = Image.open(source).convert("RGB")
width, height = img.size
pixels = img.load()
counts = {name: 0 for name in colors}
lookup = {rgb: name for name, rgb in colors.items()}
for y in range(height):
    for x in range(width):
        name = lookup.get(pixels[x, y])
        if name is not None:
            counts[name] += 1
line = " ".join(f"{name}={counts[name]}" for name in colors)
with open(target, "w", encoding="utf-8") as fh:
    fh.write(line + "\n")
print(line)
PY
}

# value <stage> <badge>: reads the cached count.
value() {
    tr ' ' '\n' < "$WORK/$1.counts" | sed -n "s/^$2=//p"
}

HOME_FRESH="$WORK/home-fresh"
HOME_EXPIRED="$WORK/home-expired"
HOME_SWAP="$WORK/home-swap"
HOME_NOEXT="$WORK/home-noext"
HOME_LIVE="$WORK/home-live"
for home in "$HOME_FRESH" "$HOME_EXPIRED" "$HOME_SWAP" "$HOME_LIVE"; do
    install_extension "$home/.local/share"
done
mkdir -p "$HOME_NOEXT/.local/share"

if run_stage fresh; then
    echo "== fresh projection: remote/ok/syncing painted"
    write_projection fresh
    capture fresh "$DEMO" "$HOME_FRESH"
    echo "   $(counts fresh)"
    [ "$(value fresh remote)" -gt 0 ] || fail "fresh: remote emblem not painted"
    [ "$(value fresh ok)" -gt 0 ] || fail "fresh: ok emblem not painted"
    [ "$(value fresh syncing)" -gt 0 ] || fail "fresh: syncing emblem not painted"
fi

if run_stage expired; then
    echo "== restarted manager with an expired projection: nothing painted"
    write_projection expired
    capture expired "$DEMO" "$HOME_EXPIRED"
    echo "   $(counts expired)"
    for badge in remote ok syncing; do
        [ "$(value expired "$badge")" -eq 0 ] || fail "expired: $badge emblem still painted"
    done
fi

if run_stage swap; then
    echo "== restarted manager after remote -> ok on the same file"
    write_projection swap
    capture swap "$DEMO" "$HOME_SWAP"
    echo "   $(counts swap)"
    [ "$(value swap ok)" -gt 0 ] || fail "swap: ok emblem not painted"
    [ "$(value swap remote)" -eq 0 ] || fail "swap: stale remote emblem still painted"
fi

if run_stage noext; then
    echo "== without the extension: manager opens, no emblem, no traceback"
    write_projection fresh
    capture noext "$DEMO" "$HOME_NOEXT"
    echo "   $(counts noext)"
    for badge in remote ok syncing; do
        [ "$(value noext "$badge")" -eq 0 ] || fail "noext: $badge emblem painted without the extension"
    done
fi

if [ "$LIVE" = 1 ] && [ "$ONLY" = all ]; then
    echo "== live repaint in one process (informational, not asserted)"
    write_projection swap
    cp "$PROJECTION" "$WORK/projection-swap.json"
    write_projection fresh
    cat > "$WORK/live.sh" <<'LIVE'
#!/bin/sh
set -eu
out_before=$1
out_after=$2
base=$3
demo=$4
log=$5
projection=$6
swap_file=$7
import -display "$DISPLAY" -window root "$base" 2>/dev/null || true
nemo --no-desktop "$demo" >"$log" 2>&1 &
pid=$!
trap 'kill -9 "$pid" 2>/dev/null || true' EXIT
attempt=0
ready=0
while [ "$attempt" -lt 45 ]; do
    kill -0 "$pid" 2>/dev/null || exit 3
    import -display "$DISPLAY" -window root "$out_before" 2>/dev/null || true
    if [ -s "$out_before" ] && ! cmp -s "$out_before" "$base"; then
        ready=1
        break
    fi
    sleep 1
    attempt=$((attempt + 1))
done
[ "$ready" = 1 ] || exit 4
sleep 2
import -display "$DISPLAY" -window root "$out_before"
cp "$swap_file" "$projection.live.tmp"
mv "$projection.live.tmp" "$projection"
: > "$demo/trigger-live.txt"
sleep 6
import -display "$DISPLAY" -window root "$out_after"
kill -0 "$pid" 2>/dev/null || exit 5
kill "$pid" 2>/dev/null || true
LIVE
    chmod +x "$WORK/live.sh"
    if HOME="$HOME_LIVE" XDG_DATA_HOME="$HOME_LIVE/.local/share" \
        XDG_CONFIG_HOME="$HOME_LIVE/.config" XDG_CACHE_HOME="$HOME_LIVE/.cache" \
        XDG_RUNTIME_DIR="$RUNTIME" LC_ALL=C \
        timeout 150 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" \
        sh "$WORK/live.sh" "$WORK/live-before.png" "$WORK/live-after.png" "$WORK/live.base.png" \
        "$DEMO" "$WORK/live.log" "$PROJECTION" "$WORK/projection-swap.json" \
        > "$WORK/live.xvfb.log" 2>&1; then
        counts live-before >/dev/null 2>&1 || true
        counts live-after >/dev/null 2>&1 || true
        echo "   before: $(cat "$WORK/live-before.counts" 2>/dev/null || echo 'n/a')"
        echo "   after:  $(cat "$WORK/live-after.counts" 2>/dev/null || echo 'n/a')"
        echo "   INFO: live repaint is not asserted; the shell owns the repaint policy"
    else
        echo "   INFO: live stage did not reach a live window (see $WORK/live.log)"
    fi
fi

echo "NEMO_OVERLAY_VALIDATE: PASS"
