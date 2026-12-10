#!/usr/bin/env bash
# Nautilus Python overlay runtime probe (cycle 090), containerized.
#
# Runs a real Nautilus (Ubuntu 24.04) + python3-nautilus loader in a
# disposable container on a virtual display, with the real extension and a
# real ADR 0005 projection. Observed behavior (2026-12-10, visual inspection
# of the screenshot): Nautilus loads and calls the InfoProvider and accepts
# `add_emblem`, but the current grid view does NOT draw our colored emblems —
# each file shows only a tiny grey missing-image glyph. (This script alone
# does not prove the provider was called; that proof is the host probe
# recorded in the evidence.) Since cycle 091 the extension deliberately
# does not call `add_emblem` under the Nautilus namespace, so zero colored
# pixels is now guaranteed by our own guard as well as by the shell. This
# script is a tripwire: it passes while that behavior holds (window alive, no
# traceback, zero rclone-colored pixels) and fails if colored emblems ever
# appear (guard bypassed/removed AND the shell drawing them), prompting a
# revalidation of the visual commitment. It is
# opt-in lab tooling, not part of `verify.sh`; the visual confirmation itself
# is recorded in `.specify/validations/overlay-python-delivery/evidence.md`.
#
# Usage: scripts/ci/nautilus_overlay_validate.sh
# Env:   UBUNTU_IMAGE (default ubuntu:24.04), SMOKE_OUT (evidence dir).
# Exit:  0 pass (observed no-draw behavior), 1 failure or behavior change,
#        77 not applicable (docker/python-PIL missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-nautilus-validate.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${UBUNTU_IMAGE:-ubuntu:24.04}"
NAME="rclone-nautilus-validate-$$"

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
timeout 900 apt-get install -y -qq --no-install-recommends nautilus python3-nautilus \
  xvfb imagemagick dbus-x11 python3-gi tesseract-ocr >>/tmp/apt.log 2>&1 \
  || { tail -25 /tmp/apt.log; fail "apt install"; }
python3 -c 'import gi; gi.require_version("Nautilus", "4.0"); from gi.repository import Nautilus' >/dev/null 2>&1 \
  || fail "typelib Nautilus 4.0 ausente"
loader=0
for candidate in /usr/lib/x86_64-linux-gnu/nautilus/extensions-4/libnautilus-python.so \
    /usr/lib/x86_64-linux-gnu/nautilus/extensions-4.0/libnautilus-python.so \
    /usr/lib/nautilus/extensions-4/libnautilus-python.so \
    /usr/lib64/nautilus/extensions-4/libnautilus-python.so; do
    [ -e "$candidate" ] && loader=1
done
[ "$loader" = 1 ] || fail "loader libnautilus-python.so ausente"

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p /tmp/out "$DEMO" "$H/.local/share/nautilus-python/extensions" \
  "$H/.local/share/icons/hicolor/scalable/apps" "$H/.config" "$H/.cache" \
  "$W/runtime/rclone-desktop-integration"
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"; : > "$DEMO/c-syncing.txt"
cp /tmp/rclone_overlay.py "$H/.local/share/nautilus-python/extensions/"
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
nautilus /tmp/w/demo >/tmp/w/nautilus.log 2>&1 &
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
  > /tmp/w/run.log 2>&1 || fail "nautilus não renderizou (rc=$?)"
[ -f /tmp/w/shot.png ] || fail "screenshot ausente"
cp /tmp/w/shot.png /tmp/out/shot.png
cp /tmp/w/nautilus.log /tmp/out/nautilus.log 2>/dev/null || true
echo "INNER_OK"
INNER
chmod +x "$OUT/inner.sh"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null

set +e
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
docker cp "$NAME:/tmp/out/shot.png" "$OUT/shot.png" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/nautilus.log" "$OUT/nautilus.log" >/dev/null 2>&1 || true
[ "$INNER_RC" = 0 ] || fail "inner falhou (rc=$INNER_RC)"
[ -f "$OUT/shot.png" ] || fail "screenshot não copiado"

python3 - "$OUT/shot.png" <<'PY'
import sys
from PIL import Image
colors = {"remote": (0x38, 0xBD, 0xF8), "ok": (0x10, 0xB9, 0x81), "syncing": (0x00, 0x77, 0xB6)}
img = Image.open(sys.argv[1]).convert("RGB")
px = img.load()
total = 0
for name, color in colors.items():
    count = sum(1 for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == color)
    total += count
    print(f"{name}: {count} px")
if total > 0:
    raise SystemExit("BEHAVIOR CHANGED: Nautilus desenhou pixels rclone — revalidar o compromisso visual e atualizar este script")
print("OBSERVED: Nautilus 46 não desenhou os emblemas coloridos (ver inspeção visual no evidence.md)")
PY
if grep -qiE "Traceback|ImportError|NameError" "$OUT/nautilus.log" 2>/dev/null; then
  fail "traceback Python no log do Nautilus"
fi
pass "nautilus_overlay_validate observed-no-draw screenshot=$OUT/shot.png"
