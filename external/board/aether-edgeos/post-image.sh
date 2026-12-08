#!/bin/bash
# Aether-EdgeOS - Buildroot post-image script
# Runs after the rootfs image(s) are generated.
# Emits an artifact manifest + SHA256 sums. Everything stays inside
# $BINARIES_DIR (the project output tree).

set -e

BINARIES_DIR="$1"
AETHER_VERSION="AEOS-002"
BUILD_ID="${AEOS_BUILD_ID:-AEOS-002}"

echo ">>> [aether-edgeos] post-image: $AETHER_VERSION"

# ---- artifact manifest -------------------------------------------------
manifest="${BINARIES_DIR}/AETHER-ARTIFACTS.txt"
{
    echo "Aether-EdgeOS - Image Artifact Manifest"
    echo "Version   : ${AETHER_VERSION}"
    echo "Build ID  : ${BUILD_ID}"
    echo "Built     : $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    echo "Build host: $(uname -srm)"
    echo "Kernel    : $(make -s -C "$(dirname "$0")/../../../buildroot" kernelversion 2>/dev/null || echo 'see build log')"
    echo "-----------------------------------------------"
    for f in Image rootfs.ext4 rootfs.ext2 rootfs.tar; do
        if [ -e "${BINARIES_DIR}/${f}" ]; then
            printf '%-14s %10s  %s\n' "$f" \
                "$(stat -Lc %s "${BINARIES_DIR}/${f}")" \
                "$(file -b "${BINARIES_DIR}/${f}" | cut -c1-70)"
        fi
    done
} > "${manifest}"
cat "${manifest}"

# ---- checksums ---------------------------------------------------------
(
    cd "${BINARIES_DIR}"
    sha256sum Image rootfs.ext2 2>/dev/null || true
) > "${BINARIES_DIR}/SHA256SUMS"
cat "${BINARIES_DIR}/SHA256SUMS"

echo ">>> [aether-edgeos] post-image: done"
