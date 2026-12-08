#!/bin/bash
################################################################################
# Aether-EdgeOS  --  QEMU launch script  (AEOS-001-VM)
#
# Boots the Aether-EdgeOS aarch64 image under QEMU "virt" using TCG
# (pure software emulation - no KVM, no hardware virtualization).
#
# Usage:
#   scripts/run-qemu.sh                 # interactive: boot to login on console
#   scripts/run-qemu.sh --disk          # also attach a 2nd virtio-blk disk
#   scripts/run-qemu.sh --selftest      # non-interactive automated validation
#
# Console: PL011 UART (ttyAMA0), 115200 baud, routed to stdio.
# Login   : root / aether
################################################################################
set -euo pipefail

# ---- locate project root (works from any cwd) -------------------------------
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJ_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
IMAGE_DIR="$PROJ_DIR/output/images"

IMAGE="$IMAGE_DIR/Image"
ROOTFS="$IMAGE_DIR/rootfs.ext4"

# ---- sanity ----------------------------------------------------------------
for f in "$IMAGE" "$ROOTFS"; do
    if [ ! -r "$f" ]; then
        echo "ERROR: missing artifact: $f" >&2
        echo "       Run scripts/build.sh first." >&2
        exit 1
    fi
done

if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
    echo "ERROR: qemu-system-aarch64 not found in PATH" >&2
    exit 1
fi

# ---- options ---------------------------------------------------------------
EXTRA_ARGS=()
ATTACH_DISK=0
SELFTEST=0
while [ $# -gt 0 ]; do
    case "$1" in
        --disk)     ATTACH_DISK=1 ;;
        --selftest) SELFTEST=1; ATTACH_DISK=1 ;;
        -h|--help)  sed -n '2,20p' "${BASH_SOURCE[0]}"; exit 0 ;;
        *)          EXTRA_ARGS+=("$1") ;;
    esac
    shift
done

# ---- optional second virtio-blk disk (write-enabled, for vda/vdb checks) ----
#
# IMPORTANT DEVICE-ORDER NOTE
# ---------------------------
# On QEMU's "virt" machine, virtio-mmio devices are probed in REVERSE the
# order they are declared on the command line. Linux therefore assigns
# /dev/vda to the LAST-declared virtio-blk device. To keep the root
# filesystem reliably on /dev/vda regardless of how many disks are attached,
# the root disk is always declared LAST.
#
# (Without this, adding a second disk silently moves the rootfs to /dev/vdb
#  and the kernel panics with "VFS: Unable to mount root fs on /dev/vda".)
DISK_ARGS=()
if [ "$ATTACH_DISK" -eq 1 ]; then
    DATA_DISK="$IMAGE_DIR/aether-data.img"
    if [ ! -f "$DATA_DISK" ]; then
        echo ">>> creating secondary virtio disk: $DATA_DISK (64M)"
        qemu-img create -f raw "$DATA_DISK" 64M >/dev/null
    fi
    DISK_ARGS=(
        -drive "file=$DATA_DISK,if=none,format=raw,id=hd1"
        -device "virtio-blk-device,drive=hd1"
    )
fi

# ---- QEMU command ----------------------------------------------------------
#
# -M virt          QEMU ARM VirtED platform (aarch64)
# -cpu cortex-a53  ARMv8-A CPU model
# -accel tcg       TCG software emulation (requirement: no hardware virt)
# -smp 2           2 vCPUs (exercises SMP + scheduler paths)
# -m 512M          512 MiB RAM
# -nographic       serial on stdio, no graphical window
# -netdev user     user-mode NAT networking
# -device virtio-net-device   VirtIO network adapter (MMIO)
# -device virtio-rng-device   virtio entropy source
# -device virtio-blk-device   VirtIO block device (root disk declared LAST)
#
set -x
qemu-system-aarch64 \
    -M virt \
    -cpu cortex-a53 \
    -accel tcg,thread=multi \
    -smp 2 \
    -m 512M \
    -name "Aether-EdgeOS AEOS-001-VM" \
    -kernel "$IMAGE" \
    -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=7 aether.os=AEOS-001-VM" \
    "${DISK_ARGS[@]}" \
    -netdev "user,id=net0,hostfwd=tcp::2222-:22" \
    -device "virtio-net-device,netdev=net0" \
    -device "virtio-rng-device" \
    -drive "file=$ROOTFS,if=none,format=raw,id=hd0" \
    -device "virtio-blk-device,drive=hd0" \
    -nographic \
    "${EXTRA_ARGS[@]}"
