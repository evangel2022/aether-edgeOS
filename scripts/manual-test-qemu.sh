#!/bin/bash
################################################################################
# Aether-EdgeOS -- 手工测试启动器 (AEOS-004)
#
# 用法:
#   bash scripts/manual-test-qemu.sh              # Robotics Edition (默认)
#   bash scripts/manual-test-qemu.sh edge         # Edge Edition (无 ROS)
#
# 它会:
#   1. 把 rootfs.ext2 复制成一份测试副本 (绝不写原产物)
#   2. 用已验证的参数启动 QEMU，串口直接连到你的终端
#
# 退出: Ctrl-A 然后按 X
################################################################################
set -uo pipefail

WHICH="${1:-robotics}"

case "$WHICH" in
    robotics|rob)
        IMGDIR=/root/aeos-004-robotics/output/images
        NAME="Aether-EdgeOS 0.1.0 Robotics"
        DISK=/root/manual-test-robotics.ext2
        ;;
    edge)
        IMGDIR=/root/aeos-004-edge/output/images
        NAME="Aether-EdgeOS 0.1.0 Edge"
        DISK=/root/manual-test-edge.ext2
        ;;
    -h|--help|help)
        sed -n '2,14p' "${BASH_SOURCE[0]}"
        exit 0 ;;
    *)
        echo "未知选项: $WHICH  (可用: robotics | edge)" >&2
        echo "        试一下: bash scripts/manual-test-qemu.sh --help" >&2
        exit 1 ;;
esac

IMAGE="$IMGDIR/Image"
ROOTFS="$IMGDIR/rootfs.ext2"

for f in "$IMAGE" "$ROOTFS"; do
    if [ ! -r "$f" ]; then
        echo "ERROR: 缺少文件 $f" >&2
        echo "       请先运行 scripts/build.sh" >&2
        exit 1
    fi
done

if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
    echo "ERROR: 找不到 qemu-system-aarch64" >&2
    exit 1
fi

echo "=================================================================="
echo " $NAME"
echo "=================================================================="
echo "  内核    : $IMAGE"
echo "  根文件  : $ROOTFS"
echo "  测试副本: $DISK"
echo

# 每次启动都用干净的副本，保证可重复
echo ">>> 准备测试磁盘副本 (原产物不会被修改)"
cp -f "$ROOTFS" "$DISK"
echo "    完成 ($(stat -c %s "$DISK") bytes)"
echo

PW_FILE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/.credentials/root-password.txt"
if [ -r "$PW_FILE" ]; then
    echo ">>> 登录信息"
    echo "    用户名: root"
    echo "    口令  : 见 $PW_FILE"
    echo "            (在另一个终端执行: cat $PW_FILE)"
    echo
fi

echo ">>> 启动 QEMU (TCG 软件模拟, 约 7-60 秒到登录提示符)"
echo "    退出虚拟机: Ctrl-A 然后按 X"
echo "=================================================================="
echo

exec qemu-system-aarch64 \
    -M virt \
    -cpu cortex-a53 \
    -accel tcg,thread=multi \
    -smp 2 \
    -m 1024M \
    -name "$NAME" \
    -kernel "$IMAGE" \
    -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=4" \
    -netdev "user,id=net0" \
    -device "virtio-net-device,netdev=net0" \
    -device virtio-rng-device \
    -drive "file=$DISK,if=none,format=raw,id=hd0" \
    -device "virtio-blk-device,drive=hd0" \
    -nographic
