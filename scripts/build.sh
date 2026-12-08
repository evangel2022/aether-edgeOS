#!/bin/bash
# Aether-EdgeOS - AEOS-002 build entry point
#
# Builds on the native ext4 workspace (E:\ is a 9p share, ~98x slower for
# small-file trees) and syncs the resulting artifacts back into the project
# directory.
#
# Security: the root password is sourced from .credentials/root-password.txt
# (mode 0600) and exported ONLY into the config-generation make invocation.
# It is never echoed, never placed on a command line, and never written into
# the image, logs, or delivery documents.
#
# Usage:
#   scripts/build.sh                 # incremental build
#   scripts/build.sh --reconfigure   # regenerate .config first
#   scripts/build.sh --rootfs-only   # rebuild rootfs images only

set -uo pipefail

PROJ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WS="${AEOS_WS:-/root/aeos-build}"

# Edition selector (AEOS-003-C3). Defaults to the Edge defconfig, so every
# existing invocation is unchanged. Robotics Edition sets
#   AEOS_DEFCONFIG=aether_edgeos_qemu_aarch64_virt_robotics_defconfig
AEOS_DEFCONFIG="${AEOS_DEFCONFIG:-aether_edgeos_qemu_aarch64_virt_defconfig}"
LOG="$PROJ/logs"
mkdir -p "$LOG"

# Buildroot refuses to run with spaces/tabs/newlines in PATH (WSL appends the
# Windows PATH). Pin a clean, Linux-only PATH for this process only.
export PATH="/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
# WSL defaults to root; GNU tar and friends refuse to configure as root.
export FORCE_UNSAFE_CONFIGURE=1

RECONFIGURE=0
ROOTFS_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --reconfigure) RECONFIGURE=1 ;;
        --rootfs-only) ROOTFS_ONLY=1 ;;
        -h|--help) sed -n '2,20p' "${BASH_SOURCE[0]}"; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

BUILD_LOG="$LOG/build-aeos002.log"
exec > >(tee -a "$BUILD_LOG") 2>&1

echo "=================================================================="
echo " Aether-EdgeOS  AEOS-002  -- Buildroot build"
echo " Started : $(date -u '+%Y-%m-%dT%H:%M:%SZ')  ($(date '+%Y-%m-%d %H:%M:%S %Z'))"
echo " Host    : $(uname -srm)"
echo " Cores   : $(nproc)"
echo " WS      : $WS (native ext4)"
echo " Project : $PROJ"
echo "=================================================================="

# ---- 1. workspace --------------------------------------------------------
if [ ! -d "$WS/buildroot" ]; then
    echo ">>> preparing native workspace from project sources"
    mkdir -p "$WS"
    rsync -a --delete "$PROJ/linux/buildroot/" "$WS/buildroot/"
fi
rsync -a --delete "$PROJ/external/" "$WS/external/"
chmod +x "$WS/external/board/aether-edgeos/"*.sh 2>/dev/null || true

# ---- 2. root credential (never echoed) -----------------------------------
# shellcheck source=/dev/null
source "$PROJ/scripts/root-credential.sh"
if ! aeos_ensure_root_password; then
    echo "ERROR: unable to obtain a root credential; refusing to build an" \
         "image with no root password." >&2
    exit 1
fi
echo ">>> root credential ready (${#AEOS_ROOT_PASSWORD} chars, value not shown)"

# ---- 2b. Rust toolchain + package source location ------------------------
# aether-core is built with the host Rust toolchain against vendored crates.
export AETHER_CARGO_HOME="${AETHER_CARGO_HOME:-/root/.cargo}"
export AETHER_RUSTUP_HOME="${AETHER_RUSTUP_HOME:-/root/.rustup}"
export AEOS_PROJECT_DIR="$PROJ"

if [ ! -x "$AETHER_CARGO_HOME/bin/cargo" ]; then
    echo "ERROR: host Rust toolchain not found at $AETHER_CARGO_HOME/bin/cargo" >&2
    echo "       The aether-core package needs rustc+cargo with the" >&2
    echo "       aarch64-unknown-linux-gnu target." >&2
    exit 1
fi
echo ">>> rust: $("$AETHER_CARGO_HOME"/bin/rustc --version 2>/dev/null)"

# ---- 3. configure --------------------------------------------------------
cd "$WS/buildroot" || exit 1

CFG="$WS/output/.config"
NEED_CFG=0
if [ "$RECONFIGURE" -eq 1 ] || [ ! -f "$CFG" ]; then
    NEED_CFG=1
else
    # Re-run configuration if the defconfig or board files changed.
    if [ "$PROJ/external/configs/$AEOS_DEFCONFIG" -nt "$CFG" ] \
       || [ "$PROJ/external/board/aether-edgeos/linux.config" -nt "$CFG" ] \
       || [ "$PROJ/external/board/aether-edgeos/busybox.config" -nt "$CFG" ]; then
        NEED_CFG=1
    fi
fi

