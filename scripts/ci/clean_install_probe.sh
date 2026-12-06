#!/usr/bin/env bash
# Clean-install probe (cycle 047, SC-005): installs the release .deb into a
# disposable Ubuntu 24.04 container, times install→first-render, launches the
# installed binary under Xvfb against a real authenticated rcd, and captures
# the window. The container is always removed; nothing touches the host
# system or the user's own rclone configuration/mounts.
#
# Env: DEB_PATH (prebuilt .deb; otherwise builds the release bundle),
#      SMOKE_OUT (evidence dir, default mktemp), CLEAN_INSTALL_IMAGE
#      (default ubuntu:24.04 — must match the glibc of the build machine).
# Invariant: the generated password never reaches stdout/stderr or argv logs.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DESKTOP="$ROOT/apps/desktop"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-clean-install.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${CLEAN_INSTALL_IMAGE:-ubuntu:24.04}"
NAME="rclone-clean-install-$$"
BUDGET_SECONDS="${CLEAN_INSTALL_BUDGET:-600}"

ts() { date -u +%Y-%m-%dT%H:%M:%SZ; }
pass() { printf '%s PASS %s\n' "$(ts)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(ts)" "$*" >&2; exit 1; }

command -v docker >/dev/null 2>&1 || fail "docker not found (install probe requires a container runtime)"
docker info >/dev/null 2>&1 || fail "docker daemon unreachable"

DEB_PATH="${DEB_PATH:-}"
if [ -z "$DEB_PATH" ]; then
  [ -d "$DESKTOP/node_modules" ] || npm --prefix "$DESKTOP" ci >/dev/null
  (cd "$DESKTOP" && npm run build >"$OUT/frontend-build.log" 2>&1) \
    || { cat "$OUT/frontend-build.log"; fail "frontend build failed"; }
  [ -f "$DESKTOP/dist/index.html" ] || fail "frontend dist/index.html missing after build"
  (cd "$DESKTOP" && ./node_modules/.bin/tauri build --bundles deb >"$OUT/deb-build.log" 2>&1) \
    || { tail -20 "$OUT/deb-build.log"; fail "release deb build failed"; }
  DEB_PATH=$(find "$DESKTOP/src-tauri/target/release/bundle/deb" -maxdepth 1 -name '*.deb' 2>/dev/null | head -1 || true)
fi
[ -n "$DEB_PATH" ] && [ -f "$DEB_PATH" ] || fail "deb artifact not found: ${DEB_PATH:-unset}"
DEB_PATH=$(realpath "$DEB_PATH")
pass "deb artifact ready ($(stat -c%s "$DEB_PATH")B)"

docker image inspect "$IMAGE" >/dev/null 2>&1 || docker pull "$IMAGE" >/dev/null \
  || fail "cannot pull probe image $IMAGE"
pass "probe image available ($IMAGE)"

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
export DEBIAN_FRONTEND=noninteractive
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
T0=$(date +%s)
apt-get update -qq >/tmp/apt.log 2>&1 || { tail -5 /tmp/apt.log; fail "apt update"; }
timeout 480 apt-get install -y -qq /tmp/app.deb xvfb imagemagick rclone curl tesseract-ocr >>/tmp/apt.log 2>&1 \
  || { tail -15 /tmp/apt.log; fail "apt install deb+deps (timeout ou erro)"; }
