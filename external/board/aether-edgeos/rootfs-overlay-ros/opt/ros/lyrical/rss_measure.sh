#!/bin/bash
# Measure the non-root ROS node RSS reliably.
# Approach: launch the node via ros-runtime run in the BACKGROUND of the guest
# with a screen-less persistent shell (setsid), then read /proc from the root
# shell. Fall back to measuring via the cgroup if the pid is not visible.
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
OUT=/mnt/e/OS/aether-edgeOS/work/aeos-004/evidence/004-rss-measure.txt
{
echo "=== strategy: start node detached, then sample /proc repeatedly ==="
cat > /tmp/launch_node.sh <<'EOS'
#!/bin/bash
exec /opt/ros/lyrical/bin/aether_listener
EOS
chmod 755 /tmp/launch_node.sh

# Use setsid + nohup so the node outlives the invoking su session
setsid su -s /bin/bash ros -c \
  'env LD_LIBRARY_PATH=/opt/ros/lyrical/lib RMW_IMPLEMENTATION=rmw_fastrtps_cpp \
   HOME=/var/lib/ros /opt/ros/lyrical/bin/aether_listener' \
  >/tmp/node.log 2>&1 < /dev/null &
echo "  launched (shell pid $!)"

SAMPLE=""
for i in $(seq 1 20); do
  sleep 1
  P=$(pgrep -f '/opt/ros/lyrical/bin/aether_listener' 2>/dev/null | head -1)
  if [ -n "$P" ]; then
    R=$(awk '/^VmRSS:/{print $2}' /proc/$P/status 2>/dev/null)
    T=$(awk '/^Threads:/{print $2}' /proc/$P/status 2>/dev/null)
    U=$(awk '/^Uid:/{print $2}' /proc/$P/status 2>/dev/null)
    G=$(awk '/^Gid:/{print $2}' /proc/$P/status 2>/dev/null)
    C=$(head -1 /proc/$P/cgroup 2>/dev/null)
    if [ -n "$R" ]; then
      SAMPLE="pid=$P uid=$U gid=$G threads=$T rss_kb=$R cgroup=$C"
      break
    fi
  fi
done

if [ -n "$SAMPLE" ]; then
  echo "  SAMPLE: $SAMPLE"
  P=$(echo "$SAMPLE" | sed 's/pid=\([0-9]*\).*/\1/')
  echo "  --- /proc/$P/status (memory) ---"
  grep -E '^(Name|Threads|VmPeak|VmSize|VmRSS|VmData|VmStk|VmExe|VmLib):' /proc/$P/status 2>/dev/null | sed 's/^/    /'
  echo "  --- cgroup ---"
  echo "    $(cat /proc/$P/cgroup 2>/dev/null | head -1)"
  echo "  --- cgroup memory.current ---"
  echo "    $(cat /sys/fs/cgroup/aether-ros/memory.current 2>/dev/null) bytes"
else
  echo "  NODE NOT FOUND; dumping cgroup state"
  echo "    pids.current=$(cat /sys/fs/cgroup/aether-ros/pids.current 2>/dev/null)"
  echo "    memory.current=$(cat /sys/fs/cgroup/aether-ros/memory.current 2>/dev/null)"
  echo "    node.log:"; head -10 /tmp/node.log 2>/dev/null | sed 's/^/      /'
fi

pkill -9 -f aether_listener 2>/dev/null
echo "=== done ==="
} 2>&1 | tee "$OUT"
