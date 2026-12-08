# INSTALL

How to boot Aether-EdgeOS `0.1.0` on a QEMU AArch64 `virt` machine, verify what
you downloaded, and diagnose common failures.

> **Verification status:** this release has only been verified under QEMU ARM64
> TCG software emulation. Physical ARM64 hardware acceptance has not been
> completed, and it does not represent that real SoC networking, storage,
> interrupt handling or hardware compatibility has been verified.
>
> Every install and boot step in this document targets the QEMU ARM64 TCG
> reference platform. Nothing here has been executed on physical ARM64 silicon.

---

## 1. Requirements

| Requirement | Version |
|---|---|
| QEMU | 4.2 or newer, built with AArch64 support |
| Host OS | any Linux, macOS, or Windows with WSL2 |
| Disk space | ~150 MB per edition (extracted) |
| RAM | 1 GB for Edge, 2 GB recommended for Robotics |

Check QEMU supports AArch64:

```bash
qemu-system-aarch64 --version
```

If the binary is missing, install your distribution's `qemu-system-arm` package
(Debian/Ubuntu: `qemu-system-arm`; Fedora: `qemu-system-aarch64`).

---

## 2. Verify the download

**Do this before booting anything.**

```bash
cd release/0.1.0-rc2
sha256sum -c SHA256SUMS
```

Expected: every line reports `OK`. If any line reports `FAILED`, the file is
corrupt or was modified — discard it and download again. Do not boot an image
that fails verification.

To check a single image against the frozen manifest:

```bash
sha256sum images/edge/Image
# compare with the value in RELEASE-MANIFEST.md
```

The authoritative values are in `RELEASE-MANIFEST.md` and `SHA256SUMS`.

---

## 3. Boot the Edge edition

```bash
cp images/edge/rootfs.ext2 /tmp/edge-test.ext2    # keep the original pristine

qemu-system-aarch64 \
  -M virt \
  -cpu cortex-a53 \
  -accel tcg,thread=multi \
  -smp 2 \
  -m 1024M \
  -kernel images/edge/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=4" \
  -netdev user,id=net0 \
  -device virtio-net-device,netdev=net0 \
  -device virtio-rng-device \
  -drive file=/tmp/edge-test.ext2,if=none,format=raw,id=hd0 \
  -device virtio-blk-device,drive=hd0 \
  -nographic
```

You should reach a login prompt in roughly 5–15 seconds (TCG is slow; on real
silicon it is much faster, but that is not measured here).

Log in as **`root`**.

Exit QEMU with **`Ctrl-A`**, then **`X`**.

### Why each flag matters

| Flag | Reason |
|---|---|
| `-accel tcg,thread=multi` | TCG is required — there is no KVM for AArch64 on an x86 host |
| `-cpu cortex-a53` | The CPU model the images were built and tested against |
| `image/edge/Image` | Raw kernel binary, not an EFI stub requiring firmware |
| `console=ttyAMA0,115200` | The PL011 UART is the only console on `virt` without a display |
| `virtio-blk-device` | **must** be the MMIO variant, not `virtio-blk-pci` |
| `virtio-net-device` | **must** be the MMIO variant, not `virtio-net-pci` |
| disk declared **last** | virtio-MMIO devices probe in reverse order; the root disk must be last or the kernel will not find it |

---

## 4. Boot the Robotics edition

Same command, but change three things:

```bash
cp images/robotics/rootfs.ext2 /tmp/robotics-test.ext2

qemu-system-aarch64 \
  -M virt -cpu cortex-a53 -accel tcg,thread=multi \
  -smp 2 -m 2048M \
  -kernel images/robotics/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=4" \
  -netdev user,id=net0 -device virtio-net-device,netdev=net0 \
  -device virtio-rng-device \
  -drive file=/tmp/robotics-test.ext2,if=none,format=raw,id=hd0 \
  -device virtio-blk-device,drive=hd0 \
  -nographic
```

Differences: `images/robotics/Image`, the Robotics rootfs, and `-m 2048M`.

---

