#!/usr/bin/env bash
# Nautilus Python overlay runtime validation (cycles 090-097), containerized.
#
# Runs a real Nautilus (Ubuntu 24.04) + python3-nautilus loader in a
# disposable container on a virtual display, with the real extension, the
# SVG icons and the sized PNG icons, and a real ADR 0005 projection.
# Three surfaces are asserted positively (cycle 097): the default grid view
# under Adwaita, the same folder in list view (header toggle), and the grid
# view under the Yaru icon theme (Ubuntu's default). All three colored
# emblems must be present in every screenshot. The visual confirmation
# itself is recorded under `.specify/validations/` (cycle 094/097 records).
#
# Usage: scripts/ci/nautilus_overlay_validate.sh
# Env:   UBUNTU_IMAGE (default ubuntu:24.04), SMOKE_OUT (evidence dir).
# Exit:  0 pass (emblems drawn in all three stages), 1 failure,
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
docker cp "$ROOT/shell_integration/nautilus/png" "$NAME:/tmp/png" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 900 apt-get install -y -qq --no-install-recommends nautilus python3-nautilus \
  yaru-theme-icon xvfb imagemagick xdotool dbus-x11 python3-gi python3-pil gir1.2-gtk-4.0 tesseract-ocr >>/tmp/apt.log 2>&1 \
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
[ -d /usr/share/icons/Yaru ] || fail "tema Yaru ausente apos apt install"

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p /tmp/out "$DEMO" "$H/.local/share/nautilus-python/extensions" \
  "$H/.local/share/icons/hicolor/scalable/apps" "$H/.config" "$H/.cache" \
  "$W/runtime/rclone-desktop-integration"
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"; : > "$DEMO/c-syncing.txt"
cp /tmp/rclone_overlay.py "$H/.local/share/nautilus-python/extensions/"
cp /tmp/rclone-*.svg "$H/.local/share/icons/hicolor/scalable/apps/"
for size in 16x16 22x22 32x32 48x48; do
  for ctx in emblems apps; do
    d="$H/.local/share/icons/hicolor/$size/$ctx"
    mkdir -p "$d"
    cp /tmp/png/$size/rclone-*.png "$d/"
  done
done

write_projection(){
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
}

cat > /tmp/checkcolor.py <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
px = im.load()
w, h = im.size
found = any(px[x, y] == (56, 189, 248) for y in range(0, h, 2) for x in range(0, w, 2))
sys.exit(0 if found else 1)
PY

cat > /tmp/w/gui.sh <<'GUI'
#!/bin/sh
set -e
import -display "$DISPLAY" -window root /tmp/w/base.png 2>/dev/null || true
nautilus /tmp/w/demo >"$LOG" 2>&1 &
pid=$!
trap 'kill -9 $pid 2>/dev/null || true' EXIT
i=0; ready=0
while [ $i -lt 45 ]; do
  kill -0 $pid 2>/dev/null || exit 3
  import -display "$DISPLAY" -window root "$SHOT" 2>/dev/null || true
  if [ -s "$SHOT" ] && ! cmp -s "$SHOT" /tmp/w/base.png; then ready=1; break; fi
  sleep 1; i=$((i+1))
done
[ $ready = 1 ] || exit 4
if [ "$TOGGLE" = "1" ]; then
  xdotool mousemove 717 32 click 1
  sleep 4
fi
# Wait for a stable frame: the ready loop above only proves the window
# chrome appeared; folder contents (and emblems) can still be loading.
sleep 5
found=0
attempt=0
while [ $attempt -lt 90 ]; do
  import -display "$DISPLAY" -window root "$SHOT.capture.png" 2>/dev/null || true
  if python3 /tmp/checkcolor.py "$SHOT.capture.png" 2>/dev/null; then found=1; break; fi
  sleep 2
  attempt=$((attempt+1))
done
[ $found = 1 ] || exit 5
sleep 3
import -display "$DISPLAY" -window root "$SHOT"
kill $pid 2>/dev/null || true
GUI
chmod +x /tmp/w/gui.sh

run_stage(){
  stage=$1; toggle=$2
  write_projection
  SHOT="/tmp/w/$stage.png" LOG="/tmp/w/$stage.log" TOGGLE="$toggle" \
  HOME="$H" XDG_DATA_HOME="$H/.local/share" XDG_CONFIG_HOME="$H/.config" \
    XDG_CACHE_HOME="$H/.cache" XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
    timeout 600 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" sh /tmp/w/gui.sh \
    > "/tmp/w/$stage-run.log" 2>&1 || fail "$stage não renderizou (rc=$?)"
  [ -f "/tmp/w/$stage.png" ] || fail "screenshot do estágio $stage ausente"
  cp "/tmp/w/$stage.png" "/tmp/out/$stage.png"
  cp "/tmp/w/$stage.log" "/tmp/out/$stage.log" 2>/dev/null || true
  echo "STAGE_OK $stage"
}

