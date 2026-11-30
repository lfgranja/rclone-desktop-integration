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
  local label=${1:-remain}
  local survivors
  survivors=$(pgrep -af 'rclone rcd --rc-addr' 2>/dev/null || true)
  [ -z "$survivors" ] || fail "orphan rclone rcd still running: $survivors"
  log_pass "zero rclone rcd processes $label"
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

# No --collect in the shared options: force mode must keep the unit loaded
# long enough to read Result/ExecMainStatus/MainPID. A garbage-collected unit
# can report ExecMainStatus=0 and hide an exec failure (e.g. 127).
common=(
  --user
  "--unit=$unit"
  --property=Type=exec
  --property=KillMode=control-group
  --property=ExitType=cgroup
  --property=TimeoutStopSec=10
  "--property=WorkingDirectory=${root}"
)

assert_no_rcd "before launch"
log_pass "start mode=$mode unit=$unit root=$root"
unit_started=1

if [ "$mode" = normal ]; then
  # --wait drains the whole cgroup (ExitType=cgroup); bound it at 25s.
  set +e
  timeout 25s systemd-run "${common[@]}" --collect --wait bash "${root}/scripts/ci/rc_lab_probe.sh"
  rc=$?
  set -e
  [ "$rc" -eq 0 ] || fail "probe unit did not complete cleanly (rc=$rc)"
  log_pass "probe unit completed and cgroup drained"
else
  # Take one immediate, atomic snapshot of the unit state. A global pgrep is
  # never evidence here: a stale rcd from an earlier run could satisfy it.
  # --collect is deliberately absent from ${common[@]} in force mode, so the
  # unit stays inspectable until these fields are read.
  systemd-run "${common[@]}" bash "${root}/scripts/ci/rc_lab_probe.sh"

  load_state= result= main_status= main_pid=
  while IFS='=' read -r key value; do
    case "$key" in
      LoadState)      load_state=$value ;;
      Result)         result=$value ;;
      ExecMainStatus) main_status=$value ;;
      MainPID)        main_pid=$value ;;
    esac
  done < <(systemctl --user show "$unit" \
    -p LoadState -p Result -p ExecMainStatus -p MainPID 2>/dev/null || true)

  case "$load_state:$result" in
    *not-found*|*exec-failed*)
      fail "unit $unit failed to load/exec (LoadState=$load_state Result=$result ExecMainStatus=$main_status); refusing to report success"
      ;;
  esac
  [ "$main_status" != "127" ] || fail "unit $unit exited 127 (probe never ran); refusing to report success"
  case "$main_pid" in
    ''|0|*[!0-9]*)
      fail "unit $unit has no main process (LoadState=$load_state Result=$result ExecMainStatus=$main_status MainPID=${main_pid:-<empty>}); refusing to report success"
      ;;
  esac

  # Prove *this* launch ran the probe: only an rclone child of the unit's
  # MainPID counts. Bounded: 50x0.1s. No argv/password is printed.
  probe_started=0
  for i in {1..50}; do
    if pgrep -P "$main_pid" -af rclone >/dev/null 2>&1; then
      probe_started=1
      break
    fi
    sleep 0.1
  done
  [ "$probe_started" -eq 1 ] || fail "probe did not start an rclone child of MainPID=$main_pid (unit=$unit Result=$result ExecMainStatus=$main_status); refusing to report success"
  log_pass "probe confirmed started (rclone child of MainPID=$main_pid); force-stopping unit"
  systemctl --user stop "$unit" >/dev/null 2>&1 || true
  wait_unit_inactive || fail "unit $unit still active 25s after forced stop"
  log_pass "unit inactive after forced stop"
fi

assert_no_rcd "remain"

if [ "$mode" = normal ]; then
  printf '%s PASS A82 rc_lab_probe_systemd mode=normal unit=%s rcd=0\n' "$(ts)" "$unit"
else
  printf '%s PASS A83 rc_lab_probe_systemd mode=force unit=%s rcd=0\n' "$(ts)" "$unit"
fi
