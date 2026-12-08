#!/usr/bin/env python3
"""
AEOS-001 regression suite, re-run against the AEOS-002 image.

The AEOS-001 harness logged in with no password because the console was a
login-less root shell. AEOS-002 requires authentication, so this suite
authenticates first using the project credential file (never printed) and then
runs the original six checks unchanged:

  1. Boot / OS identity
  2. ARM64 architecture
  3. Shell functionality
  4. VirtIO network + DHCP + connectivity
  5. Virtual disk read/write
  6. Reboot
"""
import os, pty, re, select, subprocess, sys, time, json, datetime

PROJ = "/mnt/e/OS/aether-edgeOS"
IMG = os.path.join(PROJ, "output", "images")
LOG = os.path.join(PROJ, "logs", "aeos-002")
CHECKS = os.path.join(LOG, "regression-checks")
os.makedirs(CHECKS, exist_ok=True)
for f in os.listdir(CHECKS):
    if f.endswith(".txt"):
        os.remove(os.path.join(CHECKS, f))

PASSWORD = open(os.path.join(PROJ, ".credentials", "root-password.txt")).read().strip()
DATA = os.path.join(IMG, "aether-data.img")
subprocess.run(["rm", "-f", DATA])
subprocess.run(["qemu-img", "create", "-f", "raw", DATA, "64M"],
               stdout=subprocess.DEVNULL)

# root disk declared LAST -> /dev/vda (virtio-mmio probes in reverse order)
CMD = [
    "qemu-system-aarch64", "-M", "virt", "-cpu", "cortex-a53",
    "-accel", "tcg,thread=multi", "-smp", "2", "-m", "512M",
    "-name", "Aether-EdgeOS AEOS-002 regression",
    "-kernel", os.path.join(IMG, "Image"),
    "-append", "root=/dev/vda rootwait rw console=ttyAMA0,115200 "
               "earlycon=pl011,0x9000000 loglevel=7",
    "-drive", f"file={DATA},if=none,format=raw,id=hd1",
    "-device", "virtio-blk-device,drive=hd1",
    "-netdev", "user,id=net0", "-device", "virtio-net-device,netdev=net0",
    "-device", "virtio-rng-device",
    "-drive", f"file={os.path.join(IMG,'rootfs.ext4')},if=none,format=raw,id=hd0",
    "-device", "virtio-blk-device,drive=hd0",
    "-nographic",
]

m, s = pty.openpty()
proc = subprocess.Popen(CMD, stdin=s, stdout=s, stderr=subprocess.STDOUT, close_fds=True)
os.close(s)
buf = bytearray()


def pump(t=0.2):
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
        pump(0.2)
        if rx.search(txt()):
            return True
    return False


def type_slow(strg, delay=0.15):
    for ch in strg:
        os.write(m, ch.encode())
        time.sleep(delay)
        pump(0.02)


def authenticate():
    if not wait_for(r"aether-edgeos login:", 240):
        return False
    time.sleep(0.6)
    type_slow("root")
    os.write(m, b"\r")
    start = len(buf)
    end = time.time() + 20
    while time.time() < end:
        pump(0.2)
        if re.search(r"Password:", bytes(buf[start:]).decode("utf-8", "replace")):
            break
    else:
        return False
    time.sleep(1.2); pump(0.3)
    type_slow(PASSWORD, delay=0.2)
    time.sleep(0.5)
    os.write(m, b"\r")
    return wait_for(r"(?m)^\s*#\s*$", 25)


def run_block(name, cmd, timeout=90):
    """Run a command and capture its real output via printf sentinels."""
    mark = len(buf)
    os.write(m, f"printf '\\n@@BEGIN-{name}@@\\n'\r".encode()); time.sleep(0.5)
    os.write(m, cmd.encode() + b"\r"); time.sleep(0.5)
    os.write(m, f"printf '\\n@@END-{name}@@\\n'\r".encode())
    wait_for(rf"@@END-{name}@@", timeout)
    time.sleep(0.6); pump(0.3)
    seg = bytes(buf[mark:]).decode("utf-8", "replace")
    bt, et = f"@@BEGIN-{name}@@", f"@@END-{name}@@"
    lines = seg.splitlines()
    begin = end = None
    for i, ln in enumerate(lines):
        if begin is None and ln.strip().strip("'\" ") == bt:
            begin = i
        if ln.strip().strip("'\" ") == et:
            end = i
    body = lines[(begin + 1):(end if end is not None else len(lines))] if begin is not None else []
    out = [l.rstrip() for l in body if l.strip() and not l.strip().startswith("printf '")]
    res = "\n".join(out) + "\n"
    with open(os.path.join(CHECKS, f"{name}.txt"), "w") as f:
        f.write(res)
    print(f">>> [{name}] {len(out)} lines", flush=True)
    return res


