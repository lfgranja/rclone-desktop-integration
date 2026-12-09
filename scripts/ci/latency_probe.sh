#!/usr/bin/env bash
# Formal latency probe (cycle 052, SC-001 panel half): a fake fork-contract
# RC server flips its payload state on demand; the real app (built binary +
# Vite dev frontend under Xvfb) is polled by screenshot/OCR until the panel
# reflects the new state. Each local→remote transition must land in <5s.
#
# Measurement honesty: elapsed includes the app's 2s polling cycle and the
# probe's capture cadence, so numbers are an upper bound on the true
# change→paint latency — and a floor vs. a real VFS daemon (fake answers
# instantly). Overlay latency remains unverified (P2 not implemented).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DESKTOP="$ROOT/apps/desktop"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-latency-probe.XXXXXX)}"
mkdir -p "$OUT/mount/subdir" "$OUT/cred"
export SMOKE_OUT="$OUT"
BUDGET="${LATENCY_BUDGET:-5}"
ACQUIRE="${LATENCY_ACQUIRE:-projection}"
case "$ACQUIRE" in
  projection|ocr) ;;
  *) printf '%s FAIL LATENCY_ACQUIRE must be projection or ocr, got: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$ACQUIRE" >&2; exit 1 ;;
esac
# SC-001/SC-007 ask for a p95 over repeated transitions. Three samples cannot
# express a percentile; the default is now 5. The hard per-sample guard below
# keeps enforcing max <= budget (the historical gate); p95 is reported and
# checked after all samples, but a sample above budget still fails early. With
# n=5 the p95 is dominated by the worst sample (weight 0.8), so treat it as
# provisional until the Xvfb+OCR harness sustains longer runs.
REPS="${LATENCY_REPS:-5}"

ts() { date -u +%Y-%m-%dT%H:%M:%SZ; }
pass() { printf '%s PASS %s\n' "$(ts)" "$*"; }
fail() { printf '%s FAIL %s\n' "$(ts)" "$*" >&2; exit 1; }

case "$REPS" in
  ''|*[!0-9]*) fail "LATENCY_REPS must be an integer >= 5" ;;
esac
[ "$REPS" -ge 5 ] || fail "LATENCY_REPS=$REPS below the minimum of 5 samples"

require() { command -v "$1" >/dev/null 2>&1 || fail "required binary not found: $1"; }
require curl; require cargo; require npm; require python3; require Xvfb
require import; require identify; require tesseract

