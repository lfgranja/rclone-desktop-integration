#!/usr/bin/env bash
# Caja Python overlay runtime validation (cycle 090), containerized.
#
# Runs a real Caja + python3-caja (libcaja-python loader) in a disposable
# Ubuntu container on a virtual display, with the real extension and a real
# ADR 0005 projection, and asserts the three emblem icons are painted with
# their exact SVG colors. The host is never modified; the container is always
# removed. This is opt-in lab tooling, not part of `verify.sh`.
#
# Usage: scripts/ci/caja_overlay_validate.sh
# Env:   CAJA_IMAGE (default ubuntu:24.04), SMOKE_OUT (evidence dir),
#        KEEP=1 preserves the workdir, EXT=0 runs the negative control
#        (no extension; asserts zero rclone pixels).
# Exit:  0 pass, 1 validation failure, 77 not applicable (docker missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-caja-validate.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${CAJA_IMAGE:-ubuntu:24.04}"
NAME="rclone-caja-validate-$$"
EXT="${EXT:-1}"

pass() { printf '%s PASS %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*" >&2; exit 1; }
skip() { printf 'SKIP: %s\n' "$*"; exit 77; }

command -v docker >/dev/null 2>&1 || skip "docker ausente"
docker info >/dev/null 2>&1 || skip "docker daemon inacessível"
command -v python3 >/dev/null 2>&1 || skip "python3 ausente"
python3 -c 'import PIL' >/dev/null 2>&1 || skip "PIL ausente (python3-pillow)"

cleanup() { docker rm -f "$NAME" >/dev/null 2>&1 || true; }
trap cleanup EXIT

docker image inspect "$IMAGE" >/dev/null 2>&1 || docker pull "$IMAGE" >/dev/null \
  || fail "não foi possível obter $IMAGE"
docker run -d --name "$NAME" "$IMAGE" sleep infinity >/dev/null || fail "container não iniciou"

docker cp "$ROOT/shell_integration/nautilus/rclone_overlay.py" "$NAME:/tmp/rclone_overlay.py" >/dev/null
for icon in "$ROOT"/shell_integration/nautilus/icons/rclone-*.svg; do
  docker cp "$icon" "$NAME:/tmp/" >/dev/null
done

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 480 apt-get install -y -qq caja python3-caja xvfb imagemagick dbus-x11 python3-gi >>/tmp/apt.log 2>&1 \
  || { tail -25 /tmp/apt.log; fail "apt install"; }
command -v caja >/dev/null || fail "caja ausente"
python3 -c 'import gi; gi.require_version("Caja", "2.0"); from gi.repository import Caja' >/dev/null 2>&1 \
  || fail "typelib Caja 2.0 ausente"
loader=0
for candidate in /usr/lib/x86_64-linux-gnu/caja/extensions-2.0/libcaja-python.so \
    /usr/lib/caja/extensions-2.0/libcaja-python.so /usr/lib64/caja/extensions-2.0/libcaja-python.so; do
    [ -e "$candidate" ] && loader=1
done
[ "$loader" = 1 ] || fail "loader libcaja-python.so ausente"

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p "$DEMO" "$H/.local/share/caja-python/extensions" \
  "$H/.local/share/icons/hicolor/scalable/apps" "$H/.config" "$H/.cache" \
  "$W/runtime/rclone-desktop-integration" /tmp/out
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"; : > "$DEMO/c-syncing.txt"
if [ "${EXT:-1}" = 1 ]; then
  cp /tmp/rclone_overlay.py "$H/.local/share/caja-python/extensions/"
fi
cp /tmp/rclone-*.svg "$H/.local/share/icons/hicolor/scalable/apps/"
python3 - <<'PY'
import json, time
now = int(time.time() * 1000)
demo = "/tmp/w/demo"
json.dump({
    "schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 300000,
    "generation": 1, "roots": [demo],
    "entries": [
        {"path": demo + "/a-remote.txt", "badge": "remote", "state": "RemoteOnly", "generation": 1},
        {"path": demo + "/b-ok.txt", "badge": "ok", "state": "LocalAvailable", "generation": 1},
        {"path": demo + "/c-syncing.txt", "badge": "syncing", "state": "Uploading", "generation": 1},
    ],
}, open("/tmp/w/runtime/rclone-desktop-integration/overlay-projection.json", "w"))
PY
cat > /tmp/w/gui.sh <<'GUI'
#!/bin/sh
set -e
import -display "$DISPLAY" -window root /tmp/w/base.png 2>/dev/null || true
caja /tmp/w/demo >/tmp/w/caja.log 2>&1 &
pid=$!
trap 'kill -9 $pid 2>/dev/null || true' EXIT
i=0; ready=0
while [ $i -lt 45 ]; do
  kill -0 $pid 2>/dev/null || exit 3
  import -display "$DISPLAY" -window root /tmp/w/shot.png 2>/dev/null || true
  if [ -s /tmp/w/shot.png ] && ! cmp -s /tmp/w/shot.png /tmp/w/base.png; then ready=1; break; fi
  sleep 1; i=$((i+1))
done
[ $ready = 1 ] || exit 4
sleep 8
import -display "$DISPLAY" -window root /tmp/w/shot.png
kill $pid 2>/dev/null || true
GUI
chmod +x /tmp/w/gui.sh
HOME="$H" XDG_DATA_HOME="$H/.local/share" XDG_CONFIG_HOME="$H/.config" \
  XDG_CACHE_HOME="$H/.cache" XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
  timeout 150 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" sh /tmp/w/gui.sh \
  > /tmp/w/run.log 2>&1 || fail "caja não renderizou (rc=$?)"
[ -f /tmp/w/shot.png ] || fail "screenshot ausente"
cp /tmp/w/shot.png /tmp/out/shot.png
cp /tmp/w/caja.log /tmp/out/caja.log 2>/dev/null || true
echo "INNER_OK"
INNER
chmod +x "$OUT/inner.sh"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null

set +e
docker exec -e EXT="$EXT" "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
docker cp "$NAME:/tmp/out/shot.png" "$OUT/shot.png" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/caja.log" "$OUT/caja.log" >/dev/null 2>&1 || true
[ "$INNER_RC" = 0 ] || fail "inner falhou (rc=$INNER_RC)"
[ -f "$OUT/shot.png" ] || fail "screenshot não copiado"

python3 - "$OUT/shot.png" "$EXT" <<'PY'
import sys
from PIL import Image
path, ext = sys.argv[1], sys.argv[2]
colors = {"remote": (0x38, 0xBD, 0xF8), "ok": (0x10, 0xB9, 0x81), "syncing": (0x00, 0x77, 0xB6)}
img = Image.open(path).convert("RGB")
px = img.load()
counts = {}
for name, color in colors.items():
    pts = [(x, y) for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == color]
    counts[name] = len(pts)
    if pts:
        xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
        print(f"{name}: {len(pts)} px bbox=({min(xs)},{min(ys)})-({max(xs)},{max(ys)})")
    else:
        print(f"{name}: 0 px")
if ext == "0":
    if any(counts.values()):
        raise SystemExit("FAIL: emblemas rclone presentes sem a extensão")
    print("CONTROL: sem extensão, zero pixels rclone")
else:
    missing = [name for name, count in counts.items() if count < 100]
    if missing:
        raise SystemExit(f"FAIL: cores ausentes/insuficientes: {missing}")
    print("BADGES: remote/ok/syncing pintados")
PY
if grep -qiE "Traceback|ImportError|NameError" "$OUT/caja.log" 2>/dev/null; then
  fail "traceback Python no log do Caja"
fi
pass "caja_overlay_validate ext=$EXT screenshot=$OUT/shot.png"