# Warmup: the first-ever launch in a fresh HOME spends minutes in tracker
# indexing before contents appear; run one throwaway launch so the three
# asserted stages run warm (its screenshot is discarded).
run_stage warmup 0
run_stage grid 0
run_stage list 1

# Reset persisted view mode so the Yaru stage starts from the default grid
# view (the list stage's toggle persists across launches in the same HOME).
rm -f "$H/.config/dconf/user"
mkdir -p "$H/.config/gtk-4.0" "$H/.config/gtk-3.0"
printf '[Settings]\ngtk-icon-theme-name=Yaru\n' > "$H/.config/gtk-4.0/settings.ini"
printf '[Settings]\ngtk-icon-theme-name=Yaru\n' > "$H/.config/gtk-3.0/settings.ini"
cat > /tmp/themeprobe.py <<'PY'
import gi
gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gtk, Gdk
Gtk.init()
theme = Gtk.IconTheme.get_for_display(Gdk.Display.get_default())
print("THEME", theme.get_theme_name())
PY
HOME="$H" XDG_DATA_HOME="$H/.local/share" XDG_CONFIG_HOME="$H/.config" \
  XDG_CACHE_HOME="$H/.cache" XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
  timeout 60 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" python3 /tmp/themeprobe.py \
  > /tmp/out/yaru-theme.txt 2>&1 || true
run_stage yaru 0
echo "INNER_OK"
INNER
chmod +x "$OUT/inner.sh"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null

set +e
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
for stage in grid list yaru; do
  docker cp "$NAME:/tmp/out/$stage.png" "$OUT/$stage.png" >/dev/null 2>&1 || true
  docker cp "$NAME:/tmp/out/$stage.log" "$OUT/$stage.log" >/dev/null 2>&1 || true
done
docker cp "$NAME:/tmp/out/yaru-theme.txt" "$OUT/yaru-theme.txt" >/dev/null 2>&1 || true
[ "$INNER_RC" = 0 ] || fail "inner falhou (rc=$INNER_RC)"
grep -q "THEME Yaru" "$OUT/yaru-theme.txt" 2>/dev/null || fail "tema Yaru não confirmado pela sonda GtkIconTheme"
for stage in grid list yaru; do
  [ -f "$OUT/$stage.png" ] || fail "screenshot não copiado: $stage"
done

python3 - "$OUT" <<'PY'
import os, sys
from PIL import Image
out = sys.argv[1]
colors = {"remote": (0x38, 0xBD, 0xF8), "ok": (0x10, 0xB9, 0x81), "syncing": (0x00, 0x77, 0xB6)}
for stage in ("grid", "list", "yaru"):
    img = Image.open(os.path.join(out, f"{stage}.png")).convert("RGB")
    px = img.load()
    missing = []
    for name, color in colors.items():
        count = sum(1 for y in range(img.size[1]) for x in range(img.size[0]) if px[x, y] == color)
        print(f"{stage} {name}: {count} px")
        if count < 20:
            missing.append(name)
    if missing:
        raise SystemExit(f"FAIL: emblemas ausentes/insuficientes no Nautilus ({stage}): {missing}")
grid = Image.open(os.path.join(out, "grid.png")).convert("RGB")
lst = Image.open(os.path.join(out, "list.png")).convert("RGB")
gp, lp = grid.load(), lst.load()
sampled = diff = 0
for y in range(0, grid.size[1], 4):
    for x in range(0, grid.size[0], 4):
        sampled += 1
        if gp[x, y] != lp[x, y]:
            diff += 1
print(f"grid-vs-list diff: {diff}/{sampled} sampled px")
if sampled and diff / sampled < 0.01:
    raise SystemExit("FAIL: list.png igual ao grid — o toggle de view não trocou de modo")
print("BADGES: remote/ok/syncing desenhados no Nautilus (grid, list, yaru)")
PY
for stage in grid list yaru; do
  if grep -qiE "Traceback|ImportError|NameError" "$OUT/$stage.log" 2>/dev/null; then
    fail "traceback Python no log do Nautilus ($stage)"
  fi
done
pass "nautilus_overlay_validate badges-drawn grid+list+yaru screenshots=$OUT/grid.png,$OUT/list.png,$OUT/yaru.png"
