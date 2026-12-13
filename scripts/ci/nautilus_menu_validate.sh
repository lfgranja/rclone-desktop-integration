#!/usr/bin/env bash
# Nautilus lite-actions menu validation (spec 005, cycle 105), containerized.
#
# Runs a real Nautilus (Ubuntu 24.04) + python3-nautilus in a disposable
# container on a virtual display, with the real extension and a fake
# broker (canned protocol replies, request log). Positive stage: with the
# broker up, right-clicking a file shows the "Atualizar listagem" and
# "Baixar cópia para…" items (OCR-confirmed), clicking the copy item
# (OCR-located) reaches the broker as DOWNLOAD_COPY (spec 006 cycle 155),
# and the broker log shows MENU_ITEMS. Negative stage:
# with the broker down, the same gesture shows no such item and no new
# broker request. Screenshots are copied to SMOKE_OUT for visual records.
#
# Usage: scripts/ci/nautilus_menu_validate.sh
# Env:   UBUNTU_IMAGE (default ubuntu:24.04), SMOKE_OUT (evidence dir).
# Exit:  0 pass, 1 failure, 77 not applicable (docker missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-nautilus-menu.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${UBUNTU_IMAGE:-ubuntu:24.04}"
NAME="rclone-nautilus-menu-$$"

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
docker cp "$ROOT/shell_integration/nautilus/rclone_overlay.py" "$NAME:/tmp/rclone_overlay.py" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 900 apt-get install -y -qq --no-install-recommends nautilus python3-nautilus \
  xvfb imagemagick xdotool dbus-x11 tesseract-ocr >>/tmp/apt.log 2>&1 \
  || { tail -25 /tmp/apt.log; fail "apt install"; }

W=/tmp/w
DEMO=$W/demo
H=$W/home
mkdir -p /tmp/out "$DEMO" "$H/.local/share/nautilus-python/extensions" \
  "$H/.config" "$H/.cache" "$W/runtime/rclone-desktop-integration"
: > "$DEMO/a-remote.txt"; : > "$DEMO/b-ok.txt"
cp /tmp/rclone_overlay.py "$H/.local/share/nautilus-python/extensions/"

cat > /tmp/fake_broker.py <<'PY'
import os, signal, socket, sys
path = "/tmp/w/runtime/rclone-desktop-integration/broker.sock"

def _cleanup(signum, frame):
    try:
        os.unlink(path)
    except OSError:
        pass
    sys.exit(0)

signal.signal(signal.SIGTERM, _cleanup)
signal.signal(signal.SIGINT, _cleanup)
os.makedirs(os.path.dirname(path), exist_ok=True)
if os.path.exists(path):
    os.unlink(path)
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
except Exception as exc:  # timeout at lab end is expected
    log.write("broker-end %s\n" % exc)
PY

cat > /tmp/w/find_baixar.py <<'PY'
import subprocess, sys
png, crop = sys.argv[1], sys.argv[2]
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
    if len(f) >= 12 and "baixar" in f[11].lower():
        left, top, w, h = int(f[6]), int(f[7]), int(f[8]), int(f[9])
        print(f"{x0 + (left + w / 2) / 2:.0f} {y0 + (top + h / 2) / 2:.0f}")
        break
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
sleep 5
if [ "$CLICK" != "0" ]; then
  # Select the first file, then right-click it: background right-clicks
  # never reach MenuProvider.get_file_items.
  xdotool mousemove 287 122 click 1
  sleep 1
  xdotool mousemove 287 122 click 3
  sleep 3
fi
import -display "$DISPLAY" -window root "$SHOT"
if [ "$CLICK" = "2" ]; then
  # Click-through: activate "Baixar cópia para…" (OCR-located in the menu
  # screenshot just taken) and let DOWNLOAD_COPY reach the fake broker.
  # Preserve the menu screenshot for evidence even if the finder fails.
  cp "$SHOT" /tmp/out/withbroker-menu.png 2>/dev/null || true
  set -- $(python3 /tmp/w/find_baixar.py "$SHOT" "260x540+250+80") || exit 5
  [ -n "${1:-}" ] || exit 5
  xdotool mousemove "$1" "$2" click 1
  sleep 2
