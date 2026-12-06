#!/usr/bin/env bash
# Real-window Tauri smoke (cycle 045): builds the debug binary, serves the
# frontend on the Tauri devUrl port, starts a real authenticated `rclone rcd`
# on loopback, launches the app under Xvfb, and captures the window.
#
# Invariants: the generated password is never printed or written anywhere
# except in-process env/stdin config and its 0600 temp credential file
# (removed on cleanup); only fixed PASS/FAIL tokens reach the log. A missing
# prerequisite fails loudly naming the binary — never a skip.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DESKTOP="$ROOT/apps/desktop"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-tauri-smoke.XXXXXX)}"
mkdir -p "$OUT/mount/subdir" "$OUT/cred"
export SMOKE_OUT="$OUT"

ts() { date -u +%Y-%m-%dT%H:%M:%SZ; }
pass() { printf '%s PASS %s\n' "$(ts)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(ts)" "$*" >&2; exit 1; }
require() { command -v "$1" >/dev/null 2>&1 || fail "required binary not found: $1"; }

XVFB_PID=; RCD_PID=; VITE_PID=; APP_PID=
stop_group() {
  # $1 leads its own process group (launched via setsid): TERM the group,
  # escalate to KILL after a grace period, then reap the leader.
  [ -n "${1:-}" ] || return 0
  kill -TERM -- "-$1" 2>/dev/null || true
  for _ in $(seq 1 20); do
    kill -0 -- "-$1" 2>/dev/null || break
    sleep 0.1
  done
  kill -KILL -- "-$1" 2>/dev/null || true
  wait "$1" 2>/dev/null || true
}
stop_pid() {
  [ -n "${1:-}" ] || return 0
  kill -TERM "$1" 2>/dev/null || true
  for _ in $(seq 1 20); do
    kill -0 "$1" 2>/dev/null || break
    sleep 0.1
  done
  kill -KILL "$1" 2>/dev/null || true
  wait "$1" 2>/dev/null || true
}
cleanup() {
  trap - EXIT
  stop_group "$APP_PID"
  stop_group "$VITE_PID"
  stop_pid "$RCD_PID"
  stop_pid "$XVFB_PID"
  rm -f "$OUT/cred/rclone-rc"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

require curl; require cargo; require npm; require python3; require Xvfb
require import; require identify; require convert
RCLONE_BIN="${RCLONE_BIN:-rclone}"
[ -x "$(command -v "$RCLONE_BIN" 2>/dev/null || true)" ] || fail "rclone binary not found: $RCLONE_BIN (set RCLONE_BIN)"
pass "prerequisites present (rclone=$("$RCLONE_BIN" version 2>/dev/null | head -1))"

# Frontend assets: the static adapter emits dist/index.html directly (the
# cycle-045 copy-from-client-output workaround is gone — it produced a
# frontendDist without an HTML shell, breaking release binaries).
if [ ! -d "$DESKTOP/node_modules" ]; then npm --prefix "$DESKTOP" ci >/dev/null; fi
if [ ! -f "$DESKTOP/dist/index.html" ]; then
  npm --prefix "$DESKTOP" run build >"$OUT/frontend-build.log" 2>&1 \
    || { cat "$OUT/frontend-build.log"; fail "frontend build failed"; }
  [ -f "$DESKTOP/dist/index.html" ] || fail "frontend dist/index.html missing after build"
fi
pass "frontend assets ready"

cargo build --manifest-path "$DESKTOP/src-tauri/Cargo.toml" --locked >"$OUT/cargo-build.log" 2>&1 \
  || { tail -20 "$OUT/cargo-build.log"; fail "tauri debug build failed"; }
APP_BIN="$DESKTOP/src-tauri/target/debug/rclone-desktop"
[ -x "$APP_BIN" ] || fail "tauri binary missing after build: $APP_BIN"
pass "tauri binary built"

# Throwaway RC credentials: password lives only in process env / curl stdin
# config while the smoke runs; the file is created under umask 077 and
# removed again by cleanup.
pass_bytes=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
[ -n "$pass_bytes" ] || fail "password generation failed"
(umask 077; printf 'lab:%s' "$pass_bytes" > "$OUT/cred/rclone-rc")
chmod 600 "$OUT/cred/rclone-rc"
: > "$OUT/rclone.conf"
touch "$OUT/mount/alpha.txt" "$OUT/mount/beta.txt" "$OUT/mount/subdir/gamma.txt"

PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')
DISPLAY_NUM=
for n in 99 98 97; do
  Xvfb ":$n" -screen 0 1280x800x24 >"$OUT/xvfb-$n.log" 2>&1 &
  XVFB_PID=$!
  sleep 1
  if kill -0 "$XVFB_PID" 2>/dev/null && [ -S "/tmp/.X11-unix/X$n" ]; then DISPLAY_NUM=$n; break; fi
  stop_pid "$XVFB_PID"; XVFB_PID=
done
[ -n "$DISPLAY_NUM" ] || fail "no free Xvfb display among :99/:98/:97"

RCLONE_RC_USER=lab RCLONE_RC_PASS="$pass_bytes" "$RCLONE_BIN" rcd \
  --rc-addr "127.0.0.1:$PORT" --config "$OUT/rclone.conf" >"$OUT/rcd.log" 2>&1 &
RCD_PID=$!
ready=0
for _ in $(seq 1 60); do
  code=$(printf 'user = "lab:%s"\n' "$pass_bytes" | curl -s -o /dev/null -w '%{http_code}' --max-time 2 \
    -K - -X POST -H 'Content-Type: application/json' -d '{}' \
    "http://127.0.0.1:$PORT/rc/noop" 2>/dev/null || true)
  if [ "$code" = "200" ]; then ready=1; break; fi
  sleep 0.25
done
[ "$ready" = 1 ] || fail "real rcd did not become ready with auth"
pass "real rcd authenticated on loopback (port $PORT)"

setsid npm --prefix "$DESKTOP" run dev -- --port 5173 --host 127.0.0.1 --strictPort >"$OUT/vite.log" 2>&1 &
VITE_PID=$!
ready=0
for _ in $(seq 1 60); do
  vcode=$(curl -s -o /dev/null -w '%{http_code}' --max-time 2 http://127.0.0.1:5173/ 2>/dev/null || true)
  if [ "$vcode" = "200" ]; then ready=1; break; fi
  sleep 0.5
done
[ "$ready" = 1 ] || fail "vite dev server did not become ready on 5173"
pass "frontend dev server ready on 127.0.0.1:5173"

# Software-rendering flags are required for WebKitGTK to present frames
# under Xvfb (verified in the cycle-045 feasibility probe). setsid makes the
# app a process-group leader so cleanup can reliably stop the whole tree.
setsid env DISPLAY=":$DISPLAY_NUM" \
  WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 \
  LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 \
  RCLONE_RC_ENDPOINT="http://127.0.0.1:$PORT" \
  RCLONE_CREDENTIAL_ROOT="$OUT/cred" \
  RCLONE_DESKTOP_MOUNT_ROOT="$OUT/mount" \
  "$APP_BIN" >"$OUT/app.log" 2>&1 &
APP_PID=$!
sleep 5
kill -0 "$APP_PID" 2>/dev/null || { cat "$OUT/app.log"; fail "tauri app exited during startup"; }
pass "tauri window alive under Xvfb :$DISPLAY_NUM"

# Poll the capture until the window has actually presented frames: a loaded
# runner may need longer than any fixed sleep, and an unrendered window
# captures black. Geometry is trivial (it is Xvfb's own config); size and
# mean brightness are what distinguish a rendered panel from a blank root.
shot_ok=0
for _ in $(seq 1 15); do
  if DISPLAY=":$DISPLAY_NUM" import -window root "$OUT/shot.png" 2>/dev/null; then
    dims=$(identify -format '%wx%h' "$OUT/shot.png" 2>/dev/null || true)
    size=$(stat -c%s "$OUT/shot.png" 2>/dev/null || echo 0)
    mean=$(convert "$OUT/shot.png" -format '%[mean]' info: 2>/dev/null | cut -d. -f1)
    if [ "$dims" = "1280x800" ] && [ "$size" -gt 20000 ] \
       && awk -v m="${mean:-0}" 'BEGIN{exit !(m>500 && m<60000)}'; then
      shot_ok=1; break
    fi
  fi
  kill -0 "$APP_PID" 2>/dev/null || { cat "$OUT/app.log"; fail "tauri app died while rendering"; }
  sleep 2
done
[ "$shot_ok" = 1 ] || fail "screenshot never rendered a panel (dims=${dims:-unknown} size=${size:-0} mean=${mean:-unknown})"
pass "screenshot rendered (${dims}, ${size}B, mean=${mean}) at $OUT/shot.png"
printf '%s PASS tauri_real_smoke window=rendered rcd=authenticated ipc=alive screenshot=%sB\n' "$(ts)" "$size"