XVFB_PID=; FAKE_PID=; VITE_PID=; APP_PID=
cleanup() {
  trap - EXIT
  # Keep the last poll crop as the failure artifact too, not only on success.
  [ -f "$OUT/poll-crop.png" ] && cp "$OUT/poll-crop.png" "$OUT/latency-shot.png" 2>/dev/null || true
  [ -n "$APP_PID" ] && kill -- "-$APP_PID" 2>/dev/null || true
  [ -n "$VITE_PID" ] && kill -- "-$VITE_PID" 2>/dev/null || true
  [ -n "$FAKE_PID" ] && kill "$FAKE_PID" 2>/dev/null || true
  [ -n "$XVFB_PID" ] && kill "$XVFB_PID" 2>/dev/null || true
  rm -f "$OUT/cred/rclone-rc"
}
set_state() {
  # Atomic flip via tmp+mv: readers never observe a truncated control file.
  printf '%s' "$1" > "$OUT/state.txt.tmp"
  mv "$OUT/state.txt.tmp" "$OUT/state.txt"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Frontend + binary (built only when missing; CI builds them in earlier steps).
if [ ! -d "$DESKTOP/node_modules" ]; then npm --prefix "$DESKTOP" ci >/dev/null; fi
if [ ! -f "$DESKTOP/dist/index.html" ]; then
  npm --prefix "$DESKTOP" run build >"$OUT/frontend-build.log" 2>&1 \
    || { cat "$OUT/frontend-build.log"; fail "frontend build failed"; }
fi
APP_BIN="$DESKTOP/src-tauri/target/debug/rclone-desktop"
if [ ! -x "$APP_BIN" ]; then
  cargo build --manifest-path "$DESKTOP/src-tauri/Cargo.toml" --locked >"$OUT/cargo-build.log" 2>&1 \
    || { tail -20 "$OUT/cargo-build.log"; fail "tauri debug build failed"; }
fi
pass "app binary ready"

# Fake fork-contract RC: echoes statuses only for requested paths; the state
# flips between {"local":true} and {"bytes":100} via a control file.
cat > "$OUT/fake_rcd.py" <<'PYEOF'
import json
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

STATE_FILE = sys.argv[1]
PORT = int(sys.argv[2])


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(length) if length else b"{}"
        try:
            paths = json.loads(body).get("paths", [])
        except Exception:
            paths = []
        try:
            with open(STATE_FILE) as fh:
                state = fh.read().strip()
        except FileNotFoundError:
            state = "local"
        statuses = {"local": True} if state == "local" else {"bytes": 100}
        payload = {
            "paths": [
                {
                    "path": p,
                    "mount_id": "drive",
                    "statuses": statuses,
                    "stale": False,
                    "observed_at": 1,
                    "generation": 1,
                }
                for p in paths
            ]
        }
        data = json.dumps(payload).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
PYEOF

pass_bytes=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
[ -n "$pass_bytes" ] || fail "password generation failed"
(umask 077; printf 'lab:%s' "$pass_bytes" > "$OUT/cred/rclone-rc"); chmod 600 "$OUT/cred/rclone-rc"
touch "$OUT/mount/alpha.txt" "$OUT/mount/beta.txt" "$OUT/mount/subdir/gamma.txt"
printf 'local' > "$OUT/state.txt"
PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')

DISPLAY_NUM=
for n in 99 98 97; do
  Xvfb ":$n" -screen 0 1280x800x24 >"$OUT/xvfb-$n.log" 2>&1 &
  XVFB_PID=$!
  sleep 1
  if kill -0 "$XVFB_PID" 2>/dev/null && [ -S "/tmp/.X11-unix/X$n" ]; then DISPLAY_NUM=$n; break; fi
  kill "$XVFB_PID" 2>/dev/null || true; wait "$XVFB_PID" 2>/dev/null || true; XVFB_PID=
done
[ -n "$DISPLAY_NUM" ] || fail "no free Xvfb display among :99/:98/:97"

python3 "$OUT/fake_rcd.py" "$OUT/state.txt" "$PORT" >"$OUT/fake.log" 2>&1 &
FAKE_PID=$!
sleep 0.5
kill -0 "$FAKE_PID" 2>/dev/null || fail "fake RC server died at startup"

setsid npm --prefix "$DESKTOP" run dev -- --port 5173 --host 127.0.0.1 --strictPort >"$OUT/vite.log" 2>&1 &
VITE_PID=$!
ready=0
for _ in $(seq 1 60); do
  vcode=$(curl -s -o /dev/null -w '%{http_code}' --max-time 2 http://127.0.0.1:5173/ 2>/dev/null || true)
  if [ "$vcode" = "200" ]; then ready=1; break; fi
  sleep 0.5
done
[ "$ready" = 1 ] || fail "vite dev server did not become ready on 5173"

setsid env DISPLAY=":$DISPLAY_NUM" \
  WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 \
  LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 \
  RCLONE_RC_ENDPOINT="http://127.0.0.1:$PORT" \
  RCLONE_CREDENTIAL_ROOT="$OUT/cred" \
  RCLONE_DESKTOP_MOUNT_ROOT="$OUT/mount" \
  RCLONE_RC_CONTRACT=Fork \
  XDG_RUNTIME_DIR="$OUT" \
  "$APP_BIN" >"$OUT/app.log" 2>&1 &
APP_PID=$!
sleep 3
kill -0 "$APP_PID" 2>/dev/null || { cat "$OUT/app.log"; fail "tauri app exited during startup"; }
pass "app alive against fake fork RC (port $PORT)"

# wait_text <state-token> <deadline-seconds>: waits for the app to reflect a
# canonical state. Primary acquisition reads the ephemeral projection JSON the
# app itself writes on each status cycle (ADR 0005); this is deterministic and
# does not depend on OCR of a screenshot. The screenshot/OCR path remains as
# an explicit fallback (LATENCY_ACQUIRE=ocr) for hosts where the projection is
# unavailable. Echoes elapsed seconds; returns non-zero past the deadline.
PROJECTION="$OUT/rclone-desktop-integration/overlay-projection.json"
# The CI step retries the probe with the same SMOKE_OUT. A projection left by
# the first attempt must never be readable by the second (ADR 0005: stale is
# "no badge", never "current").
rm -f "$PROJECTION"

wait_text() {
  local pattern="$1" deadline="$2" start now expected state
  start=$(date +%s.%N)
  case "$pattern" in
    *LOCALAVAILABLE*) expected="LocalAvailable" ;;
    *REMOTEONLY*) expected="RemoteOnly" ;;
    *) expected="" ;;
  esac
  while :; do
    if [ "$ACQUIRE" = projection ] && [ -n "$expected" ]; then
      state=$(python3 - "$PROJECTION" "$OUT/mount" <<'PY' 2>/dev/null || true
import json, sys, time
try:
    data = json.load(open(sys.argv[1]))
    # ADR 0005 contract: a stale, future-dated, wrong-schema or out-of-roots
    # snapshot is "no badge", never a current observation.
    if data.get("schemaVersion") != 1:
        raise ValueError("schema")
    now = int(time.time() * 1000)
    if not (int(data.get("generatedAtMs", 0)) <= now <= int(data.get("expiresAtMs", 0))):
        raise ValueError("expired or future")
    roots = [str(r) for r in data.get("roots", [])]
    entries = [e for e in data.get("entries", []) if str(e.get("path", "")).startswith(tuple(roots))]
    states = [e.get("state", "") for e in entries]
    states = [s for s in states if s]
    print(states[0] if states and len(set(states)) == 1 else "")
except Exception:
    pass
PY
)
      if [ "$state" = "$expected" ]; then
        now=$(date +%s.%N)
        python3 -c "print(f'{$now-$start:.2f}')"
        return 0
      fi
    else
      rm -f "$OUT/poll.png" "$OUT/poll-crop.png"
      DISPLAY=":$DISPLAY_NUM" import -window root -crop 700x560+580+220 "$OUT/poll-crop.png" 2>/dev/null || true
      if [ -f "$OUT/poll-crop.png" ] && tesseract "$OUT/poll-crop.png" - 2>/dev/null | grep -qiE "$pattern"; then
        now=$(date +%s.%N)
        python3 -c "print(f'{$now-$start:.2f}')"
        return 0
      fi
    fi
    kill -0 "$APP_PID" 2>/dev/null || return 1
    now=$(date +%s.%N)
    if python3 -c "import sys; sys.exit(0 if $now-$start>$deadline else 1)"; then
      return 1
    fi
    sleep 0.25
  done
}

