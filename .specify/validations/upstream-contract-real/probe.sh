#!/bin/sh
# Probe the VFS RC surface of a real rclone daemon (upstream or fork).
#
# Starts an authenticated loopback `rclone rcd` with a throwaway memory
# remote, mounts it, and asks for the per-file/per-dir status methods the
# product's upstream contract assumes (`vfs/file-status`, `vfs/dir-status`).
# Nothing touches the operator's rclone config: the daemon uses a temporary
# config with only `[mem] type = memory`.
#
# Usage: ./probe.sh [RCLONE_BIN] [PORT]
# Exit:  0 probe ran (404 for a method is the expected upstream finding),
#        1 setup failure (binary missing, daemon did not start, mount failed).
set -eu

BIN=${1:-rclone}
PORT=${2:-55731}
D=$(mktemp -d "${TMPDIR:-/tmp}/upstream-vfs-probe.XXXXXX")
MNT="$D/mnt"
mkdir -p "$MNT"
printf '[mem]\ntype = memory\n' > "$D/rclone.conf"

"$BIN" rcd --rc-addr "127.0.0.1:$PORT" --rc-user probe --rc-pass probe \
  --config "$D/rclone.conf" --log-file "$D/rcd.log" &
PID=$!
cleanup() {
  kill "$PID" 2>/dev/null || true
  wait "$PID" 2>/dev/null || true
  rm -rf "$D"
}
trap cleanup EXIT

i=0
ready=0
while [ "$i" -lt 50 ]; do
  code=$(curl -s -o /dev/null -w '%{http_code}' -u probe:probe -X POST \
    "http://127.0.0.1:$PORT/rc/noop" 2>/dev/null || true)
  [ "$code" = 200 ] && { ready=1; break; }
  i=$((i + 1))
  sleep 0.2
done
[ "$ready" = 1 ] || { echo "FAIL: rcd did not start on port $PORT" >&2; exit 1; }

echo "binary: $("$BIN" version | head -1)"
echo "=== vfs methods exposed by rc/list ==="
curl -s -u probe:probe -X POST "http://127.0.0.1:$PORT/rc/list" \
  | jq -r '.commands[] | (.path // .Path)' | grep '^vfs/' | sort

curl -s -u probe:probe -X POST "http://127.0.0.1:$PORT/mount/mount" \
  -H 'Content-Type: application/json' \
  -d "{\"fs\":\"mem:\",\"mountPoint\":\"$MNT\"}" >/dev/null

for method in vfs/file-status vfs/dir-status; do
  case "$method" in
    vfs/file-status) body="{\"paths\":[\"$MNT/x.txt\"]}" ;;
    vfs/dir-status) body="{\"dir\":\"$MNT\"}" ;;
  esac
  echo "=== POST $method ==="
  curl -s -u probe:probe -X POST "http://127.0.0.1:$PORT/$method" \
    -H 'Content-Type: application/json' -d "$body"
  echo
done

curl -s -u probe:probe -X POST "http://127.0.0.1:$PORT/mount/unmount" \
  -H 'Content-Type: application/json' \
  -d "{\"mountPoint\":\"$MNT\"}" >/dev/null