T1=$(date +%s)
echo "INSTALL_SECONDS=$((T1-T0))"
command -v rclone-desktop >/dev/null || fail "installed binary missing: rclone-desktop"
ls /usr/share/applications/ | grep -qi rclone || fail ".desktop file missing after install"
mkdir -p /tmp/w/cred /tmp/w/mount/subdir
PASS=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
(umask 077; printf 'lab:%s' "$PASS" > /tmp/w/cred/rclone-rc); chmod 600 /tmp/w/cred/rclone-rc
: > /tmp/w/rclone.conf
touch /tmp/w/mount/alpha.txt /tmp/w/mount/beta.txt /tmp/w/mount/subdir/gamma.txt
RCLONE_RC_USER=lab RCLONE_RC_PASS="$PASS" rclone rcd --rc-addr 127.0.0.1:5599 --config /tmp/w/rclone.conf >/tmp/w/rcd.log 2>&1 &
RCD=$!
XVFB_PID=; APP_PID=
cleanup(){
  [ -n "$APP_PID" ] && kill -- "-$APP_PID" 2>/dev/null
  [ -n "$RCD" ] && kill "$RCD" 2>/dev/null
  [ -n "$XVFB_PID" ] && kill "$XVFB_PID" 2>/dev/null
  rm -f /tmp/w/cred/rclone-rc
}
trap cleanup EXIT
APP_PID=
Xvfb :99 -screen 0 1280x800x24 >/tmp/w/xvfb.log 2>&1 &
XVFB_PID=$!
for i in $(seq 1 40); do
  code=$(printf 'user = "lab:%s"\n' "$PASS" | curl -s -o /dev/null -w '%{http_code}' --max-time 2 -K - -X POST -H 'Content-Type: application/json' -d '{}' http://127.0.0.1:5599/rc/noop 2>/dev/null || true)
  [ "$code" = 200 ] && break; sleep 0.25
done
[ "$code" = 200 ] || fail "container rcd did not become ready with auth"
setsid env DISPLAY=:99 \
  WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 \
  LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 \
  RCLONE_RC_ENDPOINT=http://127.0.0.1:5599 RCLONE_CREDENTIAL_ROOT=/tmp/w/cred \
  RCLONE_DESKTOP_MOUNT_ROOT=/tmp/w/mount \
  rclone-desktop >/tmp/w/app.log 2>&1 &
APP_PID=$!
sleep 5
kill -0 "$APP_PID" 2>/dev/null || { cat /tmp/w/app.log; fail "installed app exited during startup"; }
shot_ok=0
for _ in $(seq 1 15); do
  if DISPLAY=:99 import -window root /tmp/w/shot.png 2>/dev/null; then
    dims=$(identify -format '%wx%h' /tmp/w/shot.png 2>/dev/null || true)
    size=$(stat -c%s /tmp/w/shot.png 2>/dev/null || echo 0)
    mean=$(convert /tmp/w/shot.png -format '%[mean]' info: 2>/dev/null | cut -d. -f1)
    if [ "$dims" = "1280x800" ] && [ "$size" -gt 20000 ] \
       && awk -v m="${mean:-0}" 'BEGIN{exit !(m>500 && m<60000)}'; then
      shot_ok=1; break
    fi
  fi
  kill -0 "$APP_PID" 2>/dev/null || { cat /tmp/w/app.log; fail "installed app died while rendering"; }
  sleep 2
done
[ "$shot_ok" = 1 ] || fail "installed app never rendered a panel (size=${size:-0} mean=${mean:-unknown})"
tesseract /tmp/w/shot.png stdout 2>/dev/null | grep -qiE 'VFS Observatory|monitorad' \
  || fail "panel heading text not found in screenshot OCR"
echo "PANEL_TEXT=found"
T2=$(date +%s)
echo "SHOT_SIZE=$size SHOT_MEAN=$mean"
echo "TOTAL_SECONDS=$((T2-T0))"
INNER

cleanup_container(){ docker rm -f "$NAME" >/dev/null 2>&1 || true; }
trap cleanup_container EXIT

docker run -d --name "$NAME" -v "$DEB_PATH:/tmp/app.deb:ro" "$IMAGE" sleep infinity >/dev/null \
  || fail "cannot start probe container"
docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null
set +e
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/inner.log" 2>&1
INNER_RC=$?
set -e
cat "$OUT/inner.log"
docker cp "$NAME:/tmp/w/shot.png" "$OUT/shot.png" >/dev/null 2>&1 || true
[ "$INNER_RC" = 0 ] || fail "clean-install probe failed inside container"
grep -q 'PANEL_TEXT=found' "$OUT/inner.log" || fail "panel text assertion missing from probe output"
[ -f "$OUT/shot.png" ] || fail "screenshot copy-out failed"
INSTALL_SECONDS=$(grep -o 'INSTALL_SECONDS=[0-9]*' "$OUT/inner.log" | tail -1 | cut -d= -f2)
TOTAL_SECONDS=$(grep -o 'TOTAL_SECONDS=[0-9]*' "$OUT/inner.log" | tail -1 | cut -d= -f2)
[ -n "$INSTALL_SECONDS" ] && [ -n "$TOTAL_SECONDS" ] || fail "timing lines missing from probe output"
[ "$TOTAL_SECONDS" -lt "$BUDGET_SECONDS" ] \
  || fail "install-to-first-render ${TOTAL_SECONDS}s exceeds SC-005 budget ${BUDGET_SECONDS}s"
pass "clean install rendered panel (install=${INSTALL_SECONDS}s total=${TOTAL_SECONDS}s budget=${BUDGET_SECONDS}s) screenshot=$OUT/shot.png"
printf '%s PASS clean_install_probe install_seconds=%s total_seconds=%s\n' "$(ts)" "$INSTALL_SECONDS" "$TOTAL_SECONDS"
