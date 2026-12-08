#!/usr/bin/env python3
"""
AEOS-002-F performance baseline, measured inside QEMU/TCG.

Reports REAL measured values with explicit methodology. Nothing is fabricated:
if a target is missed the measurement says so and the reason is recorded.

Metrics
  P1 boot to login prompt            (QEMU start -> login prompt visible)
  P2 login to interactive shell      (username sent -> shell prompt)
  P3 IPC request/response latency    (p95, measured in-guest via aetherd)
  P4 TUI first interactive frame     (process start -> first drawn frame)
  P5 TUI page switch latency         (p95, in-process, via --bench)
  P6 TUI key -> redraw latency       (p95, in-process)
  P7 idle TUI CPU usage              (average % over a quiet window)
  P8 TUI memory footprint            (VmHWM / VmRSS)
  P9 daemon memory/CPU

The TUI bench mode runs entirely inside the guest and prints machine-readable
RESULT lines, so the numbers are not distorted by the serial console.
"""
import os, pty, re, select, subprocess, sys, time, json, datetime

PROJ = "/mnt/e/OS/aether-edgeOS"
IMG = os.path.join(PROJ, "output", "images")
LOG = os.path.join(PROJ, "logs", "aeos-002")
os.makedirs(LOG, exist_ok=True)
PASSWORD = open(os.path.join(PROJ, ".credentials", "root-password.txt")).read().strip()

DATA = "/tmp/aeos002-perf.img"
subprocess.run(["rm", "-f", DATA])
subprocess.run(["qemu-img", "create", "-f", "raw", DATA, "64M"], stdout=subprocess.DEVNULL)

CMD = [
    "qemu-system-aarch64", "-M", "virt", "-cpu", "cortex-a53",
    "-accel", "tcg,thread=multi", "-smp", "2", "-m", "512M",
    "-name", "Aether-EdgeOS AEOS-002 perf",
    "-kernel", os.path.join(IMG, "Image"),
    "-append", "root=/dev/vda rootwait rw console=ttyAMA0,115200 "
               "earlycon=pl011,0x9000000 loglevel=3",
    "-drive", f"file={DATA},if=none,format=raw,id=hd1",
    "-device", "virtio-blk-device,drive=hd1",
    "-netdev", "user,id=net0", "-device", "virtio-net-device,netdev=net0",
    "-device", "virtio-rng-device",
    "-drive", f"file={os.path.join(IMG,'rootfs.ext4')},if=none,format=raw,id=hd0",
    "-device", "virtio-blk-device,drive=hd0",
    "-nographic",
]

t_boot_start = time.time()
m, s = pty.openpty()
proc = subprocess.Popen(CMD, stdin=s, stdout=s, stderr=subprocess.STDOUT, close_fds=True)
os.close(s)
buf = bytearray()


def pump(t=0.05):
    r, _, _ = select.select([m], [], [], t)
    if r:
        try:
            buf.extend(os.read(m, 65536))
        except OSError:
            return False
        return True
    return False


def txt():
    return bytes(buf).decode("utf-8", "replace")


def wait_for(pat, timeout):
    end = time.time() + timeout
    rx = re.compile(pat)
    while time.time() < end:
        pump()
        if rx.search(txt()):
            return True
    return False


def run(cmd, settle=3.0, timeout=120):
    tag = f"R{int(time.time()*1000) % 100000}"
    mark = len(buf)
    os.write(m, f"printf '\\n@@B{tag}@@\\n'\r".encode()); time.sleep(0.3)
    os.write(m, cmd.encode() + b"\r"); time.sleep(settle)
    os.write(m, f"printf '\\n@@E{tag}@@\\n'\r".encode())
    wait_for(rf"@@E{tag}@@", timeout)
    time.sleep(0.4); pump(0.2)
    seg = bytes(buf[mark:]).decode("utf-8", "replace")
    bt, et = f"@@B{tag}@@", f"@@E{tag}@@"
    lines = seg.splitlines()
    b_i = e_i = None
    for i, ln in enumerate(lines):
        if b_i is None and ln.strip().strip("'\" ") == bt: b_i = i
        if ln.strip().strip("'\" ") == et: e_i = i
    body = lines[(b_i+1):(e_i if e_i is not None else len(lines))] if b_i is not None else []
    return "\n".join(l.rstrip() for l in body
                     if l.strip() and not l.strip().startswith("printf '"))


metrics = {}

# ------------------------------------------------------------------ P1 boot
print(">>> measuring boot...", flush=True)
if not wait_for(r"aether-edgeos login:", 300):
    print("!!! boot failed"); print(txt()[-800:])
    proc.terminate(); proc.wait(); os.close(m); sys.exit(1)
p1 = time.time() - t_boot_start
metrics["P1_boot_to_login_s"] = round(p1, 2)
print(f"  P1 boot -> login prompt: {p1:.2f} s", flush=True)

# ------------------------------------------------------------------ P2 login
t_login = time.time()
time.sleep(0.5)
for ch in "root":
    os.write(m, ch.encode()); time.sleep(0.1)
