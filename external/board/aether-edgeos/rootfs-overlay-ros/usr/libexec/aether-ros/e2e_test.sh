#!/bin/sh
################################################################################
# Aether-EdgeOS C3 - Node/Topic end-to-end test (runs INSIDE the guest)
#
# Deterministic: starts the listener, waits for it to advertise, runs the
# talker for N messages, collects BOTH logs, and prints machine-checkable
# counters. Exit 0 only if messages were actually delivered.
################################################################################
set -u
. /opt/ros/lyrical/setup.bash
export ROS_DOMAIN_ID=${ROS_DOMAIN_ID:-7}
export AETHER_MSG_COUNT=${AETHER_MSG_COUNT:-10}
export ROS_LOG_DIR=/tmp/roslog
mkdir -p "$ROS_LOG_DIR"

BIN=/opt/ros/lyrical/bin
TALKER_LOG=/tmp/aether_talker.log
LISTENER_LOG=/tmp/aether_listener.log
rm -f "$TALKER_LOG" "$LISTENER_LOG"

echo "E2E_BEGIN domain=$ROS_DOMAIN_ID count=$AETHER_MSG_COUNT"

# 1. start listener in the background
"$BIN/aether_listener" > "$LISTENER_LOG" 2>&1 &
LPID=$!
echo "E2E_LISTENER_PID=$LPID"

# 2. wait for the listener to actually be up (poll its log, max 20s)
i=0
while [ $i -lt 20 ]; do
    if grep -q AETHER_LISTENER_STARTED "$LISTENER_LOG" 2>/dev/null; then
        echo "E2E_LISTENER_READY after ${i}s"
        break
    fi
    sleep 1
    i=$((i+1))
done
if ! grep -q AETHER_LISTENER_STARTED "$LISTENER_LOG" 2>/dev/null; then
    echo "E2E_LISTENER_NOT_READY"
    cat "$LISTENER_LOG"
    kill $LPID 2>/dev/null
    exit 2
fi

# 3. extra settle time so the DDS discovery handshake completes
sleep 3

# 4. run the talker in the FOREGROUND so it completes fully
"$BIN/aether_talker" > "$TALKER_LOG" 2>&1
TRC=$?
echo "E2E_TALKER_RC=$TRC"

# 5. give the listener time to receive the tail
sleep 5
kill $LPID 2>/dev/null
wait $LPID 2>/dev/null

# 6. counters
TX=$(grep -c '^AETHER_TX ' "$TALKER_LOG" 2>/dev/null || echo 0)
RX=$(grep -c '^AETHER_RX ' "$LISTENER_LOG" 2>/dev/null || echo 0)
echo "E2E_TX_COUNT=$TX"
echo "E2E_RX_COUNT=$RX"

echo "---TALKER LOG (first 12)---"
head -12 "$TALKER_LOG" 2>/dev/null
echo "---LISTENER LOG (first 12)---"
head -12 "$LISTENER_LOG" 2>/dev/null

if [ "$TX" -ge 1 ] && [ "$RX" -ge 1 ]; then
    echo "E2E_RESULT=PASS"
    exit 0
else
    echo "E2E_RESULT=FAIL"
    exit 1
fi
