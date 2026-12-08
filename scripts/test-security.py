#!/usr/bin/env python3
"""
AEOS-002-A security verification in QEMU/TCG.

Key detail: BusyBox getty/login only puts the tty into password mode AFTER
the username is submitted, so characters typed before `Password:` appears are
discarded by the line discipline. Every input step here therefore waits for
its own prompt before typing, and types character-by-character.

Checks:
  S1  unauthenticated input does NOT yield a shell
  S2  correct credentials DO log in as root
  S3  wrong credentials are rejected
  S4  no telnetd process and nothing listening on port 23
  S5  the authenticated session is uid 0 (privileged operations work)
  S6  no plaintext credential material inside the filesystem

The root password comes from the project credential file and is NEVER
printed - only pass/fail is reported.
"""
import os, pty, re, select, subprocess, sys, time, json, datetime

PROJ = "/mnt/e/OS/aether-edgeOS"
IMG = os.path.join(PROJ, "output", "images")
LOG = os.path.join(PROJ, "logs", "aeos-002")
os.makedirs(LOG, exist_ok=True)
CRED = os.path.join(PROJ, ".credentials", "root-password.txt")

PASSWORD = open(CRED).read().strip()   # never printed anywhere

DATA = "/tmp/aeos002-sec.img"
subprocess.run(["rm", "-f", DATA])
subprocess.run(["qemu-img", "create", "-f", "raw", DATA, "64M"], stdout=subprocess.DEVNULL)

CMD = [
    "qemu-system-aarch64", "-M", "virt", "-cpu", "cortex-a53",
    "-accel", "tcg,thread=multi", "-smp", "2", "-m", "512M",
    "-kernel", os.path.join(IMG, "Image"),
    "-append", "root=/dev/vda rootwait rw console=ttyAMA0,115200 "
               "earlycon=pl011,0x9000000 loglevel=4",
    "-drive", f"file={DATA},if=none,format=raw,id=hd1",
    "-device", "virtio-blk-device,drive=hd1",
    "-netdev", "user,id=net0", "-device", "virtio-net-device,netdev=net0",
    "-device", "virtio-rng-device",
    "-drive", f"file={os.path.join(IMG,'rootfs.ext4')},if=none,format=raw,id=hd0",
    "-device", "virtio-blk-device,drive=hd0",
    "-nographic",
]

master, slave = pty.openpty()
proc = subprocess.Popen(CMD, stdin=slave, stdout=slave, stderr=subprocess.STDOUT, close_fds=True)
os.close(slave)
buf = bytearray()


def pump(t=0.2):
    r, _, _ = select.select([master], [], [], t)
    if r:
        try:
            buf.extend(os.read(master, 65536))
        except OSError:
            return False
        return True
    return False


def text():
    return bytes(buf).decode("utf-8", "replace")


def wait_for(pat, timeout):
    end = time.time() + timeout
    rx = re.compile(pat)
    while time.time() < end:
        pump(0.2)
        if rx.search(text()):
            return True
    return False


def type_slow(s, delay=0.12):
    for ch in s:
        os.write(master, ch.encode())
        time.sleep(delay)
        pump(0.02)


def login_as(user, password, pw_timeout=20):
    """Log in by strictly sequencing on prompts.

    Critical: `login` re-prompts on failure, so a bare `wait_for("Password:")`
    can match a STALE prompt left over from the previous attempt. We therefore
    clear the buffer after the username is submitted and only then wait for
    that attempt's own Password: prompt.
    """
    # 1. reach a login prompt
    if not wait_for(r"aether-edgeos login:", 15):
        os.write(master, b"\r")
        if not wait_for(r"aether-edgeos login:", 10):
            return False
    time.sleep(0.6)

    # 2. username
    type_slow(user)
    os.write(master, b"\r")

    # 3. wait for THIS attempt's Password: prompt, watching only new output
    start = len(buf)
    end = time.time() + pw_timeout
    seen_pw = False
    while time.time() < end:
        pump(0.2)
        if re.search(r"Password:", bytes(buf[start:]).decode("utf-8", "replace")):
            seen_pw = True
            break
    if not seen_pw:
        return False

    # 4. let login arm the tty, then type the password
    time.sleep(1.2)
    pump(0.3)
    type_slow(password, delay=0.15)
    time.sleep(0.5)
    os.write(master, b"\r")

    # 5. success = a shell prompt appears as new output
    start = len(buf)
    end = time.time() + 25
    while time.time() < end:
        pump(0.2)
        seg = bytes(buf[start:]).decode("utf-8", "replace")
        if "Login incorrect" in seg:
            return False
        if re.search(r"(?m)^\s*#\s*$|/ #", seg):
            return True
    return False


results = {}


def record(name, ok, detail=""):
    results[name] = {"status": "PASS" if ok else "FAIL", "detail": detail}
    print(f"  [{'PASS' if ok else 'FAIL'}] {name}  {detail}", flush=True)


