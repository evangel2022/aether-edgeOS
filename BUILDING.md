# BUILDING

How to build Aether-EdgeOS `0.1.0` from source, reproducibly, on a Linux host.

> **Verification status:** the images produced by this procedure have only been
> verified under QEMU ARM64 TCG software emulation. Physical ARM64 hardware
> acceptance has not been completed.

---

## 1. What you will build

| Edition | defconfig |
|---|---|
| Edge | `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` |
| Robotics | `external/configs/aether_edgeos_qemu_aarch64_virt_robotics_defconfig` |

Both produce an AArch64 kernel (`Image`), an ext2 rootfs and a tar rootfs.

---

## 2. Host requirements

| Requirement | Value |
|---|---|
| Host OS | Linux x86_64 (WSL2 works; native ext4 strongly recommended) |
| Disk | ≥ 25 GB free |
| RAM | ≥ 8 GB |
| Tools | `make`, `gcc`, `g++`, `git`, `bison`, `flex`, `wget`, `cpio`, `rsync`, `unzip`, `bc`, `perl` |
| Rust | 1.100.1 for the host, with `aarch64-unknown-linux-gnu` std |

Install the usual Buildroot prerequisites on Debian/Ubuntu:

```bash
sudo apt-get install -y build-essential git bison flex wget cpio rsync unzip bc \
    perl python3 libncurses-dev file
```

> **Do not build on a 9p/DrvFs mount** (e.g. `/mnt/c` or `/mnt/e` under WSL2).
> Buildroot creates thousands of files and hundreds of symlinks; on such mounts
> the build is very slow and symlinks can be recorded incorrectly. Use a native
> ext4 path such as `/root/aeos-build-ws`.

---

## 3. Pinned versions

These are the versions the release was built with. Recorded here so a rebuild
can be compared against them.

| Component | Version |
|---|---|
| Buildroot | 2026.02.3 |
| Linux kernel | 6.18.66 |
| BusyBox | 1.37.0 |
| glibc | 2.42 |
| Cross GCC | 14.3.0 |
| Binutils | 2.44 |
| Rust (host) | 1.100.1 |
| Cargo | 1.100.1 |
| ROS 2 | Lyrical Luth (51 packages) |
| Fast DDS | 3.6.3 |
| Fast CDR | 2.3.8 |
| foonathan_memory | vendor-1.4.1 |

The exact per-configuration hashes for a given release are in that release's
`BUILD-MANIFEST.txt`.

---

## 4. Repository layout

```
aether-core/                 Rust workspace: aetherd, aether-tui and crates
external/                    BR2_EXTERNAL tree
  configs/                   the two defconfigs
  board/aether-edgeos/       kernel config, busybox config, overlays, hook scripts
  package/                   Buildroot package definitions (aether-core, fastdds, ...)
linux/buildroot/             Buildroot 2026.02.3 tree
scripts/
  build.sh                   the build entry point
  root-credential.sh         build-output redaction helper
docs/                        design and release documentation
release/                     frozen release packages
```

---

## 5. Build

The build script does two things: it mirrors the project into a native ext4
workspace and then drives Buildroot with `BR2_EXTERNAL` pointing at the tree.

```bash
export AEOS_WS=/root/aeos-build-ws          # native ext4, NOT /mnt/*
export BR2_DL_DIR=/root/aeos-build/dl       # source download cache
export AETHER_CARGO_HOME=/root/.cargo
export AETHER_RUSTUP_HOME=/home/user/.rustup

# Edge (default)
bash scripts/build.sh --reconfigure

# Robotics
AEOS_DEFCONFIG=aether_edgeos_qemu_aarch64_virt_robotics_defconfig \
  AEOS_WS=/root/aeos-build-ws-robotics \
  bash scripts/build.sh --reconfigure
```

Results land in `$AEOS_WS/output/images/`:

```
Image          the kernel
rootfs.ext2    the ext2 root filesystem
rootfs.tar     the same filesystem as a tarball
rootfs.ext4    symlink to rootfs.ext2
```

A clean build takes roughly 17–20 minutes on a modern x86 host with the download
cache warm.

### Build script options

| Option | Effect |
|---|---|
| `--reconfigure` | Re-run defconfig before building (use after changing a defconfig) |
| `--rootfs-only` | Rebuild the rootfs without recompiling the kernel |

> Always go through `scripts/build.sh`. It sets up `BR2_EXTERNAL`, stages the
> Rust component, and runs the output through the redaction step. Invoking
> `make` directly in the Buildroot tree skips all three.

