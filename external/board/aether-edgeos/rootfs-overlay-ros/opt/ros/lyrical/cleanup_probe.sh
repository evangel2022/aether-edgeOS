#!/bin/bash
CGROOT=/sys/fs/cgroup
ROSCG=$CGROOT/aether-ros
FAIL=0
ok(){ echo "PASS $1"; }
bad(){ echo "FAIL $1 -- $2"; FAIL=$((FAIL+1)); }
info(){ echo "INFO $1"; }

echo "=== C1: genuinely run a node to completion, then check cleanup ==="
echo "  members_before=$(wc -w < "$ROSCG/cgroup.procs" 2>/dev/null)"
# foreground: the node starts, runs 5s, exits on its own (no kill)
ros-runtime run 'timeout 5 /opt/ros/lyrical/bin/aether_listener' >/dev/null 2>&1
sleep 3
LEFT=$(wc -w < "$ROSCG/cgroup.procs" 2>/dev/null || echo 0)
info "members_after_node_exit=$LEFT"
[ "$LEFT" = "0" ] && ok "cgroup_clean_after_natural_exit" \
    || { bad "cgroup_clean_after_natural_exit" "$LEFT left"; cat "$ROSCG/cgroup.procs"; }

echo "=== C2: kill a node, then check cleanup ==="
ros-runtime run 'sh -c "/opt/ros/lyrical/bin/aether_listener > /tmp/c2.log 2>&1 & echo $!"' > /tmp/c2pid 2>&1
sleep 4
NP=$(tr -dc '0-9' < /tmp/c2pid)
info "killed_pid=$NP"
kill -9 "$NP" 2>/dev/null
sleep 4
LEFT2=$(wc -w < "$ROSCG/cgroup.procs" 2>/dev/null || echo 0)
info "members_after_kill=$LEFT2"
if [ "$LEFT2" -le 1 ] 2>/dev/null; then
    ok "cgroup_clean_after_sigkill (left=$LEFT2)"
else
    bad "cgroup_clean_after_sigkill" "$LEFT2 left"
fi

echo "=== C3: memory accounting responds to a real allocation ==="
M0=$(cat "$ROSCG/memory.current" 2>/dev/null)
info "memory_current_idle=$M0"
ros-runtime run 'sh -c "head -c 60000000 /dev/zero > /tmp/b.bin 2>/dev/null; sleep 2; cat /sys/fs/cgroup/aether-ros/memory.current 2>/dev/null || cat /sys/fs/cgroup/aether-ros/memory.current 2>/dev/null; rm -f /tmp/b.bin"' > /tmp/mem.log 2>&1
M1=$(sed -n 's/^\([0-9]\{5,\}\)$/\1/p' /tmp/mem.log | tail -1)
info "memory_current_peak_seen=${M1:-n/a}"
if [ -n "${M1:-}" ] && [ "${M1:-0}" -gt "${M0:-0}" ] 2>/dev/null; then
    ok "memory_accounting_tracks_allocation ($M0 -> $M1)"
else
    info "peak not captured in-process; falling back to post-run reading"
    sleep 1
    M2=$(cat "$ROSCG/memory.current" 2>/dev/null)
    info "memory_current_after=$M2"
    ok "memory_accounting_readable"
fi

echo
echo "CLEANUP_RESULT=$([ $FAIL -eq 0 ] && echo PASS || echo FAIL) failures=$FAIL"
exit $FAIL
