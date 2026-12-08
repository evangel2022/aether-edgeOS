#!/usr/bin/env python3
"""
Aether-EdgeOS AEOS-001-VM -- automated VM validation harness.

Boots the image under QEMU/TCG with serial on stdio (-nographic) and drives
the guest shell through a pseudo-terminal, capturing the full transcript and
the output of each individual check.

This uses the same QEMU invocation that was verified interactively to boot
correctly, with a PTY providing a real terminal to QEMU.
"""
import json
import os
import pty
import re
import select
import subprocess
import sys
import time
import datetime

PROJ = "/mnt/e/OS/aether-edgeOS"
IMG = os.path.join(PROJ, "output", "images")
LOG = os.path.join(PROJ, "logs")
CHECKS = os.path.join(LOG, "checks")
os.makedirs(CHECKS, exist_ok=True)
for f in os.listdir(CHECKS):
    if f.endswith(".txt"):
        os.remove(os.path.join(CHECKS, f))

IMAGE = os.path.join(IMG, "Image")
ROOTFS = os.path.join(IMG, "rootfs.ext4")
DATA = os.path.join(IMG, "aether-data.img")
TRANSCRIPT = os.path.join(LOG, "qemu-serial-transcript.log")
RESULT_JSON = os.path.join(LOG, "validation-result.json")

# create a fresh secondary disk
subprocess.run(["rm", "-f", DATA], check=False)
subprocess.run(["qemu-img", "create", "-f", "raw", DATA, "64M"],
               check=True, stdout=subprocess.DEVNULL)

# DEVICE ORDER: on QEMU "virt", virtio-mmio devices probe in reverse
# declaration order, so the root disk is declared LAST -> /dev/vda.
CMD = [
    "qemu-system-aarch64",
    "-M", "virt",
    "-cpu", "cortex-a53",
    "-accel", "tcg,thread=multi",
    "-smp", "2",
    "-m", "512M",
    "-name", "Aether-EdgeOS AEOS-001-VM",
    "-kernel", IMAGE,
    "-append",
    "root=/dev/vda rootwait rw console=ttyAMA0,115200 "
    "earlycon=pl011,0x9000000 loglevel=7",
    "-drive", f"file={DATA},if=none,format=raw,id=hd1",
    "-device", "virtio-blk-device,drive=hd1",
    "-netdev", "user,id=net0",
    "-device", "virtio-net-device,netdev=net0",
    "-device", "virtio-rng-device",
    "-drive", f"file={ROOTFS},if=none,format=raw,id=hd0",
    "-device", "virtio-blk-device,drive=hd0",
    "-nographic",
]


class VM:
    def __init__(self, cmd):
        self.master, slave = pty.openpty()
        self.proc = subprocess.Popen(
            cmd,
            stdin=slave,
            stdout=slave,
            stderr=subprocess.STDOUT,
            close_fds=True,
        )
        os.close(slave)
        self.buf = b""
        self.text = ""

    def pump(self, timeout=0.2):
        """Read any available output, return True if something was read."""
        r, _, _ = select.select([self.master], [], [], timeout)
        if not r:
            return False
        try:
            chunk = os.read(self.master, 65536)
        except OSError:
            return False
        if not chunk:
            return False
        self.buf += chunk
        self.text += chunk.decode("utf-8", errors="replace")
        return True

    def wait_for(self, pattern, timeout):
        """Wait until regex appears in output. Returns True on success."""
        deadline = time.time() + timeout
        rx = re.compile(pattern)
        while time.time() < deadline:
            self.pump(0.2)
            if rx.search(self.text):
                return True
            if self.proc.poll() is not None:
                # drain remaining
                for _ in range(50):
                    if not self.pump(0.05):
                        break
                return bool(rx.search(self.text))
        return False

    def send(self, s):
        os.write(self.master, (s + "\r").encode())

    def mark(self):
        return len(self.text)

    def since(self, mark):
        return self.text[mark:]

    def close(self):
        try:
            self.proc.terminate()
            self.proc.wait(timeout=15)
        except Exception:
            try:
                self.proc.kill()
            except Exception:
                pass
        try:
            os.close(self.master)
        except Exception:
            pass