fi
kill $pid 2>/dev/null || true
GUI
chmod +x /tmp/w/gui.sh

run_stage(){
  stage=$1; click=$2
  SHOT="/tmp/w/$stage.png" LOG="/tmp/w/$stage.log" CLICK="$click" \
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
  # $1 = png; prints OCR text of the context-menu region (right-click at
  # 287,122 opens it around x285..475, y105..575 in the 1280x800 frame)
  # cropped and upscaled so tesseract can read the small labels.
  convert "$1" -crop 260x540+250+80 +repage -resize 200% /tmp/w/menu-crop.png 2>/dev/null || true
  tesseract /tmp/w/menu-crop.png stdout 2>/dev/null || tesseract "$1" stdout 2>/dev/null || true
}

# Warmup launch (fresh-HOME tracker indexing makes the first launch slow).
run_stage warmup 0

# Positive: broker up -> menu shows the lite actions, broker sees MENU_ITEMS.
python3 /tmp/fake_broker.py &
broker_pid=$!
sleep 1
run_stage withbroker 2
kill $broker_pid 2>/dev/null || true
wait $broker_pid 2>/dev/null || true
grep -q "^REQ MENU_ITEMS" /tmp/out/broker.log || { cat /tmp/out/broker.log; fail "broker não recebeu MENU_ITEMS"; }
grep -q "^REQ DOWNLOAD_COPY" /tmp/out/broker.log || { cat /tmp/out/broker.log; fail "broker não recebeu DOWNLOAD_COPY do click-through"; }
ocr_has_label /tmp/out/withbroker.png > /tmp/out/withbroker.ocr.txt || true
grep -qi "Atualizar" /tmp/out/withbroker.ocr.txt || fail "menu sem 'Atualizar listagem' no OCR (ver withbroker.png)"
grep -qi "Baixar" /tmp/out/withbroker.ocr.txt || fail "menu sem 'Baixar cópia para…' no OCR (ver withbroker.png)"

# Negative: broker down -> same gesture shows no lite actions.
run_stage nobroker 1
ocr_has_label /tmp/out/nobroker.png > /tmp/out/nobroker.ocr.txt || true
if grep -qi "Atualizar" /tmp/out/nobroker.ocr.txt; then
  fail "menu mostrou ação lite sem broker (ver nobroker.png)"
fi
echo "INNER_OK"
INNER

docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null
inner_rc=0
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/lab.log" 2>&1 || inner_rc=$?
# Always harvest evidence artifacts (even on failure) for visual debugging.
for f in warmup.png withbroker.png nobroker.png withbroker-menu.png finder.tsv withbroker.log nobroker.log broker.log; do
  docker cp "$NAME:/tmp/out/$f" "$OUT/$f" >/dev/null 2>&1 || true
done
[ "$inner_rc" = 0 ] || fail "inner falhou rc=$inner_rc (ver $OUT/lab.log e screenshots em $OUT)"

for f in withbroker.png nobroker.png withbroker-menu.png finder.tsv withbroker.ocr.txt nobroker.ocr.txt broker.log lab.log; do
  docker cp "$NAME:/tmp/out/$f" "$OUT/$f" >/dev/null 2>&1 || true
done
grep -q "INNER_OK" "$OUT/lab.log" || fail "INNER_OK ausente (ver $OUT/lab.log)"
grep -q "^REQ MENU_ITEMS" "$OUT/broker.log" || fail "broker.log sem MENU_ITEMS"
grep -q "^REQ DOWNLOAD_COPY" "$OUT/broker.log" || fail "broker.log sem DOWNLOAD_COPY (click-through da cópia não chegou ao broker)"
if grep -qiE "traceback|exception" "$OUT/withbroker.log" 2>/dev/null; then
  fail "traceback no log do Nautilus (ver withbroker.log)"
fi
pass "nautilus_menu_validate menu-shown-with-broker absent-without screenshots=$OUT/withbroker.png,$OUT/nobroker.png"
