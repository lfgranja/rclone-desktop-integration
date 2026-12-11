#!/usr/bin/env bash
# Real-deb embedded-payload probe (cycle 090), containerized.
#
# Proves the delivery promise end to end without touching the host: installs
# the release .deb in a disposable Ubuntu container, launches the real app
# under Xvfb with no `RCLONE_OVERLAY_PAYLOAD_DIR` and an empty HOME, finds the
# Python family "Ativar" button by OCR, clicks it, and requires exactly the
# 57 payload files (script in three extension dirs + six SVG icons + 48 sized PNGs).
# It then opens real Nemo and Nautilus with a real ADR 0005 projection and
# asserts the remote/ok/syncing emblem colors are painted in both.
#
# Usage: DEB_PATH=/path/to/app.deb scripts/ci/deb_overlay_probe.sh
# Env:   DEB_PATH (required), UBUNTU_IMAGE (default ubuntu:24.04),
#        SMOKE_OUT (evidence dir).
# Exit:  0 pass, 1 failure, 77 not applicable (docker/python-PIL missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-deb-overlay.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${UBUNTU_IMAGE:-ubuntu:24.04}"
NAME="rclone-deb-overlay-$$"
DEB_PATH="${DEB_PATH:-}"

pass() { printf '%s PASS %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*" >&2; exit 1; }
skip() { printf 'SKIP: %s\n' "$*"; exit 77; }

[ -n "$DEB_PATH" ] && [ -f "$DEB_PATH" ] || fail "DEB_PATH obrigatório e existente"
command -v docker >/dev/null 2>&1 || skip "docker ausente"
docker info >/dev/null 2>&1 || skip "docker daemon inacessível"
command -v python3 >/dev/null 2>&1 || skip "python3 ausente"
python3 -c 'import PIL' >/dev/null 2>&1 || skip "PIL ausente (python3-pillow)"

cleanup() { docker rm -f "$NAME" >/dev/null 2>&1 || true; }
trap cleanup EXIT

docker image inspect "$IMAGE" >/dev/null 2>&1 || docker pull "$IMAGE" >/dev/null \
  || fail "não foi possível obter $IMAGE"
docker run -d --name "$NAME" "$IMAGE" sleep infinity >/dev/null || fail "container não iniciou"
docker cp "$DEB_PATH" "$NAME:/tmp/app.deb" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
t0=$(date +%s)
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 900 apt-get install -y -qq --no-install-recommends /tmp/app.deb xvfb imagemagick xdotool tesseract-ocr wmctrl \
  rclone curl dbus nemo nemo-python nautilus python3-nautilus >>/tmp/apt.log 2>&1 \
  || { tail -25 /tmp/apt.log; fail "apt install"; }
command -v rclone-desktop >/dev/null || fail "binário instalado ausente"

W=/tmp/w
mkdir -p "$W/cred" "$W/mount/subdir" "$W/runtime/rclone-desktop-integration" "$W/demo" /tmp/out
: > "$W/rclone.conf"
: > "$W/mount/alpha.txt"; : > "$W/mount/beta.txt"; : > "$W/mount/subdir/gamma.txt"
: > "$W/demo/a-remote.txt"; : > "$W/demo/b-ok.txt"; : > "$W/demo/c-syncing.txt"
PASS=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
(umask 077; printf 'lab:%s' "$PASS" > "$W/cred/rclone-rc"); chmod 600 "$W/cred/rclone-rc"

export DISPLAY=:99
Xvfb :99 -screen 0 1920x1400x24 >"$W/xvfb.log" 2>&1 &
XVFB=$!
dbus-daemon --session --fork --print-address >"$W/dbus.addr" 2>/dev/null || fail "dbus"
export DBUS_SESSION_BUS_ADDRESS=$(cat "$W/dbus.addr")
RCLONE_RC_USER=lab RCLONE_RC_PASS="$PASS" rclone rcd --rc-addr 127.0.0.1:5599 \
  --config "$W/rclone.conf" >"$W/rcd.log" 2>&1 &
RCD=$!
APP=
cleanup(){ [ -n "$APP" ] && kill -9 "$APP" 2>/dev/null; kill "$RCD" 2>/dev/null; kill "$XVFB" 2>/dev/null; }
trap cleanup EXIT
for _ in $(seq 1 40); do
  code=$(printf 'user = "lab:%s"\n' "$PASS" | curl -s -o /dev/null -w '%{http_code}' --max-time 2 -K - \
    -X POST -H 'Content-Type: application/json' -d '{}' http://127.0.0.1:5599/rc/noop 2>/dev/null || true)
  [ "$code" = 200 ] && break; sleep 0.25
done
[ "$code" = 200 ] || fail "rcd não ficou pronto"

env -u RCLONE_OVERLAY_PAYLOAD_DIR DISPLAY=:99 \
  WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 \
  LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 \
  RCLONE_RC_ENDPOINT=http://127.0.0.1:5599 RCLONE_CREDENTIAL_ROOT="$W/cred" \
  RCLONE_DESKTOP_MOUNT_ROOT="$W/mount" \
  rclone-desktop >"$W/app.log" 2>&1 &
APP=$!
sleep 6
kill -0 "$APP" 2>/dev/null || { cat "$W/app.log"; fail "app morreu no startup"; }
WID=$(xdotool search --name 'rclone-desktop-integration' | head -1)
[ -n "$WID" ] || fail "janela não encontrada"
xdotool windowsize "$WID" 1900 1350
sleep 3

find_python_ativar(){
  tesseract "$W/shot.png" "$W/ocr" -l eng tsv >/dev/null 2>&1 || return 1
  python3 - <<'PY'
import csv
rows = list(csv.DictReader(open('/tmp/w/ocr.tsv'), delimiter='\t'))
words = [r for r in rows if r.get('text', '').strip()]
def center(r):
    return int(r['left']) + int(r['width']) // 2, int(r['top']) + int(r['height']) // 2
label = [r for r in words if r['text'].strip().lower().startswith('nautilus')]
buttons = [r for r in words if r['text'].strip().lower() == 'ativar']
if not label or not buttons:
    print('NOT_FOUND')
    raise SystemExit(0)
top = int(label[0]['top'])
below = [r for r in buttons if int(r['top']) >= top]
pick = min(below, key=lambda r: int(r['top'])) if below else max(buttons, key=lambda r: int(r['top']))
x, y = center(pick)
print(f'CLICK {x} {y}')
PY
}

clicked=0
for attempt in 1 2 3 4 5 6; do
  import -window root "$W/shot.png" 2>/dev/null || fail "screenshot falhou"
  res=$(find_python_ativar)
  echo "OCR[$attempt] $res"
  case "$res" in
    CLICK*) x=$(echo "$res" | awk '{print $2}'); y=$(echo "$res" | awk '{print $3}'); clicked=1; break;;
  esac
  xdotool mousemove 1750 700 click --repeat 8 --delay 60 5
  sleep 2
done
[ "$clicked" = 1 ] || { tesseract "$W/shot.png" stdout 2>/dev/null | tail -20; fail "botão Ativar do grupo Python não encontrado"; }
xdotool mousemove "$x" "$y" click 1
echo "CLICKED x=$x y=$y"

files=0
icons=0
pngs=0
for _ in $(seq 1 30); do
  files=$(find /root/.local/share -path '*extensions/rclone_overlay.py' 2>/dev/null | wc -l)
  icons=$(find /root/.local/share/icons/hicolor/scalable/apps -name 'rclone-*.svg' 2>/dev/null | wc -l)
  pngs=$(find /root/.local/share/icons/hicolor -name 'rclone-*.png' 2>/dev/null | wc -l)
  [ "$files" = 3 ] && [ "$icons" = 6 ] && [ "$pngs" = 48 ] && break
  sleep 0.5
done
echo "EXTENSIONS=$files ICONS=$icons PNGS=$pngs"
find /root/.local/share \( -name 'rclone_overlay.py' -o -name 'rclone-*.svg' -o -name 'rclone-*.png' \) | sort | head -70
[ "$files" = 3 ] || { tail -20 "$W/app.log"; fail "esperava 3 cópias da extensão, obtive $files"; }
[ "$icons" = 6 ] || fail "esperava 6 ícones, obtive $icons"
[ "$pngs" = 48 ] || fail "esperava 48 PNGs sized, obtive $pngs"
grep -q InfoProvider /root/.local/share/nemo-python/extensions/rclone_overlay.py || fail "script instalado incompleto"
echo "PAYLOAD_57_OK"
sleep 1

python3 - <<'PY'
import json, time
now = int(time.time() * 1000); demo = "/tmp/w/demo"
json.dump({"schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 300000,
 "generation": 1, "roots": [demo], "entries": [
  {"path": demo + "/a-remote.txt", "badge": "remote", "state": "RemoteOnly", "generation": 1},
  {"path": demo + "/b-ok.txt", "badge": "ok", "state": "LocalAvailable", "generation": 1},
  {"path": demo + "/c-syncing.txt", "badge": "syncing", "state": "Uploading", "generation": 1}]},
 open("/tmp/w/runtime/rclone-desktop-integration/overlay-projection.json", "w"))
PY
kill -9 "$APP" 2>/dev/null; APP=
sleep 1
cat > "$W/nemo.sh" <<'GUI'
#!/bin/sh
set -e
import -display "$DISPLAY" -window root /tmp/w/nbase.png 2>/dev/null || true
nemo /tmp/w/demo >/tmp/w/nemo.log 2>&1 &
pid=$!
trap 'kill -9 $pid 2>/dev/null || true' EXIT
i=0; ready=0
while [ $i -lt 45 ]; do
  kill -0 $pid 2>/dev/null || exit 3
  import -display "$DISPLAY" -window root /tmp/w/nshot.png 2>/dev/null || true
  if [ -s /tmp/w/nshot.png ] && ! cmp -s /tmp/w/nshot.png /tmp/w/nbase.png; then ready=1; break; fi
  sleep 1; i=$((i+1))
done
[ $ready = 1 ] || exit 4
sleep 8
import -display "$DISPLAY" -window root /tmp/w/nshot.png
kill $pid 2>/dev/null || true
GUI
chmod +x "$W/nemo.sh"
HOME=/root XDG_DATA_HOME=/root/.local/share XDG_CONFIG_HOME=/root/.config XDG_CACHE_HOME=/root/.cache \
  XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
  timeout 120 sh "$W/nemo.sh" >"$W/nemo-run.log" 2>&1 || fail "nemo não renderizou (rc=$?)"
[ -f "$W/nshot.png" ] || fail "screenshot do Nemo ausente"
cp "$W/nshot.png" /tmp/out/nshot.png
cp "$W/app.log" /tmp/out/app.log 2>/dev/null || true
cp "$W/nemo.log" /tmp/out/nemo.log 2>/dev/null || true

# Nautilus stage (cycle 096): fresh projection, then the same installed
# files must make Nautilus draw the emblems from its user icon dirs.
python3 - <<'PY'
import json, time
now = int(time.time() * 1000); demo = "/tmp/w/demo"
json.dump({"schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 300000,
 "generation": 2, "roots": [demo], "entries": [
  {"path": demo + "/a-remote.txt", "badge": "remote", "state": "RemoteOnly", "generation": 2},
  {"path": demo + "/b-ok.txt", "badge": "ok", "state": "LocalAvailable", "generation": 2},
  {"path": demo + "/c-syncing.txt", "badge": "syncing", "state": "Uploading", "generation": 2}]},
 open("/tmp/w/runtime/rclone-desktop-integration/overlay-projection.json", "w"))
PY
cat > "$W/nautilus.sh" <<'GUI'
#!/bin/sh
set -e
import -display "$DISPLAY" -window root /tmp/w/nbase2.png 2>/dev/null || true
nautilus /tmp/w/demo >/tmp/w/nautilus.log 2>&1 &
pid=$!
trap 'kill -9 $pid 2>/dev/null || true' EXIT
i=0; ready=0
while [ $i -lt 45 ]; do
  kill -0 $pid 2>/dev/null || exit 3
  import -display "$DISPLAY" -window root /tmp/w/nnautilus.png 2>/dev/null || true
  if [ -s /tmp/w/nnautilus.png ] && ! cmp -s /tmp/w/nnautilus.png /tmp/w/nbase2.png; then ready=1; break; fi
  sleep 1; i=$((i+1))
done
[ $ready = 1 ] || exit 4
sleep 8
import -display "$DISPLAY" -window root /tmp/w/nnautilus.png
kill $pid 2>/dev/null || true
GUI
chmod +x "$W/nautilus.sh"
HOME=/root XDG_DATA_HOME=/root/.local/share XDG_CONFIG_HOME=/root/.config XDG_CACHE_HOME=/root/.cache \
  XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
  timeout 120 sh "$W/nautilus.sh" >"$W/nautilus-run.log" 2>&1 || fail "nautilus não renderizou (rc=$?)"
[ -f "$W/nnautilus.png" ] || fail "screenshot do Nautilus ausente"
cp "$W/nnautilus.png" /tmp/out/nautilus.png
cp "$W/nautilus.log" /tmp/out/nautilus.log 2>/dev/null || true
echo "TOTAL_SECONDS=$(( $(date +%s) - t0 ))"
echo "INNER_OK"
INNER
chmod +x "$OUT/inner.sh"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null

set +e
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
docker cp "$NAME:/tmp/out/nshot.png" "$OUT/nemo.png" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/nautilus.png" "$OUT/nautilus.png" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/nautilus.log" "$OUT/nautilus.log" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/app.log" "$OUT/app.log" >/dev/null 2>&1 || true
docker cp "$NAME:/tmp/out/nemo.log" "$OUT/nemo.log" >/dev/null 2>&1 || true
[ "$INNER_RC" = 0 ] || fail "inner falhou (rc=$INNER_RC)"
[ -f "$OUT/nemo.png" ] || fail "screenshot do Nemo não copiado"
[ -f "$OUT/nautilus.png" ] || fail "screenshot do Nautilus não copiado"
for mlog in nemo nautilus; do
  if grep -qiE "Traceback|ImportError|NameError" "$OUT/$mlog.log" 2>/dev/null; then
    fail "traceback Python no log do $mlog"
  fi
done

python3 - "$OUT/nemo.png" <<'PY'
import sys
from PIL import Image
colors = {"remote": (0x38, 0xBD, 0xF8), "ok": (0x10, 0xB9, 0x81), "syncing": (0x00, 0x77, 0xB6)}
img = Image.open(sys.argv[1]).convert("RGB")
px = img.load()
missing = []
for name, color in colors.items():
    pts = [(x, y) for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == color]
    if pts:
        xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
        print(f"{name}: {len(pts)} px bbox=({min(xs)},{min(ys)})-({max(xs)},{max(ys)})")
    else:
        print(f"{name}: 0 px")
    if len(pts) < 100:
        missing.append(name)
if missing:
    raise SystemExit(f"FAIL: emblemas ausentes/insuficientes no Nemo: {missing}")
print("NEMO_BADGES_OK")
PY

python3 - "$OUT/nautilus.png" <<'PYEOF'
import sys
from PIL import Image
colors = {"remote": (0x38, 0xBD, 0xF8), "ok": (0x10, 0xB9, 0x81), "syncing": (0x00, 0x77, 0xB6)}
img = Image.open(sys.argv[1]).convert("RGB")
px = img.load()
missing = []
for name, color in colors.items():
    count = sum(1 for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == color)
    print(f"nautilus {name}: {count} px")
    if count < 20:
        missing.append(name)
if missing:
    raise SystemExit(f"FAIL: emblemas ausentes/insuficientes no Nautilus: {missing}")
print("NAUTILUS_BADGES_OK")
PYEOF
pass "deb_overlay_probe installed=57 nemo=remote/ok/syncing nautilus=remote/ok/syncing screenshots=$OUT/nemo.png,$OUT/nautilus.png"
