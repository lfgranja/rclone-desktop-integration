#!/usr/bin/env bash
# Loader-absent degradation validation (cycle 095), containerized.
#
# Proves the recorded [NV] since cycle 084 the other way around: with our
# extension files installed per-user but WITHOUT any Python loader package
# (no python3-nautilus, no nemo-python, no python3-caja), Nautilus, Nemo and
# Caja still open normally, log no Python traceback, and simply do not paint
# our emblems. The extension is inert because no loader ever imports it.
#
# Usage: scripts/ci/loader_absent_validate.sh
# Env:   UBUNTU_IMAGE (default ubuntu:24.04), SMOKE_OUT (evidence dir).
# Exit:  0 pass, 1 failure, 77 not applicable (docker/python-PIL missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-loader-absent.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${UBUNTU_IMAGE:-ubuntu:24.04}"
NAME="rclone-loader-absent-$$"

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
docker cp "$ROOT/shell_integration/nautilus/png" "$NAME:/tmp/png" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 900 apt-get install -y -qq --no-install-recommends nautilus nemo caja \
  xvfb imagemagick dbus-x11 python3-gi tesseract-ocr >>/tmp/apt.log 2>&1 \
  || { tail -25 /tmp/apt.log; fail "apt install"; }
for loader in /usr/lib/x86_64-linux-gnu/nautilus/extensions-4/libnautilus-python.so \
    /usr/lib/x86_64-linux-gnu/nemo/extensions-3.0/libnemo-python.so \
    /usr/lib/x86_64-linux-gnu/caja/extensions-2.0/libcaja-python.so; do
  [ ! -e "$loader" ] || fail "loader presente inesperadamente: $loader"
done
echo "LOADERS_ABSENT_OK"

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p /tmp/out "$DEMO" \
  "$H/.local/share/nautilus-python/extensions" \
  "$H/.local/share/nemo-python/extensions" \
  "$H/.local/share/caja-python/extensions" \
  "$H/.local/share/icons/hicolor/scalable/apps" \
  "$H/.config" "$H/.cache" "$W/runtime/rclone-desktop-integration"
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"; : > "$DEMO/c-syncing.txt"
for d in nautilus-python nemo-python caja-python; do
  cp /tmp/rclone_overlay.py "$H/.local/share/$d/extensions/"
done
cp /tmp/rclone-*.svg "$H/.local/share/icons/hicolor/scalable/apps/"
for size in 16x16 22x22 32x32 48x48; do
  for ctx in emblems apps; do
    d="$H/.local/share/icons/hicolor/$size/$ctx"
    mkdir -p "$d"
    cp /tmp/png/$size/rclone-*.png "$d/"
  done
done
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
bin=$1; dir=$2; out=$3; log=$4
import -display "$DISPLAY" -window root /tmp/w/base.png 2>/dev/null || true
"$bin" "$dir" >"$log" 2>&1 &
pid=$!
trap 'kill -9 $pid 2>/dev/null || true' EXIT
i=0; ready=0
while [ $i -lt 45 ]; do
  kill -0 $pid 2>/dev/null || exit 3
  import -display "$DISPLAY" -window root "$out" 2>/dev/null || true
  if [ -s "$out" ] && ! cmp -s "$out" /tmp/w/base.png; then ready=1; break; fi
  sleep 1; i=$((i+1))
done
[ $ready = 1 ] || exit 4
sleep 8
import -display "$DISPLAY" -window root "$out"
kill $pid 2>/dev/null || true
GUI
chmod +x /tmp/w/gui.sh
run_manager(){
  name=$1; bin=$2
  HOME="$H" XDG_DATA_HOME="$H/.local/share" XDG_CONFIG_HOME="$H/.config" \
    XDG_CACHE_HOME="$H/.cache" XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
    timeout 150 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" \
    sh /tmp/w/gui.sh "$bin" "$DEMO" "/tmp/w/$name.png" "/tmp/w/$name.log" \
    > "/tmp/w/$name-run.log" 2>&1 || fail "$name não renderizou"
  [ -f "/tmp/w/$name.png" ] || fail "screenshot do $name ausente"
  cp "/tmp/w/$name.png" "/tmp/out/$name.png"
  cp "/tmp/w/$name.log" "/tmp/out/$name.log" 2>/dev/null || true
  echo "MANAGER_OK $name"
}
run_manager nautilus nautilus
run_manager nemo nemo
run_manager caja caja
echo "INNER_OK"
INNER
chmod +x "$OUT/inner.sh"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null

set +e
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
for m in nautilus nemo caja; do
  docker cp "$NAME:/tmp/out/$m.png" "$OUT/$m.png" >/dev/null 2>&1 || true
  docker cp "$NAME:/tmp/out/$m.log" "$OUT/$m.log" >/dev/null 2>&1 || true
done
[ "$INNER_RC" = 0 ] || fail "inner falhou (rc=$INNER_RC)"
grep -q LOADERS_ABSENT_OK "$OUT/inner.log" || fail "loaders não confirmados ausentes"

python3 - "$OUT" <<'PY'
import os, sys
from PIL import Image
out = sys.argv[1]
colors = [(0x38, 0xBD, 0xF8), (0x10, 0xB9, 0x81), (0x00, 0x77, 0xB6)]
for name in ("nautilus", "nemo", "caja"):
    path = os.path.join(out, f"{name}.png")
    if not os.path.exists(path):
        raise SystemExit(f"FAIL: screenshot ausente: {name}")
    img = Image.open(path).convert("RGB")
    px = img.load()
    counts = [sum(1 for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == c) for c in colors]
    print(f"{name}: colored px per emblem color = {counts}")
    if any(counts):
        raise SystemExit(f"FAIL: emblemas coloridos presentes sem loader no {name}")
print("DEGRADED_OK: nenhum manager pintou emblemas sem o loader")
PY
for m in nautilus nemo caja; do
  if grep -qiE "Traceback|ImportError|NameError" "$OUT/$m.log" 2>/dev/null; then
    fail "traceback Python no log do $m"
  fi
done
pass "loader_absent_validate nautilus+nemo+caja degradation-ok dir=$OUT"
