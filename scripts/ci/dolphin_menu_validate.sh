#!/usr/bin/env bash
# Dolphin lite-actions menu validation (spec 005, cycle 106), containerized.
#
# Builds the real Dolphin plugins (overlay + action) from this tree in a
# disposable Fedora 45 container (KF6 dev packages), installs them per-user with
# QT_PLUGIN_PATH (the spike's measured load requirement), and drives a
# real Dolphin on a virtual display against a fake broker. Positive stage:
# right-clicking a file shows "Atualizar listagem" and "Baixar cópia para…"
# (OCR-confirmed), clicking both reaches the broker (REFRESH and
# DOWNLOAD_COPY click-throughs, spec 006 cycle 155), and the broker log
# shows MENU_ITEMS. Negative stage: broker down => no lite items.
# Screenshots are copied to SMOKE_OUT for visual records.
#
# Usage: scripts/ci/dolphin_menu_validate.sh
# Env:   FEDORA_IMAGE (default fedora:45), SMOKE_OUT (evidence dir).
# Exit:  0 pass, 1 failure, 77 not applicable (docker missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-dolphin-menu.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${FEDORA_IMAGE:-fedora:45}"
NAME="rclone-dolphin-menu-$$"

pass() { printf '%s PASS %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*" >&2; exit 1; }
skip() { printf 'SKIP: %s\n' "$*"; exit 77; }

command -v docker >/dev/null 2>&1 || skip "docker ausente"
docker info >/dev/null 2>&1 || skip "docker daemon inacessível"

cleanup() { docker rm -f "$NAME" >/dev/null 2>&1 || true; }
trap cleanup EXIT

docker image inspect "$IMAGE" >/dev/null 2>&1 || docker pull "$IMAGE" >/dev/null \
  || fail "não foi possível obter $IMAGE"
docker run -d --name "$NAME" "$IMAGE" sleep infinity >/dev/null || fail "container não iniciou"
docker cp "$ROOT/shell_integration/dolphin" "$NAME:/tmp/src" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
timeout 900 dnf install -y -q --setopt=install_weak_deps=False dolphin \
  gcc-c++ cmake extra-cmake-modules qt6-qtbase-devel \
  kf6-kcoreaddons-devel kf6-kio-devel \
  xorg-x11-server-Xvfb ImageMagick xdotool dbus-x11 tesseract \
  >/tmp/dnf.log 2>&1 \
  || { tail -25 /tmp/dnf.log; fail "dnf install"; }

cmake -S /tmp/src -B /tmp/build -DCMAKE_BUILD_TYPE=Release >/tmp/build.log 2>&1 \
  || { tail -30 /tmp/build.log; fail "cmake configure"; }
cmake --build /tmp/build -j2 >>/tmp/build.log 2>&1 \
  || { tail -40 /tmp/build.log; fail "cmake build"; }
overlay_so=$(find /tmp/build -name 'rcloneoverlay.so' | head -1)
action_so=$(find /tmp/build -name 'rcloneaction.so' | head -1)
[ -n "$overlay_so" ] && [ -n "$action_so" ] || fail "plugins .so não produzidos: $(find /tmp/build -name '*.so' | tr '\n' ' ')"

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p /tmp/out "$DEMO" \
  "$H/.local/share/qt6/plugins/kf6/overlayicon" \
  "$H/.local/share/qt6/plugins/kf6/kfileitemaction" \
  "$H/.config" "$H/.cache" "$W/runtime/rclone-desktop-integration"
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"
cp "$overlay_so" "$H/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so"
cp "$action_so" "$H/.local/share/qt6/plugins/kf6/kfileitemaction/rcloneaction.so"
export QT_PLUGIN_PATH="$H/.local/share/qt6/plugins"

# T010 probe: deterministic in-process run (offscreen Qt, fake broker
# hosted by the probe itself) — load, actions(), trigger REFRESH.
probe_bin=$(find /tmp/build -name 'rclone-action-probe' -type f | head -1)
[ -n "$probe_bin" ] || fail "probe não construído"
mkdir -p "$W/runtime/rclone-desktop-integration"
QT_QPA_PLATFORM=offscreen RCLONE_BROKER_DEBUG=1 XDG_RUNTIME_DIR="$W/runtime" "$probe_bin" "$action_so" "$W/runtime" \
  > /tmp/out/probe.log 2>&1 || { cat /tmp/out/probe.log; fail "action probe falhou"; }
grep -q "ACTION_PROBE_OK" /tmp/out/probe.log || fail "probe sem ACTION_PROBE_OK"
echo "PROBE_OK"

cat > /tmp/fake_broker.py <<'PY'
import os, signal, socket, sys
path = "/tmp/w/runtime/rclone-desktop-integration/broker.sock"
os.makedirs(os.path.dirname(path), exist_ok=True)
if os.path.exists(path):
    os.unlink(path)

def _cleanup(signum, frame):
    try:
        os.unlink(path)
    except OSError:
        pass
    sys.exit(0)

signal.signal(signal.SIGTERM, _cleanup)
signal.signal(signal.SIGINT, _cleanup)
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(path)
srv.listen(5)
srv.settimeout(300)
log = open("/tmp/out/broker.log", "a", buffering=1)
try:
    while True:
        conn, _ = srv.accept()
        data = conn.recv(65536).decode("utf-8", errors="replace")
        for line in data.strip().splitlines():
            log.write("REQ " + line + "\n")
            if line.startswith("MENU_ITEMS"):
                conn.sendall(b"ITEM\tREFRESH\tenabled\nITEM\tPUBLICLINK\tdisabled\nITEM\tDOWNLOAD_COPY\tenabled\n")
            elif line.startswith("DOWNLOAD_COPY"):
                conn.sendall(b"PICKER_REQUIRED\n")
            elif line.startswith("REFRESH"):
                conn.sendall(b"OK\n")
            elif line.startswith("PUBLICLINK"):
                conn.sendall(b"OK\thttps://example.invalid/x\n")
            else:
                conn.sendall(b"ERR\tinvalid\n")
        conn.close()
except Exception as exc:
    log.write("broker-end %s\n" % exc)
PY

cat > /tmp/w/find_baixar.py <<'PY'
import subprocess, sys
png, crop = sys.argv[1], sys.argv[2]
word = (sys.argv[3] if len(sys.argv) > 3 else "baixar").lower()
parts = crop.split("+")
cw, ch = (int(v) for v in parts[0].split("x"))
x0, y0 = int(parts[1]), int(parts[2])
subprocess.run(["convert", png, "-crop", crop, "+repage", "-resize", "200%", "/tmp/w/menu-crop.png"], check=False)
try:
    out = subprocess.check_output(["tesseract", "/tmp/w/menu-crop.png", "stdout", "tsv"], text=True, stderr=subprocess.DEVNULL)
except Exception:
    sys.exit(1)
try:
    open("/tmp/out/finder.tsv", "w").write(out)
except OSError:
    pass
for line in out.splitlines()[1:]:
    f = line.split("\t")
    if len(f) >= 12 and word in f[11].lower():
        left, top, w, h = int(f[6]), int(f[7]), int(f[8]), int(f[9])
        print(f"{x0 + (left + w / 2) / 2:.0f} {y0 + (top + h / 2) / 2:.0f}")
        break
PY

cat > /tmp/w/gui.sh <<'GUI'
#!/bin/sh
set -e
import -display "$DISPLAY" -window root /tmp/w/base.png 2>/dev/null || true
QT_PLUGIN_PATH="$QT_PLUGIN_PATH" dolphin /tmp/w/demo >"$LOG" 2>&1 &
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
sleep 5
IX=222; IY=112
if [ "$VIEW_MODE" = "details" ]; then
  # real mechanism: switch the view through the UI (Change View Mode -> Details)
  xdotool mousemove 600 500 click 3; sleep 1
  xdotool mousemove 659 615 click 1; sleep 1
  xdotool mousemove 1013 667 click 1; sleep 2
  IX=300; IY=126
fi
if [ "$CLICK" != "0" ]; then
  xdotool mousemove $IX $IY click 1
  sleep 1
  xdotool mousemove $IX $IY click 3
  sleep 3
fi
import -display "$DISPLAY" -window root "$SHOT"
if [ "$CLICK" = "2" ]; then
  # Click-through REFRESH: activate the enabled "Atualizar listagem" item
  # (menu geometry from the withbroker screenshot) and let the verb
  # reach the fake broker before shutdown.
  set -- $(python3 /tmp/w/find_baixar.py "$SHOT" "400x380+150+90" atualizar) || exit 5
  [ -n "${1:-}" ] || exit 5
  xdotool mousemove "$1" "$2" click 1
  sleep 2
elif [ "$CLICK" = "3" ]; then
  # Click-through DOWNLOAD_COPY in its OWN stage/launch: a second menu
  # opening does not reliably re-serve plugin items (observed cycle 155),
  # so the copy click gets a fresh Dolphin + broker. OCR-locate "Baixar"
  # in the just-taken menu screenshot ($SHOT, menu still open).
  cp "$SHOT" /tmp/out/withbroker-menu2.png 2>/dev/null || true
  set -- $(python3 /tmp/w/find_baixar.py "$SHOT" "400x380+150+90") || exit 5
  [ -n "${1:-}" ] || exit 5
  xdotool mousemove "$1" "$2" click 1
  sleep 2
fi
kill $pid 2>/dev/null || true
GUI
chmod +x /tmp/w/gui.sh

run_stage(){
  stage=$1; click=$2
  SHOT="/tmp/w/$stage.png" LOG="/tmp/w/$stage.log" CLICK="$click" VIEW_MODE="${VIEW_MODE:-}" \
  HOME="$H" XDG_DATA_HOME="$H/.local/share" XDG_CONFIG_HOME="$H/.config" \
    XDG_CACHE_HOME="$H/.cache" XDG_RUNTIME_DIR="$W/runtime" LC_ALL=C \
    timeout 600 dbus-run-session -- xvfb-run -a -s "-screen 0 1280x800x24" sh /tmp/w/gui.sh \
    > "/tmp/w/$stage-run.log" 2>&1 || fail "$stage não renderizou (rc=$?)"
  [ -f "/tmp/w/$stage.png" ] || fail "screenshot do estágio $stage ausente"
  cp "/tmp/w/$stage.png" "/tmp/out/$stage.png"
  cp "/tmp/w/$stage.log" "/tmp/out/$stage.log" 2>/dev/null || true
  echo "STAGE_OK $stage"
}

ocr_has_label(){
  # $1 = png; OCR the context-menu region (right-click at 222,112 opens it
  # around x210..480, y105..420 in the 1280x800 frame) cropped+upscaled so
  # tesseract can read the small labels; full-frame as fallback.
  convert "$1" -crop 400x380+150+90 +repage -resize 200% /tmp/w/ocr.png 2>/dev/null || cp "$1" /tmp/w/ocr.png
  tesseract /tmp/w/ocr.png stdout 2>/dev/null || tesseract "$1" stdout 2>/dev/null || true
}

run_stage warmup 0

python3 /tmp/fake_broker.py &
broker_pid=$!
sleep 1
run_stage withbroker 2
kill $broker_pid 2>/dev/null || true
wait $broker_pid 2>/dev/null || true
grep -q "^REQ MENU_ITEMS" /tmp/out/broker.log || { cat /tmp/out/broker.log 2>/dev/null; fail "broker não recebeu MENU_ITEMS"; }
grep -q "^REQ REFRESH" /tmp/out/broker.log || { cat /tmp/out/broker.log 2>/dev/null; fail "broker não recebeu REFRESH do click-through"; }
ocr_has_label /tmp/out/withbroker.png > /tmp/out/withbroker.ocr.txt || true
grep -qi "Atualizar" /tmp/out/withbroker.ocr.txt || fail "menu sem 'Atualizar listagem' no OCR (ver withbroker.png)"

# Copy stage: fresh broker + fresh Dolphin launch (see gui.sh CLICK=3 note).
python3 /tmp/fake_broker.py &
broker_pid=$!
sleep 1
run_stage withcopy 3
kill $broker_pid 2>/dev/null || true
wait $broker_pid 2>/dev/null || true
grep -q "^REQ DOWNLOAD_COPY" /tmp/out/broker.log || { cat /tmp/out/broker.log 2>/dev/null; fail "broker não recebeu DOWNLOAD_COPY do click-through"; }
ocr_has_label /tmp/out/withcopy.png > /tmp/out/withcopy.ocr.txt || true
grep -qi "Baixar" /tmp/out/withcopy.ocr.txt || fail "menu sem 'Baixar cópia para…' no OCR (ver withcopy.png)"

grep -q "MENU_ITEMS.*a-remote.txt" /tmp/out/broker.log || fail "menu não veio de um arquivo (broker.log)"
run_stage nobroker 1
ocr_has_label /tmp/out/nobroker.png > /tmp/out/nobroker.ocr.txt || true
if grep -qi "Atualizar" /tmp/out/nobroker.ocr.txt; then
  fail "menu mostrou ação lite sem broker (ver nobroker.png)"
fi
echo "INNER_OK"
INNER

docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null
inner_rc=0
docker exec -e VIEW_MODE="${VIEW_MODE:-}" "$NAME" bash /tmp/inner.sh >"$OUT/lab.log" 2>&1 || inner_rc=$?
for f in warmup.png withbroker.png withcopy.png nobroker.png withbroker-menu2.png finder.tsv withbroker.log withcopy.log nobroker.log broker.log build.log probe.log; do
  docker cp "$NAME:/tmp/out/$f" "$OUT/$f" >/dev/null 2>&1 || true
  docker cp "$NAME:/tmp/$f" "$OUT/$f" >/dev/null 2>&1 || true
done
[ "$inner_rc" = 0 ] || fail "inner falhou rc=$inner_rc (ver $OUT/lab.log e screenshots em $OUT)"
grep -q "INNER_OK" "$OUT/lab.log" || fail "INNER_OK ausente (ver $OUT/lab.log)"
grep -q "^REQ MENU_ITEMS" "$OUT/broker.log" || fail "broker.log sem MENU_ITEMS"
grep -q "^REQ DOWNLOAD_COPY" "$OUT/broker.log" || fail "broker.log sem DOWNLOAD_COPY (click-through da cópia não chegou ao broker)"
if grep -qiE "traceback|segmentation|core dumped" "$OUT/withbroker.log" "$OUT/withcopy.log" 2>/dev/null; then
  fail "crash/traceback no log do Dolphin (ver withbroker.log/withcopy.log)"
fi
pass "dolphin_menu_validate menu-shown-with-broker absent-without screenshots=$OUT/withbroker.png,$OUT/nobroker.png"
