#!/usr/bin/env bash
# Qt/KF cross-version build matrix lab (cycle 149, SWE interview decision 3
# — R$0 venue): builds the real Dolphin plugins via dolphin_build.sh in two
# distinct Fedora containers (different Qt6/KF6) and records per-image Qt/KF
# versions, hashes and DT_NEEDED sonames. Proves the sources build against
# more than one KF6/Qt6 — it does NOT prove GUI runtime loading in Dolphin
# (that remains the containerized menu labs). Opt-in lab (not in verify.sh).
# Env: QT_KF_MATRIX_IMAGES (space-separated, default "fedora:44 fedora:45").
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
IMAGES="${QT_KF_MATRIX_IMAGES:-fedora:44 fedora:45}"
PARENT="/tmp"
[ -d /tmp/opencode ] && PARENT="/tmp/opencode"
OUT_ROOT="$(mktemp -d "$PARENT/rclone-qt-kf-matrix.XXXXXX")"

cleanup() {
  case "$OUT_ROOT" in
    */rclone-qt-kf-matrix.*) rm -rf "$OUT_ROOT" ;;
    *) echo "qt-kf-matrix-lab: refusing to remove unexpected OUT_ROOT=$OUT_ROOT" >&2 ;;
  esac
}
trap cleanup EXIT

command -v docker >/dev/null || { echo "qt-kf-matrix-lab: docker not found" >&2; exit 1; }
docker info >/dev/null 2>&1 || { echo "qt-kf-matrix-lab: docker daemon unavailable" >&2; exit 1; }

fail=0
for IMAGE in $IMAGES; do
  SAFE="$(echo "$IMAGE" | tr ':.' '__')"
  BUILD_OUT="$OUT_ROOT/$SAFE"
  mkdir -p "$BUILD_OUT"
  echo "=== image=$IMAGE ==="
  if ! FEDORA_IMAGE="$IMAGE" SMOKE_OUT="$BUILD_OUT" bash "$ROOT/scripts/ci/dolphin_build.sh" >"$BUILD_OUT/lab-run.log" 2>&1; then
    echo "BUILD FAIL image=$IMAGE (ver $BUILD_OUT/lab-run.log)" >&2
    tail -5 "$BUILD_OUT/lab-run.log" >&2 || true
    fail=1
    continue
  fi
  echo "build: PASS"
  grep '^image_id=' "$BUILD_OUT/BUILD_INFO" || true
  QT_VER="$(docker run --rm "$IMAGE" bash -c 'dnf install -y -q qt6-qtbase kf6-kio >/dev/null 2>&1; rpm -q --qf "%{VERSION}\n" qt6-qtbase kf6-kio 2>/dev/null | paste -sd, -' 2>/dev/null || echo unknown)"
  echo "qt6-qtbase,kf6-kio: $QT_VER"
  case "$QT_VER" in
    ''|unknown|*"not installed"*)
      echo "VERSION QUERY FAIL image=$IMAGE (ver $BUILD_OUT/lab-run.log)" >&2
      fail=1
      ;;
  esac
  echo "sha256:"
  cat "$BUILD_OUT/SHA256SUMS"
  echo "ldd rcloneoverlay.so (Qt/KF sonames; stderr visível de propósito — avisos de versão Qt/KF são achado, não ruído):"
  ldd "$BUILD_OUT/rcloneoverlay.so" | grep -E 'Qt6|KF6' || echo "(none matched)"
done

if [ "$fail" -ne 0 ]; then
  echo "qt-kf-matrix-lab: FAIL (some image failed; see per-image lab-run.log lines above)" >&2
  trap - EXIT
  echo "qt-kf-matrix-lab: artifacts kept at $OUT_ROOT for inspection" >&2
  exit 1
fi
echo "qt-kf-matrix-lab: PASS images=$IMAGES"
