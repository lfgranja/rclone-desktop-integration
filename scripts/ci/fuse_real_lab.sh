#!/usr/bin/env bash
# Real-FUSE lab (cycle 148, SWE interview decision 3 — R$0 venue): mounts a
# local directory through rclone's VFS on this host's real /dev/fuse and
# proves read + write-back end to end. Opt-in lab tooling (not in verify.sh),
# like the other scripts/ci/*probe*.sh. Overrides: FUSE_LAB_ROOT (parent dir
# for the temp lab; default /tmp/opencode when present, else /tmp).
set -euo pipefail

command -v rclone >/dev/null || { echo "fuse-real-lab: rclone not found" >&2; exit 1; }
command -v fusermount3 >/dev/null || { echo "fuse-real-lab: fusermount3 not found" >&2; exit 1; }
[ -e /dev/fuse ] || { echo "fuse-real-lab: /dev/fuse absent on this host" >&2; exit 1; }

PARENT="/tmp"
[ -d /tmp/opencode ] && PARENT="/tmp/opencode"
[ -n "${FUSE_LAB_ROOT:-}" ] && PARENT="$FUSE_LAB_ROOT"
LAB="$(mktemp -d "$PARENT/fuse-real-lab.XXXXXX")"
SRC="$LAB/src"
MNT="$LAB/mnt"
CACHE="$LAB/cache"

cleanup() {
  if mountpoint -q "$MNT" 2>/dev/null; then
    fusermount3 -u "$MNT" 2>/dev/null || true
    for _ in 1 2 3 4 5; do
      mountpoint -q "$MNT" 2>/dev/null || break
      sleep 1
    done
  fi
  if mountpoint -q "$MNT" 2>/dev/null; then
    echo "fuse-real-lab: refusing to remove LAB still mounted at $MNT" >&2
    return 0
  fi
  case "$LAB" in
    */fuse-real-lab.*) rm -rf "$LAB" ;;
    *) echo "fuse-real-lab: refusing to remove unexpected LAB=$LAB" >&2 ;;
  esac
}
trap cleanup EXIT
mkdir -p "$SRC" "$MNT" "$CACHE"

echo "rclone: $(rclone version | head -1)"
echo "fusermount3: $(fusermount3 --version | head -1)"
printf 'hello-fuse\n' > "$SRC/hello.txt"

timeout 30 rclone mount "$SRC" "$MNT" --daemon --vfs-cache-mode full --cache-dir "$CACHE"

# Poll until the mount serves the seeded file (daemon startup is async).
for _ in $(seq 1 20); do
  [ -f "$MNT/hello.txt" ] && break
  sleep 0.5
done
[ -f "$MNT/hello.txt" ] || { echo "fuse-real-lab: mount did not become ready" >&2; exit 1; }
[ "$(cat "$MNT/hello.txt")" = "hello-fuse" ] || { echo "fuse-real-lab: read mismatch" >&2; exit 1; }
echo "read-through-mount: PASS"

printf 'written-through-fuse\n' > "$MNT/novo.txt"
# VFS write-back is asynchronous (default --vfs-write-back 5s): poll the source.
written=false
for _ in $(seq 1 20); do
  if [ -f "$SRC/novo.txt" ]; then written=true; break; fi
  sleep 1
done
[ "$written" = true ] || { echo "fuse-real-lab: write-back did not land in source within 20s" >&2; exit 1; }
for _ in $(seq 1 10); do
  [ "$(cat "$SRC/novo.txt" 2>/dev/null)" = "written-through-fuse" ] && break
  sleep 1
done
[ "$(cat "$SRC/novo.txt")" = "written-through-fuse" ] || { echo "fuse-real-lab: write-back content mismatch" >&2; exit 1; }
echo "write-back-to-source: PASS"

fusermount3 -u "$MNT" || { echo "fuse-real-lab: unmount failed (trap retries cleanup)" >&2; exit 1; }
for _ in $(seq 1 10); do
  mountpoint -q "$MNT" || break
  sleep 1
done
if mountpoint -q "$MNT"; then
  echo "fuse-real-lab: $MNT still a mountpoint after unmount (trap retries cleanup)" >&2
  exit 1
fi
echo "unmount-clean: PASS"
cleanup
if mountpoint -q "$MNT" 2>/dev/null; then
  echo "fuse-real-lab: $MNT is a mountpoint after cleanup; refusing to report PASS" >&2
  exit 1
fi
trap - EXIT
echo "fuse-real-lab: PASS"