if [ "$NEED_CFG" -eq 1 ]; then
    echo ">>> regenerating .config from defconfig"
    # AEOS_ROOT_PASSWORD is exported by root-credential.sh above; kconfig and
    # make both expand $(AEOS_ROOT_PASSWORD) from the environment.
    make BR2_EXTERNAL="$WS/external" O="$WS/output" \
         "$AEOS_DEFCONFIG" >/dev/null 2>&1 || {
        echo "ERROR: defconfig generation failed" >&2; exit 1; }
    make BR2_EXTERNAL="$WS/external" O="$WS/output" olddefconfig >/dev/null 2>&1 || {
        echo "ERROR: olddefconfig failed" >&2; exit 1; }

    # Verify without printing the secret.
    # kconfig stores the LITERAL "$(AEOS_ROOT_PASSWORD)"; make expands it.
    CFG_LEN=$(make BR2_EXTERNAL="$WS/external" O="$WS/output" \
             printvars VARS=SKELETON_INIT_COMMON_ROOT_PASSWD 2>/dev/null \
        | sed -n 's/^SKELETON_INIT_COMMON_ROOT_PASSWD=//p' | tr -d '\n')
    CFG_LEN=${#CFG_LEN}
    if [ "$CFG_LEN" -ne "${#AEOS_ROOT_PASSWORD}" ]; then
        echo "ERROR: root password did not propagate into the build" \
             "(expected ${#AEOS_ROOT_PASSWORD} chars, got $CFG_LEN)." >&2
        echo "       Refusing to continue: this would produce a passwordless image." >&2
        exit 1
    fi
    echo ">>> .config: root password propagated (length verified, value not shown)"
fi

# ---- 4. build ------------------------------------------------------------
# Buildroot prints the `mkpasswd -m sha-256 "<password>"` command line in the
# target-finalize log. Every byte of build output is therefore passed through
# `aeos_redact_stream` before it reaches the log or the terminal.
#
# AEOS-003-C1-SECURITY hardening (P0):
#   * The redactor is a MANDATORY PRECONDITION. We prove it works (on a
#     synthetic non-secret probe) BEFORE invoking make. If the probe fails we
#     abort and never call make -- there is no silent fallback to bare make.
#   * `make` is no longer piped directly into the redactor. Its combined
#     output goes to a temp file first, and is only released into the log
#     after redaction is proven to have succeeded and verified.
#   * Exit status of make is preserved; an additional `[pipefail]`-independent
#     check rejects the case where redaction failed but make succeeded.

# ---- 4a. redactor self-test (fail-closed precondition) -------------------
if ! aeos_redact_selftest "$AEOS_ROOT_PASSWORD"; then
    echo "ERROR: build redaction self-test FAILED. Refusing to run the build:" >&2
    echo "       unredacted build output could leak the root credential." >&2
    exit 90
fi
echo ">>> redaction self-test: PASS (synthetic probe only, no real secret used)"

START=$(date +%s)
if [ "$ROOTFS_ONLY" -eq 1 ]; then
    echo ">>> rebuilding rootfs images only"
    MAKE_ARGS=(target-post-image)
else
    echo ">>> full build (-j$(nproc))"
    MAKE_ARGS=(-j"$(nproc)")
fi

# Run make with redaction enforced by aeos_run_redacted.
aeos_run_redacted "$BUILD_LOG" "$AEOS_ROOT_PASSWORD" \
    make BR2_EXTERNAL="$WS/external" O="$WS/output" "${MAKE_ARGS[@]}" \
    | tail -40
PIPE_RC=("${PIPESTATUS[@]}")
MAKE_RC=${PIPE_RC[0]}
REDACT_RC=${PIPE_RC[1]:-0}
RC=$MAKE_RC
END=$(date +%s)
DUR=$(( END - START ))

# Fail closed if the redaction stage itself failed, regardless of make's status.
if [ "${REDACT_RC:-0}" -ne 0 ]; then
    echo "ERROR: redaction stage failed (rc=$REDACT_RC). Build output was" \
         "NOT emitted. Treating build as FAILED." >&2
    RC=91
fi

# Final guard: the combined build log must not contain the credential.
if [ -f "$BUILD_LOG" ] && grep -qF -- "$AEOS_ROOT_PASSWORD" "$BUILD_LOG" 2>/dev/null; then
    echo "ERROR: the build log contains the root password; scrubbing." >&2
    sed -i "s/${AEOS_ROOT_PASSWORD//\//\\/}/<REDACTED-PASSWORD>/g" "$BUILD_LOG" 2>/dev/null || true
    echo "       (please report this: the redactor should have caught it)" >&2
    RC=92
fi

echo
echo "=================================================================="
echo " BUILD RESULT : $([ $RC -eq 0 ] && echo SUCCESS || echo "FAILED (rc=$RC)")"
echo " Duration     : $(( DUR / 60 )) min $(( DUR % 60 )) s"
echo "=================================================================="
exit "$RC"
