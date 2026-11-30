#!/usr/bin/env bash
# Deterministic Linux RC lab probe (cycle 023 / A76).
# Invariant: the generated password is never printed or written to a file;
# only HTTP status codes and fixed PASS/FAIL tokens reach stdout/stderr.

set -euo pipefail

ts() { date -u +%Y-%m-%dT%H:%M:%SZ; }

log_pass() {
  printf '%s PASS %s\n' "$(ts)" "$*"
}

fail() {
  printf '%s FAIL %s\n' "$(ts)" "$*" >&2
  exit 1
}

command -v rclone >/dev/null 2>&1 || fail "rclone unavailable"
command -v curl >/dev/null 2>&1 || fail "curl unavailable"

tmp=$(mktemp -d)
RCD_PID=

stop_rcd() {
  [ -n "${RCD_PID:-}" ] || return 0
  kill -TERM "$RCD_PID" 2>/dev/null || true
  # Bounded grace period; escalate to KILL only if the process survives.
  for _ in {1..20}; do
    kill -0 "$RCD_PID" 2>/dev/null || break
    sleep 0.05
  done
  if kill -0 "$RCD_PID" 2>/dev/null; then
    kill -KILL "$RCD_PID" 2>/dev/null || true
  fi
  # rclone can survive as an orphan, so sweep by loopback port as well.
  # The pattern contains only the port, never credentials.
  pkill -f "rclone rcd --rc-addr 127.0.0.1:$port" 2>/dev/null || true
  wait "$RCD_PID" 2>/dev/null || true
}

cleanup() {
  trap - EXIT
  stop_rcd
  if [ -n "${tmp:-}" ] && [ -d "$tmp" ]; then
    rm -rf -- "$tmp"
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

: > "$tmp/rclone.conf"

# Generated in-process only. od reads exactly N bytes, so pipefail cannot be
# tripped by a SIGPIPE the way `tr ... | head -c` would be.
pass=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
[ -n "$pass" ] || fail "password generation failed"

wrong=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
while [ "$wrong" = "$pass" ]; do
  wrong=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
done

random_port() {
  n=$(od -An -N2 -tu2 /dev/urandom | tr -d ' \n')
  printf '%s' "$((20000 + 10#$n % 40000))"
}

port=
ready=0
attempt=1
while [ "$attempt" -le 5 ]; do
  port=$(random_port)
  # rclone credentials travel in the environment; this PID is the real rcd.
  RCLONE_RC_USER=lab RCLONE_RC_PASS="$pass" rclone rcd \
    --rc-addr "127.0.0.1:$port" --config "$tmp/rclone.conf" >/dev/null 2>&1 &
  RCD_PID=$!
  ready=0
  for _ in {1..50}; do
    if ! kill -0 "$RCD_PID" 2>/dev/null; then
      break
    fi
    # curl credentials go through a stdin config, never the argv.
    code=$(printf 'user = "lab:%s"\n' "$pass" | curl -s -o /dev/null -w '%{http_code}' --max-time 2 \
      -K - -X POST -H 'Content-Type: application/json' -d '{}' \
      "http://127.0.0.1:$port/rc/noop" 2>/dev/null || true)
    if [ "$code" = "200" ]; then
      ready=1
      break
    fi
    sleep 0.1
  done
  if [ "$ready" -eq 1 ]; then
    break
  fi
  stop_rcd
  RCD_PID=
  attempt=$((attempt + 1))
done
[ "$ready" -eq 1 ] || fail "rclone rcd did not become ready"

code_auth=$(printf 'user = "lab:%s"\n' "$pass" | curl -s -o /dev/null -w '%{http_code}' --max-time 5 \
  -K - -X POST -H 'Content-Type: application/json' -d '{}' \
  "http://127.0.0.1:$port/rc/noop" 2>/dev/null || true)
code_noauth=$(curl -s -o /dev/null -w '%{http_code}' --max-time 5 \
  -X POST -H 'Content-Type: application/json' -d '{}' \
  "http://127.0.0.1:$port/rc/noop" 2>/dev/null || true)
code_wrong=$(printf 'user = "lab:%s"\n' "$wrong" | curl -s -o /dev/null -w '%{http_code}' --max-time 5 \
  -K - -X POST -H 'Content-Type: application/json' -d '{}' \
  "http://127.0.0.1:$port/rc/noop" 2>/dev/null || true)

[ "$code_auth" = "200" ] || fail "authenticated /rc/noop expected 200, got $code_auth"
log_pass "authenticated rc/noop HTTP 200"

[ "$code_noauth" = "401" ] || fail "unauthenticated /rc/noop expected 401, got $code_noauth"
log_pass "unauthenticated rc/noop HTTP 401"

[ "$code_wrong" = "401" ] || fail "wrong-credential /rc/noop expected 401, got $code_wrong"
log_pass "wrong-credential rc/noop HTTP 401"

mkdir -p "$tmp/fixture/visible"
touch "$tmp/fixture"/f_{1..9800}.dat
touch "$tmp/fixture/visible"/v_{1..200}.dat

fixture_count=$(find "$tmp/fixture" -type f | wc -l | tr -d '[:space:]')
visible_count=$(find "$tmp/fixture/visible" -type f | wc -l | tr -d '[:space:]')

[ "$fixture_count" = "10000" ] || fail "fixture count expected 10000, got $fixture_count"
log_pass "fixture files 10000"

[ "$visible_count" = "200" ] || fail "visible fixture count expected 200, got $visible_count"
log_pass "visible fixture files 200"

printf '%s PASS A76 rc_lab_probe auth=200 noauth=401 wrong_auth=401 fixtures=10000 visible=200\n' "$(ts)"
