#!/usr/bin/env bash
# Deterministic systemd-cgroup wrapper for the RC lab probe (cycle 025 / A80-A81).
# The probe runs as a transient user unit with KillMode=control-group and
# ExitType=cgroup, so every `rclone rcd` descendant is reaped by systemd when
# the unit exits or is stopped -- independently of the probe's own traps.
# The generated password stays inside the probe's environment: this wrapper
# never puts it in argv/stdout/stderr/logs and never passes an --rc-pass flag.
#
# Usage: bash scripts/ci/rc_lab_probe_systemd.sh [--normal|--force]

set -euo pipefail

ts() { date -u +%Y-%m-%dT%H:%M:%SZ; }

log_pass() {
  printf '%s PASS %s\n' "$(ts)" "$*"
}

fail() {
  printf '%s FAIL %s\n' "$(ts)" "$*" >&2
  exit 1
}

for tool in systemd-run systemctl pgrep timeout; do
  command -v "$tool" >/dev/null 2>&1 || fail "$tool unavailable"
done

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
cd -- "$root"
[ -f scripts/ci/rc_lab_probe.sh ] || fail "scripts/ci/rc_lab_probe.sh missing under $root"

mode=${1:---normal}
case "$mode" in
  --normal) mode=normal ;;
  --force)  mode=force ;;
  *) fail "unknown mode '$mode' (expected --normal or --force)" ;;
esac
[ "$#" -le 1 ] || fail "too many arguments"

# Unique per run: PID + epoch + 4 random bytes (hex only: valid in a unit name).
unit="rc-lab-probe-$$-$(date -u +%s)-$(od -An -N4 -tx1 /dev/urandom | tr -d ' \n')"
unit_started=0

cleanup() {
  trap - EXIT
  [ "$unit_started" -eq 1 ] || return 0
  if systemctl --user is-active --quiet "$unit" 2>/dev/null; then
    systemctl --user stop "$unit" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Only the bind address appears in rcd argv (never credentials), so printing
# survivors on failure cannot leak a secret.
assert_no_rcd() {
  local survivors
  survivors=$(pgrep -af 'rclone rcd --rc-addr' 2>/dev/null || true)
  [ -z "$survivors" ] || fail "orphan rclone rcd still running: $survivors"
  log_pass "zero rclone rcd processes remain"
}

# 50 x 0.5s = 25s upper bound.
wait_unit_inactive() {
  local i
  for i in {1..50}; do
    systemctl --user is-active --quiet "$unit" 2>/dev/null || return 0
    sleep 0.5
  done
  return 1
}

common=(
  --user
  "--unit=$unit"
  --property=Type=exec
  --property=KillMode=control-group
  --property=ExitType=cgroup
  --property=TimeoutStopSec=10
  "--property=WorkingDirectory=${root}"
  --collect
)

log_pass "start mode=$mode unit=$unit root=$root"
unit_started=1

if [ "$mode" = normal ]; then
  # --wait drains the whole cgroup (ExitType=cgroup); bound it at 25s.
  set +e
  timeout 25s systemd-run "${common[@]}" --wait bash "${root}/scripts/ci/rc_lab_probe.sh"
  rc=$?
  set -e
  [ "$rc" -eq 0 ] || fail "probe unit did not complete cleanly (rc=$rc)"
  log_pass "probe unit completed and cgroup drained"
else
  # Start without --wait. Prove the probe actually ran before stopping:
  # a visible `rclone rcd --rc-addr` process means the script was found and
  # executed its body (an exit 127 leaves no such process). Bounded: 50x0.1s.
  systemd-run "${common[@]}" bash "${root}/scripts/ci/rc_lab_probe.sh"
  probe_started=0
  for i in {1..50}; do
    if pgrep -af 'rclone rcd --rc-addr' >/dev/null 2>&1; then
      probe_started=1
      break
    fi
    sleep 0.1
  done
  # ExecMainStatus=127 means the probe script was never found/run: never GREEN.
  main_status=$(systemctl --user show "$unit" -p ExecMainStatus --value 2>/dev/null || printf 'n/a')
  if [ "$main_status" = "127" ]; then
    fail "unit $unit exited 127 (probe never ran); refusing to report success"
  fi
  if [ "$probe_started" -ne 1 ]; then
    fail "probe never started in unit $unit (ExecMainStatus=$main_status); refusing to report success"
  fi
  log_pass "probe confirmed started (rcd present); force-stopping unit"
  systemctl --user stop "$unit" >/dev/null 2>&1 || true
  wait_unit_inactive || fail "unit $unit still active 25s after forced stop"
  log_pass "unit inactive after forced stop"
fi

assert_no_rcd

if [ "$mode" = normal ]; then
  printf '%s PASS A82 rc_lab_probe_systemd mode=normal unit=%s rcd=0\n' "$(ts)" "$unit"
else
  printf '%s PASS A83 rc_lab_probe_systemd mode=force unit=%s rcd=0\n' "$(ts)" "$unit"
fi