## 5. Confirm you booted the right edition

### Edge — confirm it has NO robotics stack

```bash
uname -m                      # aarch64
ls /opt/ros                   # No such file or directory  <- expected
id ros                        # no such user               <- expected
ls /usr/lib | grep -i fastdds # nothing                    <- expected
```

All three "negative" results are the correct outcome for Edge.

### Robotics — confirm the ROS stack is present

```bash
uname -m                              # aarch64
id ros                                # uid=1000(ros) gid=1000(ros)
ros-runtime status                    # shows ROS_PREFIX present
ros-runtime limits                    # cpu.max / memory.max / pids.max
ros-runtime run 'id -u'               # 1000  (runs as the unprivileged user)
```

A quick end-to-end messaging check:

```bash
cat > /tmp/pubsub.sh <<'EOF'
#!/bin/sh
B=/opt/ros/lyrical/bin
$B/aether_listener > /tmp/l.log 2>&1 &
LP=$!
sleep 6
AETHER_MSG_COUNT=5 $B/aether_talker > /tmp/t.log 2>&1
sleep 3
kill $LP 2>/dev/null
echo "TX=$(grep -c '^AETHER_TX ' /tmp/t.log) RX=$(grep -c '^AETHER_RX ' /tmp/l.log)"
EOF
chmod +x /tmp/pubsub.sh

ros-runtime script /tmp/pubsub.sh
```

Expected: `TX=5 RX=5`.

> Note the script contains **no** `export` statements. The environment is
> supplied by `ros-runtime`, which is what makes the test meaningful.

---

## 6. Aether Core and the TUI

```bash
pgrep -a aetherd          # /usr/sbin/aetherd is running
ls -ld /run/aether        # drwxrwx--- root:ros   (Robotics)
                          # drwxrwx--- root:root  (Edge)
aether-tui                # launch the terminal UI
```

`/run/aether` is not world-accessible. That is intentional:

```bash
su -s /bin/sh nobody -c 'ls /run/aether'      # Permission denied  <- expected
```

---

## 7. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `failed to find romfile "efi-virtio.rom"` | Used `virtio-net-pci` on a machine with no PCI firmware | Use `virtio-net-device` (MMIO) |
| `VFS: Unable to mount root fs on /dev/vda` | Root disk not the last virtio-MMIO device, or wrong rootfs | Declare the disk last; verify you used `rootfs.ext2` |
| `-nographic` and `-serial` conflict | Both specify where the console goes | Use `-nographic` alone, or `-display none -serial ...`, not both |
| Boot hangs at "Waiting for root device" | `root=` does not match the attached disk | Check the `root=` argument and the drive ordering |
| `librclcpp.so: cannot open shared object file` | A script started outside `ros-runtime`, or via a nested shell | Run ROS programs with `ros-runtime run` or `ros-runtime script` |
| `ros-runtime: no such script` | Wrong path passed to `ros-runtime script` | Use an absolute path |
| Garbled serial output when pasting long commands | The UART echoes and mangles very long inline lines | Write the script to a file first (`cat > /tmp/x.sh <<'EOF' ... EOF`) then run it |
| `sh: arithmetic: out of range` | BusyBox `sh` cannot handle nanosecond epoch values | Use `date +%s` (seconds), not `%N` |
| QEMU exits immediately | No `-nographic`/`-display none` | Add `-nographic` |
| Everything is extremely slow | TCG is emulating ARM64 on a different host CPU | Expected — this is software emulation, not hardware |

---

## 8. What this install procedure does NOT verify

Booting under QEMU proves: the kernel boots, userspace starts, Aether Core runs,
and (for Robotics) ROS nodes can communicate.

It does **not** prove: real SoC drivers, real network/storage/GPIO hardware,
thermal behaviour, power management, boot time on real silicon, or long-term
stability. See [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md).

---

## 9. Next steps

- [BUILDING.md](BUILDING.md) — build the images from source
- [ARCHITECTURE.md](ARCHITECTURE.md) — how the system is put together
- [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md) — every open limitation
