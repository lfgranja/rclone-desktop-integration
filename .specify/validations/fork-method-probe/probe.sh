#!/bin/sh
# One live probe of the pinned fork: method registry, VFS stats/queue over a
# real mount created with vfsOpt FieldNames, disk usage, bandwidth limit and
# the option/provider schema. Read-only besides a scratch mount under /var/tmp.
set -eu
FORK=/var/tmp/fork/rclone-v1.76.0-beta.10544.45a804510.001-vfs-file-status-linux-amd64/rclone
BASE=/var/tmp/fork/probe-methods
mkdir -p "$BASE/mnt" "$BASE/data"
echo hello > "$BASE/data/a.txt"
"$FORK" rcd --rc-addr 127.0.0.1:5599 --rc-user u --rc-pass p --config "$BASE/rclone.conf" >"$BASE/rcd.log" 2>&1 &
RCD=$!
trap 'fusermount -u "$BASE/mnt" >/dev/null 2>&1 || true; kill "$RCD" >/dev/null 2>&1 || true' EXIT
sleep 2
C() { curl -sS -u u:p -H 'Content-Type: application/json' -X POST "$@"; }
RC=http://127.0.0.1:5599

echo '== version =='
C $RC/core/version -d '{}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("version"))'

echo '== métodos =='
C $RC/rc/list -d '{}' > "$BASE/rc-list.json"
python3 - "$BASE/rc-list.json" <<'PY'
import json, sys
cmds = {c["Path"] for c in json.load(open(sys.argv[1]))["commands"]}
want = ["vfs/stats","vfs/queue","vfs/queue-set-expiry","vfs/list","vfs/forget","core/du","core/bwlimit",
        "core/transferred","core/stats-reset","options/info","config/providers","operations/size",
        "operations/check","operations/hashsum","operations/hashsumfile","operations/list","operations/stat",
        "operations/mkdir","operations/movefile","operations/deletefile","operations/rmdir","operations/purge",
        "sync/copy","sync/sync","sync/move","job/status","job/stop","job/list","mount/types","mount/unmountall",
        "rc/list","operations/fsinfo","operations/copyurl","operations/cleanup"]
print("total", len(cmds))
missing = [w for w in want if w not in cmds]
for w in want:
    print(("OK  " if w in cmds else "MISS"), w)
if missing:
    sys.exit(1)
PY

C $RC/config/create -d '{"name":"probe","type":"local","parameters":{}}' >/dev/null
echo '== mount com vfsOpt FieldName (CacheMode=writes) =='
C $RC/mount/mount -d "{\"fs\":\"probe:$BASE/data\",\"mountPoint\":\"$BASE/mnt\",\"vfsOpt\":{\"CacheMode\":\"writes\"}}"
sleep 2
echo '== mount/listmounts =='
C $RC/mount/listmounts -d '{}'
echo '== vfs/list =='
C $RC/vfs/list -d '{}'
echo '== vfs/stats (filtrado) =='
C $RC/vfs/stats -d '{}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print(json.dumps({k:d.get(k) for k in ("inUse","metadataCache")}, ensure_ascii=False)); print("opt.CacheMode =", d.get("opt",{}).get("CacheMode")); print("diskCache =", json.dumps(d.get("diskCache"))[:300])'
echo '== vfs/queue =='
C $RC/vfs/queue -d '{}'
echo '== core/du =='
C $RC/core/du -d "{\"dir\":\"$BASE\"}"
echo '== core/bwlimit consulta =='
C $RC/core/bwlimit -d '{}'
echo '== core/bwlimit set 1M:100k =='
C $RC/core/bwlimit -d '{"rate":"1M:100k"}'
C $RC/core/bwlimit -d '{"rate":"off"}' >/dev/null
echo '== config/providers =='
C $RC/config/providers -d '{}' | python3 -c 'import json,sys; p=json.load(sys.stdin)["providers"]; print("providers", len(p), "options", sum(len(x["Options"]) for x in p))'
echo '== options/info blocks=vfs,mount =='
C $RC/options/info -d '{"blocks":"vfs,mount"}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print({k: len(v) for k, v in d.items()})'
echo '== operations/fsinfo (probe:) =='
C $RC/operations/fsinfo -d '{"fs":"probe:"}' | python3 -c 'import json,sys; d=json.load(sys.stdin); f=d.get("Features", d.get("features", {})); print("top:", sorted(d.keys())); print("Features keys:", len(f), "true:", sum(1 for v in f.values() if v))'
echo '== unmount =='
C $RC/mount/unmount -d "{\"mountPoint\":\"$BASE/mnt\"}"