---

## 6. Source download cache

Buildroot fetches tarballs into `$BR2_DL_DIR`. To build offline, pre-populate it
with the archives listed in the release's `SOURCE-MANIFEST.txt`:

```
busybox-1.37.0.tar.bz2    sha256 3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4
linux-6.18.66.tar.xz      sha256 ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9
```

Lay them out as Buildroot expects (`$BR2_DL_DIR/busybox/`,
`$BR2_DL_DIR/linux/`).

---

## 7. Rebuilding the BusyBox source the release shipped

This is the procedure a recipient uses to satisfy themselves that the shipped
source matches the shipped binary (GPL-2.0 §3):

```bash
cd release/0.1.0-rc2/source
tar -xjf busybox-1.37.0.tar.bz2
cd busybox-1.37.0
for p in ../patches/*.patch; do
    patch -p1 < "$p"
done
cp ../busybox.config .config
make oldconfig
make -j"$(nproc)"
```

The 14 patches are the exact series Buildroot applies; `patches/` includes a
README describing them. Applying them to the upstream archive reproduces the
tree that was compiled — verified during release preparation by comparing 771
files, with 0 differences.

> Note: `busybox.config` is a *minimal* config that Buildroot expands via
> `olddefconfig`. Symbols that no longer exist in BusyBox 1.37.0 are discarded
> by that expansion, which is expected.

---

## 8. Reproducibility

The build is **not bit-for-bit reproducible** across runs. Two consecutive
builds differ in:

| Difference | Cause |
|---|---|
| BusyBox build timestamp | `__DATE__`/`__TIME__` embedded in the version string |
| `/etc/shadow` | the root password hash is salted per build |
| GCC's `libstdc++-gdb.py` | contains the build workspace path |

Two builds with the same configuration are **functionally identical**: the same
source, same patches, same config produce the same code. Measured during release
preparation, rebuilding with the same inputs changed only 4 bytes in the BusyBox
binary — the version timestamp.

If you need verifiable builds, compare the inputs (source archive hashes,
patch hashes, config hashes) recorded in `BUILD-MANIFEST.txt` rather than the
output binary hashes.

---

## 9. Verifying a build against the release manifest

After building, compare what you produced with the frozen manifest:

```bash
sha256sum $AEOS_WS/output/images/Image
grep 'Image' release/0.1.0-rc2/RELEASE-MANIFEST.md
```

Exact equality is not expected (see §8). Instead verify the *inputs* match:

```bash
sha256sum external/configs/aether_edgeos_qemu_aarch64_virt_defconfig
sha256sum external/board/aether-edgeos/linux.config
sha256sum external/board/aether-edgeos/busybox.config
sha256sum scripts/build.sh
```

and compare each against `release/0.1.0-rc2/BUILD-MANIFEST.txt`.

---

## 10. Testing a build

There is no unit-test harness that validates a whole image. The practical
approach is to boot it and run the checks in
[INSTALL.md](INSTALL.md) §5–§6.

For the Robotics edition, also confirm:

```bash
ros-runtime status
ros-runtime limits
ros-runtime run 'id -u'          # must be 1000, never 0
ros-runtime script /tmp/pubsub.sh # must report TX=5 RX=5
cat /sys/fs/cgroup/aether-ros/cpu.max      # 20000 100000
cat /sys/fs/cgroup/aether-ros/memory.max   # 134217728
```

---

## 11. Known build pitfalls

| Problem | Cause | Fix |
|---|---|---|
| Build extremely slow, symlink errors | Building on a 9p/DrvFs mount | Use a native ext4 workspace |
| `rustc: No such file or directory` | A helper reset `PATH`, dropping the Rust toolchain | Ensure `AETHER_CARGO_HOME`/toolchain on `PATH`; `scripts/root-credential.sh` preserves the caller's `PATH` |
| Wrong edition content in the image | Stale `$AEOS_WS` from a previous different edition | Use a separate `AEOS_WS` per edition, or build with `--reconfigure` in a clean workspace |
| Old DDS libraries appear in an Edge image | An old defconfig or stale workspace | Confirm `BR2_PACKAGE_FASTDDS` and friends are absent from the Edge defconfig |

---

## 12. Next steps

- [INSTALL.md](INSTALL.md) — boot the images you built
- [ARCHITECTURE.md](ARCHITECTURE.md) — understand the design
- [CONTRIBUTING.md](CONTRIBUTING.md) — submission guidelines
