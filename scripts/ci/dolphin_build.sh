#!/usr/bin/env bash
# Dolphin plugins build-only proof (ADR 0007 debt 6, cycle 114).
#
# Builds the real Dolphin plugins (overlay + action) and the T010 probe from
# this tree in a disposable Fedora 44 container (KF6 dev packages, oldest
# supported base of the F44/F45 pair — spec 007: one artifact must load on
# Qt 6.11 and 6.12; the F45-built artifact requires Qt_6.12 symbols) — the same
# CMake recipe the containerized menu lab proves — and copies the artifacts
# out with SHA256 hashes. This is the provenance step: a CI-buildable,
# hash-pinned artifact. The script itself does not stage anything; the
# ci/release workflows stage the .so files into the bundle payload after
# rechecking these hashes (deb and rpm since spec 007).
#
# Usage: scripts/ci/dolphin_build.sh
# Env:   FEDORA_IMAGE (default fedora:44), SMOKE_OUT (artifact dir).
# Exit:  0 pass, 1 failure, 77 not applicable (docker missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${SMOKE_OUT:-$(mktemp -d /tmp/rclone-dolphin-build.XXXXXX)}"
mkdir -p "$OUT"
IMAGE="${FEDORA_IMAGE:-fedora:44}"
NAME="rclone-dolphin-build-$$"
HEAD_SHA="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"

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
docker cp "$ROOT/shell_integration/dolphin" "$NAME:/tmp/src" >/dev/null

cat > "$OUT/inner.sh" <<'INNER'
#!/usr/bin/env bash
set -u
fail(){ printf 'INNER FAIL %s\n' "$*" >&2; exit 1; }
timeout 900 dnf install -y -q --setopt=install_weak_deps=False \
  gcc-c++ cmake extra-cmake-modules qt6-qtbase-devel \
  kf6-kcoreaddons-devel kf6-kio-devel \
  >/tmp/dnf.log 2>&1 \
  || { tail -25 /tmp/dnf.log; fail "dnf install"; }

cmake -S /tmp/src -B /tmp/build -DCMAKE_BUILD_TYPE=Release >/tmp/build.log 2>&1 \
  || { tail -30 /tmp/build.log; fail "cmake configure"; }
cmake --build /tmp/build -j2 >>/tmp/build.log 2>&1 \
  || { tail -40 /tmp/build.log; fail "cmake build"; }
overlay_so=$(find /tmp/build -name 'rcloneoverlay.so' | head -1)
action_so=$(find /tmp/build -name 'rcloneaction.so' | head -1)
probe_bin=$(find /tmp/build -name 'rclone-action-probe' -type f | head -1)
[ -n "$overlay_so" ] && [ -n "$action_so" ] && [ -n "$probe_bin" ] \
  || fail "artefatos ausentes: $(find /tmp/build -name '*.so' -o -name 'rclone-action-probe' | tr '\n' ' ')"
mkdir -p /tmp/out
cp "$overlay_so" /tmp/out/rcloneoverlay.so
cp "$action_so" /tmp/out/rcloneaction.so
cp "$probe_bin" /tmp/out/rclone-action-probe
cmake --version | head -1 > /tmp/out/cmake-version.txt
echo "BUILD_OK"
INNER

docker cp "$OUT/inner.sh" "$NAME:/tmp/inner.sh" >/dev/null
inner_rc=0
docker exec "$NAME" bash /tmp/inner.sh >"$OUT/lab.log" 2>&1 || inner_rc=$?
for f in rcloneoverlay.so rcloneaction.so rclone-action-probe cmake-version.txt; do
  rm -f "$OUT/$f"
  docker cp "$NAME:/tmp/out/$f" "$OUT/$f" >/dev/null 2>&1 || true
done
docker cp "$NAME:/tmp/build.log" "$OUT/build.log" >/dev/null 2>&1 || true
[ "$inner_rc" = 0 ] || fail "inner falhou rc=$inner_rc (ver $OUT/lab.log)"
grep -q "BUILD_OK" "$OUT/lab.log" || fail "BUILD_OK ausente (ver $OUT/lab.log)"
for f in rcloneoverlay.so rcloneaction.so rclone-action-probe; do
  [ -s "$OUT/$f" ] || fail "artefato $f ausente/vazio em $OUT"
done
{
  printf 'image=%s\n' "$IMAGE"
  printf 'image_id=%s\n' "$(docker image inspect "$IMAGE" --format '{{.Id}}' 2>/dev/null || echo unknown)"
  printf 'head_sha=%s\n' "$HEAD_SHA"
  printf 'built_at=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$OUT/BUILD_INFO"
(cd "$OUT" && sha256sum rcloneoverlay.so rcloneaction.so rclone-action-probe > SHA256SUMS)
pass "dolphin_build artifacts=$OUT/rcloneoverlay.so,$OUT/rcloneaction.so,$OUT/rclone-action-probe hashes=$OUT/SHA256SUMS"
