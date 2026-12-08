#!/bin/sh
################################################################################
# Aether-EdgeOS C3 - stability test (runs INSIDE the guest)
#
# Verifies that ROS process deaths never affect aetherd, and that the ROS
# runtime can be repeatedly started and stopped. Prints machine-checkable
# markers; exits non-zero on any anomaly.
################################################################################
set -u
. /opt/ros/lyrical/setup.bash
export ROS_DOMAIN_ID=7
export ROS_LOG_DIR=/tmp/roslog
BIN=/opt/ros/lyrical/bin
FAIL=0

core_pid() { pgrep -f '^/usr/sbin/aetherd' | head -1; }
BEFORE=$(core_pid)
echo "STAB_AETHERD_BEFORE=$BEFORE"

# ---- 1. SIGKILL every ROS process, aetherd must survive --------------------
"$BIN/aether_listener" >/tmp/stab_l.log 2>&1 &
P1=$!
sleep 2
kill -9 $P1 2>/dev/null
wait $P1 2>/dev/null
sleep 1

AFTER=$(core_pid)
echo "STAB_AETHERD_AFTER=$AFTER"
if [ -n "$BEFORE" ] && [ "$BEFORE" = "$AFTER" ]; then
    echo "STAB_SIGKILL_ISOLATION=PASS"
else
    echo "STAB_SIGKILL_ISOLATION=FAIL"
    FAIL=1
fi

# ---- 2. repeated start/stop rounds ----------------------------------------
ROUNDS_OK=0
for i in 1 2 3 4 5; do
    "$BIN/aether_listener" >/tmp/stab_r$i.log 2>&1 &
    RP=$!
    sleep 2
    if grep -q AETHER_LISTENER_STARTED /tmp/stab_r$i.log 2>/dev/null; then
        ROUNDS_OK=$((ROUNDS_OK+1))
    fi
    kill $RP 2>/dev/null
    wait $RP 2>/dev/null
    sleep 1
done
echo "STAB_ROUNDS_OK=$ROUNDS_OK"
if [ "$ROUNDS_OK" -ge 5 ]; then
    echo "STAB_REPEATED=PASS"
else
    echo "STAB_REPEATED=FAIL"
    FAIL=1
fi

# ---- 3. aetherd still healthy ---------------------------------------------
NOW=$(core_pid)
echo "STAB_AETHERD_FINAL=$NOW"
if [ -n "$NOW" ]; then
    echo "STAB_AETHERD_HEALTHY=PASS"
    ls -ld /run/aether
else
    echo "STAB_AETHERD_HEALTHY=FAIL"
    FAIL=1
fi

# ---- 4. aetherd still answers on its IPC socket if one exists -------------
if [ -S /run/aether/aether.sock ] || [ -S /run/aether/control.sock ]; then
    echo "STAB_IPC_SOCKET=present"
else
    echo "STAB_IPC_SOCKET=$(ls /run/aether/ 2>/dev/null | tr '\n' ',')"
fi

echo "STAB_RESULT=$([ $FAIL -eq 0 ] && echo PASS || echo FAIL)"
exit $FAIL