SAMPLES="$OUT/samples.txt"
: > "$SAMPLES"
MAX_SECS=0
for rep in $(seq 1 "$REPS"); do
  set_state local
  settle=$(wait_text 'LOCALAVAILABLE|Disponível' 20) \
    || fail "rep $rep: panel never showed the local state"
  set_state remote
  elapsed=$(wait_text 'REMOTEONLY|Somente no remoto' 20) \
    || fail "rep $rep: panel never showed the remote state"
  over=$(python3 -c "import sys; sys.exit(0 if float('$elapsed')>float('$BUDGET') else 1)" && echo 1 || echo 0)
  [ "$over" = 0 ] || fail "rep $rep: change->panel ${elapsed}s exceeds ${BUDGET}s budget"
  printf '%s\n' "$elapsed" >> "$SAMPLES"
  MAX_SECS=$(python3 -c "print(max(float('$MAX_SECS'), float('$elapsed')))")
  pass "rep $rep local->remote reflected in ${elapsed}s (settle ${settle}s)"
done
STATS=$(python3 - "$SAMPLES" "$BUDGET" <<'PY'
import sys
from pathlib import Path

samples = sorted(float(line) for line in Path(sys.argv[1]).read_text().splitlines() if line.strip())
budget = float(sys.argv[2])

def percentile(values, fraction):
    if len(values) == 1:
        return values[0]
    rank = fraction * (len(values) - 1)
    low = int(rank)
    high = min(low + 1, len(values) - 1)
    return values[low] + (values[high] - values[low]) * (rank - low)

p95 = percentile(samples, 0.95)
median = percentile(samples, 0.5)
# Compare the same rounded value that is printed, so a 5.004 sample cannot
# print "p95=5.00" and still fail. The raw value stays in the failure message.
p95_rounded = round(p95, 2)
print(f"n={len(samples)} min={samples[0]:.2f} median={median:.2f} p95={p95_rounded:.2f} max={samples[-1]:.2f}")
sys.exit(0 if p95_rounded <= budget else 3)
PY
) || fail "p95 over $REPS samples exceeds ${BUDGET}s: $STATS"
DISPLAY=":$DISPLAY_NUM" import -window root "$OUT/latency-shot.png" 2>/dev/null || true
printf '%s PASS latency_probe %s reps=%s max_change_to_panel=%ss budget=%ss\n' \
    "$(ts)" "$STATS" "$REPS" "$MAX_SECS" "$BUDGET"