print(">>> booting AEOS-002 image...", flush=True)
if not authenticate():
    print("!!! could not authenticate", flush=True)
    print(txt()[-1500:], flush=True)
    proc.terminate(); proc.wait(); os.close(m)
    sys.exit(1)
print(">>> authenticated", flush=True)

run_block("01boot", 'cat /etc/aether-release; echo "UPTIME=$(cut -d. -f1 /proc/uptime)"; cat /proc/cmdline')
run_block("02arch", 'echo "uname_m=$(uname -m)"; uname -a; grep -m1 "CPU implementer" /proc/cpuinfo; grep -m1 "CPU architecture" /proc/cpuinfo')
run_block("03shell", 'echo "shell=$0"; echo "arith_test=$((6*7))"; echo "pipe_test=$(echo hello | tr a-z A-Z)"; for i in 1 2 3; do printf "iter%s " "$i"; done; echo')
run_block("04net", 'echo "== driver =="; readlink /sys/class/net/eth0/device/driver | sed "s|.*/||"; '
                    'ethtool -i eth0 2>/dev/null | head -2; echo "== link =="; ifconfig eth0 2>/dev/null | head -5; '
                    'echo "== route =="; ip route; echo "== ping =="; ping -c 2 -W 3 10.0.2.2', 120)
run_block("05disk", 'cat /proc/partitions; echo "---mount---"; mount | grep " / "; echo "---df---"; df -h /; '
                    'echo "---vdb test---"; mkfs.ext4 -q -F /dev/vdb >/dev/null 2>&1; mkdir -p /mnt/data; '
                    'mount -t ext4 /dev/vdb /mnt/data; echo AEOS-DISK-TEST-OK > /mnt/data/probe.txt; '
                    'cat /mnt/data/probe.txt; umount /mnt/data', 120)
run_block("06dmesg", 'dmesg | grep -iE "virtio_blk|virtio_net" | head -6')

# reboot
print(">>> rebooting...", flush=True)
boot_before = len(re.findall(r"aether-edgeos login:", txt()))
os.write(m, b"reboot\r")
deadline = time.time() + 240
rebooted = False
while time.time() < deadline:
    pump(0.3)
    if len(re.findall(r"aether-edgeos login:", txt())) > boot_before:
        rebooted = True
        break
if rebooted:
    print(">>> rebooted; authenticating again", flush=True)
    time.sleep(3)
    if authenticate():
        run_block("07reboot", 'echo "reboot_test_done"; echo "uptime_after=$(cut -d. -f1 /proc/uptime)s"; '
                              'echo "boot_id=$(cat /proc/sys/kernel/random/boot_id)"; uname -r')
    else:
        open(os.path.join(CHECKS, "07reboot.txt"), "w").write("")

time.sleep(1)
redacted = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", txt()).replace("\r", "").replace(PASSWORD, "<redacted>")
with open(os.path.join(LOG, "regression-transcript.log"), "w") as f:
    f.write(redacted)
proc.terminate()
try:
    proc.wait(timeout=15)
except Exception:
    proc.kill()
os.close(m)

# ---- evaluate ----
checks = [
    ("1. Boot",              "01boot.txt",  r'PRETTY_NAME="Aether-EdgeOS AEOS-002"'),
    ("2. ARM64 architecture", "02arch.txt",  r'uname_m=aarch64'),
    ("3. Shell",              "03shell.txt", r'arith_test=42'),
    ("4. VirtIO network",     "04net.txt",   r'virtio_net'),
    ("5. Virtual disk",       "05disk.txt",  r'AEOS-DISK-TEST-OK'),
    ("6. Reboot",             "07reboot.txt", r'reboot_test_done'),
]
print()
print("=" * 66)
print(" AEOS-001 REGRESSION (on AEOS-002 image)")
print("=" * 66)
results = {}
npass = 0
for name, fn, pat in checks:
    p = os.path.join(CHECKS, fn)
    content = open(p).read() if os.path.exists(p) else ""
    ok = bool(re.search(pat, content))
    if name == "4. VirtIO network":
        ok = ok and bool(re.search(r"bytes from|0% packet loss", content))
    results[name] = "PASS" if ok else "FAIL"
    if ok:
        npass += 1
    line = next((l for l in content.splitlines() if re.search(pat, l)), "")[:60]
    print(f"  {name:<24} {results[name]:<5} {line}")
overall = "PASS" if npass == len(checks) else "FAIL"
print("-" * 66)
print(f" OVERALL: {overall} ({npass}/{len(checks)})")
print("=" * 66)

with open(os.path.join(LOG, "regression-result.json"), "w") as f:
    json.dump({"suite": "AEOS-001 regression on AEOS-002",
               "timestamp": datetime.datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ"),
               "overall": overall, "checks": results}, f, indent=2)
sys.exit(0 if npass == len(checks) else 1)