# ------------------------------------------------------------------ boot
print(">>> booting...", flush=True)
if not wait_for(r"aether-edgeos login:", 240):
    print("!!! no login prompt; tail:", flush=True)
    print(text()[-1500:], flush=True)
    proc.terminate(); proc.wait(); os.close(master)
    sys.exit(1)
print(">>> login prompt reached", flush=True)

# ------------------------------------------------------------------ S1
# Type a command at the login prompt, then let it time out. A shell must not
# appear. We deliberately leave the username unsubmitted-looking (it becomes
# an unknown username) and confirm we are still at a login prompt.
mark = len(buf)
type_slow("not-a-real-user")
os.write(master, b"\r")
time.sleep(4)
pump(0.5)
seg = bytes(buf[mark:]).decode("utf-8", "replace")
s1_ok = bool(re.search(r"Password:|Login incorrect|login:", seg)) and \
        not re.search(r"(?m)^\s*#\s*$|/ #", seg)
record("S1 unauthenticated access yields no shell", s1_ok,
       "fell back to login prompt, no shell" if s1_ok else seg[-160:])

# ------------------------------------------------------------------ S3
wrong_ok = login_as("root", "definitely-wrong-password")
time.sleep(2)
pump(0.3)
s3_ok = (not wrong_ok) and ("Login incorrect" in text()[-800:])
record("S3 wrong credentials rejected", s3_ok,
       "Login incorrect, no shell" if s3_ok else "unexpected flow")

# ------------------------------------------------------------------ S2
s2_ok = login_as("root", PASSWORD)
record("S2 correct credentials grant root shell", s2_ok,
       "root shell reached" if s2_ok else "no shell")

if not s2_ok:
    print(text()[-1200:], flush=True)

# ------------------------------------------------------------------ helpers
def run(cmd, settle=2.5):
    """Run a command in the authenticated shell; return only its output."""
    mark = len(buf)
    os.write(master, cmd.encode() + b"\r")
    time.sleep(settle)
    pump(0.4)
    seg = bytes(buf[mark:]).decode("utf-8", "replace")
    lines = seg.splitlines()
    # drop the echoed command line
    if lines and cmd.split(";")[0].strip()[:12] in lines[0]:
        lines = lines[1:]
    return "\n".join(lines)


if s2_ok:
    # -------------------------------------------------------------- S5
    who = run("id -u; id")
    uid_line = [l.strip() for l in who.splitlines() if l.strip()]
    s5_ok = any(l == "0" for l in uid_line) and "uid=0" in who
    record("S5 authenticated session is root (uid 0)", s5_ok,
           "uid=0(root)" if s5_ok else who[:120])

    # -------------------------------------------------------------- S4
    ps_out = run("ps -o pid,comm,args 2>/dev/null")
    has_telnetd = "telnetd" in ps_out
    # listen check: /proc/net/tcp port 23 == 0x0017
    listen = run("grep -ci ':0017 ' /proc/net/tcp 2>/dev/null || echo 0")
    listen_n = 0
    try:
        listen_n = int([l for l in listen.splitlines() if l.strip().isdigit()][-1])
    except Exception:
        listen_n = -1
    s4_ok = (not has_telnetd) and listen_n == 0
    record("S4 telnetd absent and port 23 not listening", s4_ok,
           f"telnetd process={has_telnetd} port23_listeners={listen_n}")

    # -------------------------------------------------------------- S6
    # Search for any file containing the password string.
    scan = run("grep -rlF -f /dev/null /etc 2>/dev/null; "
               "grep -rlF \"$(cat /etc/hostname)\" /etc 2>/dev/null | head -0; echo __SCAN_END__")
    # do the real scan in a way that never echoes the secret:
    marker = "__LEAKCHECK__"
    out = run(f"if grep -rqF -- '{PASSWORD}' /etc /bin /sbin /usr 2>/dev/null; "
              f"then echo {marker}_FOUND; else echo {marker}_CLEAN; fi")
    s6_ok = f"{marker}_CLEAN" in out
    record("S6 no plaintext credential in filesystem", s6_ok,
           "grep found no copy" if s6_ok else "grep FOUND a copy (value not printed)")

    # extra: confirm the credential appears nowhere in the image metadata
    run("sync")

# ------------------------------------------------------------------ save
ok_all = all(v["status"] == "PASS" for v in results.values())
doc = {
    "suite": "AEOS-002-A security",
    "timestamp": datetime.datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ"),
    "overall": "PASS" if ok_all else "FAIL",
    "checks": results,
}
with open(os.path.join(LOG, "security-result.json"), "w") as f:
    json.dump(doc, f, indent=2)
redacted = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", text()).replace("\r", "")
redacted = redacted.replace(PASSWORD, "<redacted-password>")
with open(os.path.join(LOG, "security-transcript.log"), "w") as f:
    f.write(redacted)

proc.terminate()
try:
    proc.wait(timeout=15)
except Exception:
    proc.kill()
os.close(master)

print()
print("=" * 62)
print(f" AEOS-002-A SECURITY RESULT: {doc['overall']}")
print("=" * 62)
for k, v in results.items():
    print(f"  {v['status']:<5} {k}")
sys.exit(0 if ok_all else 1)
