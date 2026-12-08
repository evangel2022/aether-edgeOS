#!/bin/sh
################################################################################
# Aether-EdgeOS -- non-SUID shell for the ROS runtime (AEOS-005-ERRATA-001)
#
# /bin/busybox is installed SUID root. When the unprivileged `ros` account
# execs a busybox shell, the kernel raises AT_SECURE and the dynamic linker
# strips LD_LIBRARY_PATH, so ROS scripts and their children cannot find
# librclcpp.so.
#
# This hook installs a SECOND copy of busybox with the setuid bit cleared, under
# a name that BusyBox recognises ("busybox"), so it behaves as a normal shell
# that never crosses the privilege boundary. The copy grants no privilege: same
# bytes, owner root, mode 0755, no setuid/setgid.
#
# Runs as: post-build-ros-shell.sh TARGET_DIR
################################################################################
TARGET_DIR="$1"

SRC="$TARGET_DIR/bin/busybox"
DST_DIR="$TARGET_DIR/opt/ros/lyrical"

# Robotics only: the ROS prefix exists solely in that edition.
[ -d "$DST_DIR" ] || exit 0

if [ ! -f "$SRC" ]; then
    echo "post-build-ros-shell: WARNING $SRC missing; ROS scripts may fail"
    exit 0
fi

# Two names, both required:
#   busybox      -> applet dispatch works (argv[0] == "busybox")
#   sh           -> `ros-shell script` style invocation resolves to the sh applet
install -m 0755 "$SRC" "$DST_DIR/busybox"
install -m 0755 "$SRC" "$DST_DIR/sh"
chmod u-s,g-s "$DST_DIR/busybox" "$DST_DIR/sh" 2>/dev/null || true

echo "post-build-ros-shell: installed non-SUID shells in $DST_DIR"
