# CONTRIBUTING

Thanks for considering a contribution to Aether-EdgeOS.

> **Verification status:** all validation in this project is done under QEMU
> ARM64 TCG. Contributions claiming hardware support must say exactly what
> hardware was tested and supply the evidence.

---

## 1. Before you start

| | |
|---|---|
| Licence | Apache-2.0 (see [LICENSE](LICENSE)) |
| Copyright holder | an individual; name pending confirmation |
| Maturity | release candidate — interfaces may still change |

By submitting a change you agree it may be distributed under the project's
Apache-2.0 licence.

---

## 2. What kinds of changes are welcome

**Especially welcome right now:**

- Closing a documented limitation in [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md),
  with evidence — especially R0 (real ARM64 hardware), R2 (`pids.max` /
  `memory.max` rejection), and R3 (soak testing)
- Reproducible-build improvements (timestamp and path determinism)
- Documentation corrections, especially anything that overstates what works
- Bugs in `aetherd`, `aether-tui`, `ros-runtime`, or the build system

**Please discuss first** (open an issue before writing code):

- New Buildroot packages or new editions
- Changes to the IPC protocol or the privilege boundary
- Changes to the ROS runtime's security model
- Anything that increases image size significantly

**Out of scope for now:**

- Adding Cyclone DDS or any other component with an unresolved licence
- Loosening the SUID or IPC hardening to make something more convenient
- Claiming hardware support without evidence

---

## 3. Design constraints you must respect

These are the properties the project has deliberately chosen. A patch that
breaks one needs a very good argument.

1. **Response speed > size > modularity.** In that order.
2. **Edge must contain no ROS 2 and no DDS.** This is verified by the release
   gate from the image file list. A change that pulls a DDS library into Edge
   will be rejected.
3. **ROS runs unprivileged.** uid must be 1000, never 0. Never add the `ros`
   account to group root.
4. **`/bin/busybox` keeps its SUID bit.** The non-SUID second copy at
   `/opt/ros/lyrical/busybox` exists precisely so that system-wide hardening
   does not need to be weakened.
5. **The IPC privilege gate stays `uid == 0` for privileged methods.** Only the
   read-only path may be extended to the ROS runtime identity.
6. **The build goes through `scripts/build.sh`.** Not bare `make`.

---

## 4. Repository conventions

```
aether-core/           Rust workspace (aetherd, aether-tui, crates)
external/              BR2_EXTERNAL tree
  configs/             the two defconfigs
  board/aether-edgeos/ kernel/busybox configs, overlays, hook scripts
  package/             Buildroot package definitions
linux/buildroot/       Buildroot tree (must stay byte-identical to upstream)
scripts/               build and helper scripts
docs/                  design and batch documentation
release/               frozen release packages
work/                  scratch and evidence (git-ignored)
```

- `linux/buildroot/` is the **unmodified** upstream tree. Do not patch it in
  place; add a package under `external/package/` instead.
- `work/` is ignored. Keep build experiments and logs there.
- Never commit anything under `.credentials/`.

---

## 5. Making a change

### 5.1 Build and test

```bash
# build
AEOS_WS=/root/aeos-build-ws bash scripts/build.sh --reconfigure

# boot and check it works
#   see INSTALL.md §5-§6 for the checks to run
```

A change to the Robotics runtime should at minimum leave these passing:

```bash
ros-runtime run 'id -u'              # 1000
ros-runtime script /tmp/pubsub.sh    # TX=5 RX=5
cat /sys/fs/cgroup/aether-ros/cpu.max
pgrep -f '^/usr/sbin/aetherd'        # Core still running after ROS is killed
```

A change to the Edge defconfig must leave the Edge image free of ROS and DDS:

```bash
uname -m                            # aarch64
ls /opt/ros                         # must fail
ls /usr/lib | grep -iE 'fastdds|fastcdr'   # must print nothing
```

### 5.2 Rust changes

```bash
cd aether-core
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

### 5.3 Shell changes

Every shell script under `scripts/` and in the overlays must pass a syntax check:

```bash
sh -n path/to/script.sh
```

Note the shell in the images is BusyBox `ash`. Test scripts under `busybox sh`
behaviour, not just bash. Two traps that have bitten this project:

- `grep -c` prints `0` **and** exits 1 when there are no matches
- `date +%s%N` overflows the shell's arithmetic

---

## 6. Commit messages

Use a short imperative subject line, optionally with a scope:

```
ros-runtime: keep the environment when running a script
external: drop dead DDS packages from the Edge defconfig
docs: correct the memory-tracking test procedure
```

In the body, explain **why** — what was wrong, what you measured, what you
changed. If you fixed a documented limitation, say which one (R0–R8) and supply
the evidence.

**Do not write a commit message that claims something untested.**

---

## 7. Reporting a bug

Include:

1. Which edition and which image SHA256 (from `RELEASE-MANIFEST.md`)
2. The exact QEMU command line
3. What you did, what happened, what you expected
4. Relevant output — serial console, `dmesg`, program stderr

For security issues, **do not open a public issue** — see [SECURITY.md](SECURITY.md).

---

## 8. Documentation changes

Documentation is held to the same standard as code: **it must not overstate
what works.**

Any document describing hardware behaviour must include:

> This version has only been verified under QEMU ARM64 TCG software emulation.
> Physical ARM64 hardware acceptance has not been completed, and it does not
> represent that real SoC networking, storage, interrupt handling or hardware
> compatibility has been verified.

If you find a claim that is stronger than the evidence supports, that is a
welcome bug report.

---

## 9. Licence and provenance

- Only submit code you have the right to submit.
- Do not copy code from a project under an incompatible licence.
- New third-party components must have a **verified** licence and must be added
  to the SBOM and NOTICE. A component with an unverified licence must not be
  added to a shipped edition — Cyclone DDS is the standing example.
- Do not introduce placeholder or fabricated values (URLs, copyright holders,
  checksums). If something is unknown, mark it explicitly as unknown.

---

## 10. Review

Every change is reviewed for:

1. Does it work? (evidence attached)
2. Does it break a design constraint in §3?
3. Does it change image size or the licence surface?
4. Does the documentation match what the change actually proves?

Expect questions about evidence. "It works on my machine" is not sufficient if
the change touches the security model or the edition boundary.