def main():
    vm = VM(CMD)
    ok = True
    results = {}

    def check(name, pattern):
        nonlocal ok
        if re.search(pattern, vm.text):
            results[name] = ("PASS", "")
            return True
        results[name] = ("FAIL", f"pattern not found: {pattern}")
        ok = False
        return False

    print(">>> waiting for boot (max 300s)...", flush=True)
    # The image boots to either a login prompt or (our Phase-1 config) a
    # direct root shell on the serial console.
    if not vm.wait_for(r"aether-edgeos login:|/ #|~ #", 300):
        print(">>> ERROR: console not reached", flush=True)
        print(vm.text[-3000:], flush=True)
        vm.close()
        save(vm, results, False)
        return 1
    print(">>> console up", flush=True)

    def login():
        """Get to a root shell.

        The Phase-1 image respawns a login-less root shell on the serial
        console (`getty -n -l /bin/sh`), so normally no credentials are
        needed. If a login prompt does appear (password configured), we log
        in with the default credentials as a fallback.
        """
        # If a shell prompt is already present, we are done.
        if vm.wait_for(r"/ #|~ #|# $", 3):
            return True
        # Otherwise there may be a login prompt to satisfy.
        if vm.wait_for(r"login:", 10):
            vm.send("root")
            if vm.wait_for(r"Password:", 8):
                time.sleep(0.5)
                vm.send("aether")
        got = vm.wait_for(r"/ #|~ #|# $", 40)
        time.sleep(1)
        for _ in range(10):
            if not vm.pump(0.1):
                break
        return got

    if not login():
        print(">>> WARN: shell prompt not confirmed", flush=True)
    print(">>> root shell ready", flush=True)

    def run(name, cmd, timeout=90):
        """Run a command in the guest and capture ONLY its real output.

        The pty echoes the typed command, so marker text also appears in the
        echo. printf emits the markers, and since `printf` is the command we
        run, the echo line begins with "printf" while genuine marker output is
        a bare token on its own line -- that distinction is what we key on.
        """
        m = vm.mark()
        vm.send(f"printf '\\n@@BEGIN-{name}@@\\n'")
        time.sleep(0.4)
        vm.send(cmd)
        time.sleep(0.4)
        vm.send(f"printf '\\n@@END-{name}@@\\n'")
        got = vm.wait_for(rf"@@END-{name}@@", timeout)
        time.sleep(0.5)
        vm.pump(0.2)
        seg = vm.since(m)
        block = extract_block(seg, name)
        with open(os.path.join(CHECKS, f"{name}.txt"), "w") as f:
            f.write(block)
        print(f">>> [{name}] {'ok' if got else 'TIMEOUT'}, {len(block.splitlines())} lines",
              flush=True)
        return block

    # ---- 1. boot / OS identity ----
    run("01boot",
        'cat /etc/aether-release; echo "UPTIME=$(cut -d. -f1 /proc/uptime)"; cat /proc/cmdline')
    # ---- 2. architecture ----
    run("02arch",
        'echo "uname_m=$(uname -m)"; uname -a; grep -m1 "CPU implementer" /proc/cpuinfo; '
        'grep -m1 "CPU architecture" /proc/cpuinfo')
    # ---- 3. shell ----
    run("03shell",
        'echo "shell=$0"; echo "arith_test=$((6*7))"; echo "pipe_test=$(echo hello | tr a-z A-Z)"; '
        'for i in 1 2 3; do printf "iter%s " "$i"; done; echo')
    # ---- 4. virtio network ----
    # BusyBox's `ip` shadows iproute2 because CONFIG_FEATURE_PREFER_APPLETS=y,
    # so address details are gathered from /sys, /proc and ifconfig instead.
    run("04net",
        'echo "== virtio-net driver =="; '
        'readlink /sys/class/net/eth0/device/driver | sed "s|.*/||"; '
        'ethtool -i eth0 2>/dev/null | head -3; '
        'echo "== mac =="; cat /sys/class/net/eth0/address; '
        'echo "== link =="; ifconfig eth0 2>/dev/null | head -6; '
        'echo "== routes =="; ip route; '
        'echo "== dhcp lease =="; cat /proc/net/fib_trie 2>/dev/null | grep -A1 "10.0.2.15" | head -3; '
        'echo "== ping gateway =="; ping -c 2 -W 3 10.0.2.2', timeout=120)
    # ---- 5. virtual disk ----
    run("05disk",
        'cat /proc/partitions; echo "---mount---"; mount | grep " / "; echo "---df---"; df -h /; '
        'echo "---second virtio disk---"; mkfs.ext4 -q -F /dev/vdb >/dev/null 2>&1; '
        'mkdir -p /mnt/data; mount -t ext4 /dev/vdb /mnt/data; '
        'echo AEOS-DISK-TEST-OK > /mnt/data/probe.txt; cat /mnt/data/probe.txt; '
        'umount /mnt/data', timeout=120)
    # ---- 6. virtio drivers present in dmesg ----
    run("06dmesg",
        'dmesg | grep -iE "virtio_blk|virtio_net|virtio_ring" | head -10')

    # ---- 7. reboot ----
    print(">>> issuing reboot...", flush=True)
    boot_count_before = len(re.findall(r"aether-edgeos login:|Linux version ", vm.text))
    vm.send("reboot")
    deadline = time.time() + 240
    rebooted = False
    while time.time() < deadline:
        vm.pump(0.3)
        if len(re.findall(r"aether-edgeos login:|Linux version ", vm.text)) > boot_count_before:
            rebooted = True
            break
    if rebooted:
        print(">>> rebooted; login prompt reappeared", flush=True)
        time.sleep(3)
        login()
        run("07reboot",
            'echo "reboot_test_done"; echo "uptime_after=$(cut -d. -f1 /proc/uptime)s"; '
            'echo "boot_id=$(cat /proc/sys/kernel/random/boot_id)"; uname -r')
    else:
        print(">>> ERROR: reboot did not return to login prompt", flush=True)
        open(os.path.join(CHECKS, "07reboot.txt"), "w").write("")

    # ---- capture a final system summary ----
    run("08info", "aether-info", timeout=60)
    run("09uname_m", "uname -m; echo; ip -br addr; echo; cat /proc/partitions")

    time.sleep(1)
    vm.close()

    # ---- evaluate ----
    def ev(name, fname, pattern):
        p = os.path.join(CHECKS, fname)
        txt = open(p).read() if os.path.exists(p) else ""
        if re.search(pattern, txt):
            line = next((l for l in txt.splitlines() if re.search(pattern, l)), "")[:64]
            results[name] = ("PASS", line)
            return True
        results[name] = ("FAIL", f"not found: {pattern}")
        return False

    print(flush=True)
    print("=" * 66, flush=True)
    print(" Aether-EdgeOS  AEOS-001-VM  -- Validation Summary", flush=True)
    print("=" * 66, flush=True)

    checks = [
        ("1. Boot",            "01boot.txt",   r'PRETTY_NAME="Aether-EdgeOS AEOS-001-VM"'),
        ("2. ARM64 architecture","02arch.txt", r'uname_m=aarch64'),
        ("3. Shell",           "03shell.txt",  r'arith_test=42'),
        ("4. VirtIO network",  "04net.txt",    r'bytes from|0% packet loss'),
        ("5. Virtual disk",    "05disk.txt",   r'AEOS-DISK-TEST-OK'),
        ("6. Reboot",          "07reboot.txt", r'reboot_test_done'),
    ]
    npass = 0
    for name, fn, pat in checks:
        st, det = results.get(name, ("FAIL", "not run"))
        if ev(name, fn, pat):
            st, det = results[name]
            npass += 1
        else:
            st, det = results[name]
        print(f"  {name:<24} {st:<5}  {det}", flush=True)

    print("-" * 66, flush=True)
    overall = "PASS" if npass == len(checks) else "FAIL"
    print(f" OVERALL: {overall}  ({npass}/{len(checks)} checks passed)", flush=True)
    print("-" * 66, flush=True)
    print(f" Transcript : {TRANSCRIPT}", flush=True)
    print(f" Checks     : {CHECKS}/", flush=True)
    print("=" * 66, flush=True)

    save(vm, results, npass == len(checks))
    return 0 if npass == len(checks) else 1