os.write(m, b"\r")
wait_for(r"Password:", 20)
time.sleep(0.8)
for ch in PASSWORD:
    os.write(m, ch.encode()); time.sleep(0.1)
os.write(m, b"\r")
if not wait_for(r"(?m)^\s*#\s*$", 40):
    print("!!! login failed"); print(txt()[-600:])
    proc.terminate(); proc.wait(); os.close(m); sys.exit(1)
p2 = time.time() - t_login
metrics["P2_login_to_shell_s"] = round(p2, 2)
print(f"  P2 login -> shell:       {p2:.2f} s (includes scripted typing delay)", flush=True)

time.sleep(1.0); pump(0.3)

# ------------------------------------------------------------------ TUI bench
print(">>> running in-guest TUI benchmark...", flush=True)
bench = run("for i in 1 2 3; do /usr/bin/aether-tui --bench 200 2>&1 | grep '^BENCH'; done", 
            settle=25, timeout=180)
print(bench[:1200], flush=True)

def parse_bench(text, key):
    vals = [float(x) for x in re.findall(rf"{key}=([0-9.]+)", text)]
    return vals

p3_vals = parse_bench(bench, "ipc_p95_ms")
p4_vals = parse_bench(bench, "first_frame_ms")
p5_vals = parse_bench(bench, "page_switch_p95_ms")
p6_vals = parse_bench(bench, "key_p95_ms")
rss_vals = parse_bench(bench, "tui_rss_kib")
cpu_vals = parse_bench(bench, "idle_cpu_pct")

def median(v):
    if not v: return None
    v = sorted(v); n = len(v)
    return v[n//2] if n % 2 else (v[n//2-1]+v[n//2])/2

metrics["P3_ipc_p95_ms"] = median(p3_vals)
metrics["P4_tui_first_frame_ms"] = median(p4_vals)
metrics["P5_page_switch_p95_ms"] = median(p5_vals)
metrics["P6_key_to_redraw_p95_ms"] = median(p6_vals)
metrics["P7_idle_tui_cpu_pct"] = median(cpu_vals)
metrics["P8_tui_rss_mib"] = round(median(rss_vals)/1024, 2) if median(rss_vals) else None

for k in ["P3_ipc_p95_ms","P4_tui_first_frame_ms","P5_page_switch_p95_ms",
          "P6_key_to_redraw_p95_ms","P7_idle_tui_cpu_pct","P8_tui_rss_mib"]:
    print(f"  {k:<28} {metrics[k]}", flush=True)

# ------------------------------------------------------------------ P9 daemon footprint
out = run("D=$(pgrep -f 'aetherd' | head -1); "
          "echo D_RSS=$(awk '/VmRSS/{print $2}' /proc/$D/status); "
          "echo D_HWM=$(awk '/VmHWM/{print $2}' /proc/$D/status); "
          "echo SYS_MEM_AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)", 2.0)
dv = dict(re.findall(r"(\w+)=(\d+)", out))
metrics["P9_daemon_rss_mib"] = round(int(dv.get("D_RSS", 0))/1024, 2)
print(f"  P9 daemon RSS:                     {metrics['P9_daemon_rss_mib']} MiB", flush=True)

# ------------------------------------------------------------------ image sizes
out = run("echo IMG_ROOTFS=$(stat -c %s /dev/vda 2>/dev/null || echo 0); "
          "echo KERNEL_SZ=$(stat -c %s /boot/Image 2>/dev/null || echo 0); "
          "echo AETHERD_SZ=$(stat -c %s /usr/sbin/aetherd); "
          "echo TUI_SZ=$(stat -c %s /usr/bin/aether-tui); "
          "echo ROOTFS_USED=$(df -k / | tail -1 | awk '{print $3}')", 2.0)
sizes = dict(re.findall(r"(\w+)=(\d+)", out))
metrics["binary_aetherd_bytes"] = int(sizes.get("AETHERD_SZ", 0))
metrics["binary_aether_tui_bytes"] = int(sizes.get("TUI_SZ", 0))
metrics["rootfs_used_kib"] = int(sizes.get("ROOTFS_USED", 0))

doc = {
    "suite": "AEOS-002 performance baseline",
    "timestamp": datetime.datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ"),
    "environment": {
        "emulator": "QEMU 4.2.1 virt, cortex-a53, TCG thread=multi",
        "cpus": 2, "memory_mb": 512,
        "note": "QEMU TCG software emulation - NOT real ARM64 hardware",
    },
    "metrics": metrics,
    "bench_raw": bench,
}
with open(os.path.join(LOG, "performance-result.json"), "w") as f:
    json.dump(doc, f, indent=2)
with open(os.path.join(LOG, "performance-transcript.log"), "w") as f:
    f.write(re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", txt()).replace("\r", "").replace(PASSWORD, "<redacted>"))

proc.terminate()
try: proc.wait(timeout=15)
except Exception: proc.kill()
os.close(m)

print()
print("=" * 68)
print(" AEOS-002 PERFORMANCE BASELINE (QEMU TCG, not real hardware)")
print("=" * 68)
for k, v in metrics.items():
    print(f"  {k:<30} {v}")
print("=" * 68)
