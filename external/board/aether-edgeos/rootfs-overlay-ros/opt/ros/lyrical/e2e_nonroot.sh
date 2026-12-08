#!/bin/sh
################################################################################
# AEOS-004 -- non-root Node/Topic end-to-end test (runs INSIDE the guest via
# `ros-runtime run`, so it is already uid 1000).
#
# v1 failed with "librclcpp.so: cannot open shared object file": the nested
# `su` session does not inherit LD_LIBRARY_PATH from the parent shell, so the
# script must set its own runtime environment rather than relying on setup.bash
# having been sourced in the parent.
################################################################################
ROS_PREFIX=/opt/ros/lyrical
export ROS_DISTRO=lyrical
export ROS_VERSION=2
export RMW_IMPLEMENTATION=rmw_fastrtps_cpp
export LD_LIBRARY_PATH="$ROS_PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export AMENT_PREFIX_PATH="$ROS_PREFIX"
export ROS_LOG_DIR=/var/log/ros
export PATH="/usr/bin:/bin:/usr/sbin:/sbin"

BIN=$ROS_PREFIX/bin
TL=/tmp/talker.log
LL=/tmp/listener.log
rm -f "$TL" "$LL"

echo "E2E_WHOAMI uid=$(id -u) gid=$(id -g)"
echo "E2E_LD_LIBRARY_PATH=$LD_LIBRARY_PATH"

"$BIN/aether_listener" > "$LL" 2>&1 &
LPID=$!
echo "E2E_LISTENER_PID=$LPID"

i=0
while [ $i -lt 25 ]; do
    grep -q AETHER_LISTENER_STARTED "$LL" 2>/dev/null && { echo "E2E_LISTENER_READY after ${i}s"; break; }
    sleep 1; i=$((i+1))
done
if ! grep -q AETHER_LISTENER_STARTED "$LL" 2>/dev/null; then
    echo "E2E_LISTENER_NOT_READY"
    head -5 "$LL"
    kill $LPID 2>/dev/null
    exit 2
fi

sleep 3
AETHER_MSG_COUNT=8 "$BIN/aether_talker" > "$TL" 2>&1
echo "E2E_TALKER_RC=$?"
sleep 5
kill $LPID 2>/dev/null
wait $LPID 2>/dev/null

TX=$(grep -c '^AETHER_TX ' "$TL" 2>/dev/null || true)
RX=$(grep -c '^AETHER_RX ' "$LL" 2>/dev/null || true)
echo "E2E_TX_COUNT=${TX:-0}"
echo "E2E_RX_COUNT=${RX:-0}"
echo "---TALKER(first 10)---"; head -10 "$TL" 2>/dev/null
echo "---LISTENER(first 10)---"; head -10 "$LL" 2>/dev/null
[ "${TX:-0}" -ge 1 ] && [ "${RX:-0}" -ge 1 ] && { echo "E2E_RESULT=PASS"; exit 0; }
echo "E2E_RESULT=FAIL"; exit 1