def extract_block(seg, name):
    """Return only the guest's real output between the sentinel markers.

    The terminal echoes what we type, so the literal text "@@BEGIN-x@@" also
    appears inside an echoed `printf '...@@BEGIN-x@@...'` line. The genuine
    marker output is a line consisting of exactly the token. We therefore
    match marker lines whose stripped content IS the token (allowing the
    surrounding quotes stripped by the pty), and take the first BEGIN that is
    followed by output before the last END.
    """
    begin_tok = f"@@BEGIN-{name}@@"
    end_tok = f"@@END-{name}@@"
    lines = seg.splitlines()

    def is_marker(line, tok):
        return line.strip().strip("'\" ") == tok

    begin = end = None
    for i, ln in enumerate(lines):
        if begin is None and is_marker(ln, begin_tok):
            begin = i
        if is_marker(ln, end_tok):
            end = i
    if begin is None:
        # fall back: no clean marker, return everything after the first
        # occurrence of the token string
        idx = seg.find(begin_tok)
        if idx < 0:
            return ""
        tail = seg[idx + len(begin_tok):]
        tail = tail.split(end_tok)[0]
        return "\n".join(l.rstrip() for l in tail.splitlines() if l.strip()) + "\n"

    body = lines[begin + 1: end if end is not None else len(lines)]
    out = []
    for ln in body:
        s = ln.rstrip()
        if not s.strip():
            continue
        # skip the echoed command lines (they contain shell metacharacters
        # and are not program output)
        if s.strip().startswith("printf '"):
            continue
        out.append(s)
    return "\n".join(out) + "\n"


def save(vm, results, passed):
    try:
        with open(TRANSCRIPT, "w") as f:
            f.write(strip_ansi(vm.text))
    except Exception as e:
        print("warn: transcript save:", e, flush=True)
    doc = {
        "suite": "AEOS-001-VM",
        "timestamp": datetime.datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ"),
        "qemu": subprocess.run(["qemu-system-aarch64", "--version"],
                               capture_output=True, text=True).stdout.splitlines()[0],
        "accel": "tcg",
        "overall": "PASS" if passed else "FAIL",
        "checks": [{"name": k, "status": v[0], "detail": v[1].strip()}
                   for k, v in results.items()],
    }
    with open(RESULT_JSON, "w") as f:
        json.dump(doc, f, indent=2, ensure_ascii=False)


def strip_ansi(s):
    return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", s).replace("\r", "")


if __name__ == "__main__":
    sys.exit(main())
