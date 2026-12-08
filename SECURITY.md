# SECURITY

Security policy for Aether-EdgeOS `0.1.0`.

> **Verification status:** every security property described below was exercised
> only under QEMU ARM64 TCG software emulation. Physical ARM64 hardware
> acceptance has not been completed, and it does not represent that real SoC
> networking, storage, interrupt handling or hardware compatibility has been
> verified. No claim in this document is a statement about real-hardware attack
> surface.

---

## Supported versions

| Version | Status |
|---|---|
| `0.1.0` (rc2) | current candidate — security fixes accepted |
| earlier rc / AEOS-00x builds | not supported |

There is no long-term-support branch at this stage.

---

## Reporting a vulnerability

**Please do not open a public issue for a security problem.**

Report privately to the repository owner through GitHub's private vulnerability
reporting on the project repository, or by contacting the maintainer directly.

Please include:

1. Affected version and the image SHA256 (from `RELEASE-MANIFEST.md`)
2. Which edition (Edge / Robotics)
3. Reproduction steps, including the exact QEMU command line
4. Impact: what an attacker gains
5. Any suggested fix

You will get an acknowledgement, an assessment, and a fix or a reasoned
rejection. Please allow reasonable time before public disclosure.

---

## Security model

This section states what the system defends against and what it explicitly does
not. Read the second list before assuming the first is comprehensive.

### What is enforced

**1. IPC authorisation is two-layered**

- The socket lives in `/run/aether`, which is `root:ros` mode `0770` on
  Robotics and `root:root` on Edge. Unrelated users cannot traverse it.
- Independent of file permissions, the IPC server classifies methods: privileged
  ones (service start/stop/restart) require `uid == 0`; only read-only methods
  are available to the ROS runtime identity.

Verified: `nobody` and `www-data` both receive `Permission denied`.

**2. ROS runs unprivileged**

- uid 1000, gid 1000, no supplementary groups, shell `/bin/false`,
  password locked.
- Running ROS programs as root is not supported and not tested.

**3. Resource limits bound the ROS runtime**

- `cpu.max` 20 %, `memory.max` 128 MiB, `pids.max` 256.
- A runaway ROS process is throttled rather than allowed to starve the system.

**4. ROS failure does not affect Aether Core**

- Killing every ROS process with `SIGKILL` leaves `aetherd` running with an
  unchanged PID. Verified by test.

**5. Authentication material is not distributed**

- The image ships no plaintext password. The root entry in `/etc/shadow` is a
  hash; the `ros` account is locked (`*`).
- Build output is passed through a redaction step, and the release package is
  scanned against the actual credential before publication.

**6. SUID hardening is not weakened for convenience**

- `/bin/busybox` keeps its SUID bit.
- The ROS runtime gets a separate **non-SUID** busybox copy
  (`/opt/ros/lyrical/busybox`, mode 0755) precisely so that system-wide
  hardening does not have to be relaxed. That copy grants no privilege.

### What is NOT defended

Be explicit about these — they are design boundaries, not oversights.

| Not defended | Detail |
|---|---|
| **Physical access** | Anyone with the disk can mount it, replace the kernel, or edit `/etc/shadow`. There is no verified secure boot, no signed boot chain. |
| **Root on the running system** | Root can do anything, including modifying `/etc/init.d` and the cgroup setup. Aether Core assumes root is trusted. |
| **Quotas being exceeded** | `pids.max` / `memory.max` are set and their counters track usage, but the **rejection path has not been tested** (limitation R2). Do not rely on them as a hard security boundary until that is closed. |
| **Network attacks on the ROS 2 stack** | Fast DDS is configured with the default profile. DDS security (authentication/encryption) is **not enabled**. Any host reachable on the ROS network can participate. |
| **Kernel attack surface** | Stock Linux 6.18.66 with the project's config. No hardening patches, no attack-surface reduction beyond the minimal config. |
| **Side channels** | Not assessed. |
| **Real hardware threats** | virtio on QEMU only. No DMA protection, IOMMU, secure enclave or firmware attestation has been validated (**R0**). |
| **Supply chain** | Source archives and patches are pinned by SHA256 in `SOURCE-MANIFEST.txt`, but there is no signed release metadata and no reproducible-build guarantee. |

---

## Hardening measures actually implemented

| Measure | Where | Verified |
|---|---|---|
| Dedicated unprivileged ROS user, no root group | `users-table-robotics.txt` | ✅ |
| `0770` root-owned IPC directory | overlay + init script | ✅ |
| UID-based privilege gate on privileged IPC methods | `aether-ipc` server | ✅ unit tests |
| cgroup v2 CPU / memory / PID limits | `S46cgroupros` | ✅ throttling and accounting observed |
| Credential redaction in build output | `scripts/root-credential.sh` | ✅ self-test |
| Release credential scan | release gate | ✅ |
| Non-SUID second shell for the ROS runtime | `post-build-ros-shell.sh` | ✅ |

---

## Reporting a hardening regression

If you find that any of the above is no longer enforced — for example the IPC
gate accepts a non-root privileged call, or `/run/aether` becomes world-readable
— treat that as a **high-severity** report.

The release gate asserts several of these properties from the images; the
relevant checks are described in `docs/aeos-006/` and can be re-run after any
build.

---

## Known security-relevant limitations

These are mirrored in [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md):

| ID | Limitation | Security relevance |
|---|---|---|
| R0 | No physical ARM64 validation | No statement about real-hardware attack surface |
| R2 | `pids.max`/`memory.max` rejection untested | Resource limits are not a proven hard boundary |
| R3 | No soak test | Degradation over time unknown |
| R6 | Build-workspace paths in debug strings | Low; no credentials, but reveals build layout |

---

## Dependencies

Shipped component versions and their licences are listed in
[ARCHITECTURE.md](ARCHITECTURE.md) §10 and in the per-edition SPDX SBOM.

**Cyclone DDS is not shipped.** Its licence status is unverified; it must not be
added to a shipped edition without resolving that first.
