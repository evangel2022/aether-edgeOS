#!/bin/bash
# Aether-EdgeOS - Buildroot post-build script
# Runs against $TARGET_DIR after all packages are installed.
#
# AEOS-002-A (Secure Foundation):
#   - removes the AEOS-001 login-less root shell
#   - restores getty -> login -> shadow authentication
#   - disables telnetd and other unneeded remote services
#   - hardens permissions on credential files
#   - never writes a plaintext password anywhere in the image
#
# No host system changes are made by this script.

set -e

TARGET_DIR="$1"
AETHER_VERSION="AEOS-002"

echo ">>> [aether-edgeos] post-build: $AETHER_VERSION"

# ===========================================================================
# 1. OS identity
# ===========================================================================
cat > "${TARGET_DIR}/etc/aether-release" <<EOF
NAME="Aether-EdgeOS"
VERSION="${AETHER_VERSION}"
ID=aether-edgeos
ID_LIKE=buildroot
PRETTY_NAME="Aether-EdgeOS ${AETHER_VERSION}"
VERSION_ID="0.2.0"
SECURITY="authentication-required"
HOME_URL="https://aether.invalid/edgeos"
ARCH="aarch64"
PLATFORM="QEMU virt (TCG)"
EOF

if [ -f "${TARGET_DIR}/etc/os-release" ]; then
    cp "${TARGET_DIR}/etc/os-release" "${TARGET_DIR}/etc/buildroot-release"
fi
cp "${TARGET_DIR}/etc/aether-release" "${TARGET_DIR}/etc/os-release"
ln -sf aether-release "${TARGET_DIR}/etc/issue"

# ===========================================================================
# 2. MOTD
# ===========================================================================
mkdir -p "${TARGET_DIR}/root"
chmod 700 "${TARGET_DIR}/root"

cat > "${TARGET_DIR}/etc/motd" <<'EOF'
   ___       __  __
  / _ | ___ / /_/ /  ___ ____      ___  ___  ___
 / __ |/ -_) __/ _ \/ -_) __/ _   / _ \/ _ \/ -_)
/_/ |_|\__/\__/_//_/\__/_/   (_) /_/\_/\___/\__/
 Aether-EdgeOS  AEOS-002   aarch64 / QEMU virt

 Authentication is required. Log in with your system account.
 Aether TUI launches automatically for interactive sessions;
 run `aether-tui` manually if it is not started.
EOF

# ===========================================================================
# 3. Authentication-safe console configuration  (AEOS-002-A core fix)
# ===========================================================================
# AEOS-001 shipped  getty -n -l /bin/sh  which grants an unauthenticated root
# shell to anyone who reaches the serial console. That is removed here.
# The console now runs the stock Buildroot getty, which invokes /bin/login,
# which verifies the account password against /etc/shadow.
if [ -f "${TARGET_DIR}/etc/inittab" ]; then
    # drop the AEOS-001 login-less root shell entry (idempotent)
    sed -i -E '/getty[[:space:]]+-n[[:space:]]+-l[[:space:]]+\/bin\/sh.*/d' \
        "${TARGET_DIR}/etc/inittab"

    # ensure a standard, authenticating serial getty exists exactly once
    if ! grep -qE '^ttyAMA0::respawn:/sbin/getty' "${TARGET_DIR}/etc/inittab"; then
        printf 'ttyAMA0::respawn:/sbin/getty -L ttyAMA0 115200 vt100\n' \
            >> "${TARGET_DIR}/etc/inittab"
    fi
fi

# ===========================================================================
# 4. Credential file permissions and securetty
# ===========================================================================
# /etc/shadow must not be world-readable.
for f in shadow gshadow; do
    if [ -f "${TARGET_DIR}/etc/$f" ]; then
        chmod 600 "${TARGET_DIR}/etc/$f"
    fi
done

# A "shadow" group is expected by tooling that edits /etc/shadow.
# Only add it if absent, and never reuse an existing gid.
if ! grep -qE '^shadow:' "${TARGET_DIR}/etc/group"; then
    echo 'shadow:x:42:' >> "${TARGET_DIR}/etc/group"
fi
if ! grep -qE '^shadow:' "${TARGET_DIR}/etc/gshadow" 2>/dev/null; then
    echo 'shadow:!::' >> "${TARGET_DIR}/etc/gshadow" 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# /etc/securetty  (REQUIRED for root login - see note)
# ---------------------------------------------------------------------------
# BusyBox login contains:
#     if (pw->pw_uid == 0 && !is_tty_secure(short_tty)) goto auth_failed;
# and is_tty_secure() (libbb/securetty.c) treats a MISSING /etc/securetty as
# an empty list. With root's uid==0 this made every root login fail with
# "Login incorrect" BEFORE the password was ever compared - this is the second
# half of the AEOS-001 login bug (the first half was the input-timing issue).
#
# Only the serial console is listed, so root cannot log in over any other tty.
# Additional ttys must be added deliberately.
{ echo "# Aether-EdgeOS - ttys on which root may log in (AEOS-002)"
  echo "# Only the primary serial console is permitted."
  echo "ttyAMA0"
} > "${TARGET_DIR}/etc/securetty"
chmod 644 "${TARGET_DIR}/etc/securetty"

# ===========================================================================
# 5. Disable telnetd and other unneeded remote services
# ===========================================================================
# AEOS-001 started telnetd by default (plaintext remote shell). It must not
# start in AEOS-002.
#
# Two layers of defence:
#   (a) CONFIG_TELNETD=n in board/aether-edgeos/busybox.config stops the
#       telnetd applet from being compiled in at all;
#   (b) this script removes Buildroot's /etc/init.d/S50telnet starter, which
#       busybox.mk installs whenever the applet is present, and comments out
#       any telnetd invocation in the network init script.
# Busybox re-installs S50telnet on every busybox rebuild, so this must run in
# post-build (which always runs after all packages are installed).

NETINIT="${TARGET_DIR}/etc/init.d/S40network"
if [ -f "$NETINIT" ]; then
    sed -i -E 's#^([^#].*telnetd.*)$#\# \1 (disabled by Aether-EdgeOS)#' "$NETINIT"
fi

# Buildroot's dedicated telnetd starter (installed by package/busybox/busybox.mk).
for f in "${TARGET_DIR}/etc/init.d/S50telnet" "${TARGET_DIR}"/etc/init.d/*telnet*; do
    [ -e "$f" ] || continue
    echo ">>>   disabling service: $(basename "$f")"
    rm -f "$f"
done

# Other remote-shell / daemon starters not required by the AEOS-002 scope.
for svc in ftpd tftpd rshd rexecd rlogind inetd; do
    for f in "${TARGET_DIR}/etc/init.d/"[0-9][0-9]"${svc}"*; do
        [ -e "$f" ] || continue
        echo ">>>   disabling service: $(basename "$f")"
        rm -f "$f"
    done
done

# Fail the build if any executable telnetd starter survives.
if ls "${TARGET_DIR}"/etc/init.d/*telnet* >/dev/null 2>&1; then
    echo "ERROR: telnetd init script still present after hardening" >&2
    exit 1
fi

# Remove dangling busybox symlinks for the applets we disabled. BusyBox's
# install step links every configured applet; when TELNETD=n the link target
# entry no longer exists in the applet table, leaving a broken symlink.
for a in telnetd telnet ftpd tftpd tftpd inetd; do
    l="${TARGET_DIR}/usr/sbin/$a"
    if [ -L "$l" ]; then
        # Only remove if it points at busybox (not a real package binary).
        case "$(readlink "$l")" in
            *busybox) echo ">>>   removing disabled applet link: /usr/sbin/$a"; rm -f "$l" ;;
        esac
    fi
    l="${TARGET_DIR}/usr/bin/$a"
    if [ -L "$l" ]; then
        case "$(readlink "$l")" in
            *busybox) echo ">>>   removing disabled applet link: /usr/bin/$a"; rm -f "$l" ;;
        esac
    fi
done

# ===========================================================================
# 6. System information helper (kept: diagnostic, non-privileged)
# ===========================================================================
mkdir -p "${TARGET_DIR}/usr/bin"
cat > "${TARGET_DIR}/usr/bin/aether-info" <<'EOF'
#!/bin/sh
# Aether-EdgeOS - system information summary (diagnostic helper)
echo "=========================================="
echo " Aether-EdgeOS  System Information"
echo "=========================================="
echo "OS      : $(sed -n 's/^PRETTY_NAME="\(.*\)"/\1/p' /etc/aether-release 2>/dev/null)"
echo "Version : $(sed -n 's/^VERSION="\(.*\)"/\1/p' /etc/aether-release 2>/dev/null)"
echo "Machine : $(uname -m)"
echo "Kernel  : $(uname -r)"
echo "Node    : $(uname -n)"
echo "Uptime  : $(cut -d' ' -f1 /proc/uptime) s"
echo "CPU     : $(grep -c '^processor' /proc/cpuinfo) cpu(s)"
echo "------------------------------------------"
echo " Network:"
cat /proc/net/fib_trie 2>/dev/null | grep -E '^\s+\|--' | head -5
echo "------------------------------------------"
echo " Disks:"
cat /proc/partitions 2>/dev/null | sed 's/^/   /'
df -h 2>/dev/null | sed 's/^/   /'
echo "=========================================="
EOF
chmod 755 "${TARGET_DIR}/usr/bin/aether-info"

# ===========================================================================
# 7. Boot banner (init script; never opens a device)
# ===========================================================================
mkdir -p "${TARGET_DIR}/etc/init.d"
cat > "${TARGET_DIR}/etc/init.d/S00aether-banner" <<'EOF'
#!/bin/sh
# Aether-EdgeOS - print the boot banner once at startup.
case "$1" in
    start)
        printf '\n'
        cat /etc/motd
        printf '\n'
        ;;
esac
exit 0
EOF
chmod 755 "${TARGET_DIR}/etc/init.d/S00aether-banner"

# ===========================================================================
# 8. Aether core (aetherd + aether-tui) wiring
# ===========================================================================
# Overlay files are copied without exec bits by some rsync configurations, so
# fix permissions explicitly.
if [ -d "${TARGET_DIR}/etc/init.d" ]; then
    chmod 755 "${TARGET_DIR}/etc/init.d/"* 2>/dev/null || true
fi
if [ -d "${TARGET_DIR}/etc/profile.d" ]; then
    chmod 644 "${TARGET_DIR}/etc/profile.d/"*.sh 2>/dev/null || true
fi
if [ -f "${TARGET_DIR}/usr/bin/aether" ]; then
    chmod 755 "${TARGET_DIR}/usr/bin/aether"
fi
if [ -f "${TARGET_DIR}/usr/sbin/aetherd" ]; then
    chmod 755 "${TARGET_DIR}/usr/sbin/aetherd"
    echo ">>>   aetherd installed ($(stat -c %s "${TARGET_DIR}/usr/sbin/aetherd") bytes)"
else
    echo ">>>   WARNING: aetherd not present - core services will be unavailable"
fi
if [ -f "${TARGET_DIR}/usr/bin/aether-tui" ]; then
    chmod 755 "${TARGET_DIR}/usr/bin/aether-tui"
    echo ">>>   aether-tui installed ($(stat -c %s "${TARGET_DIR}/usr/bin/aether-tui") bytes)"
else
    echo ">>>   WARNING: aether-tui not present - no TUI"
fi

# Runtime directory for the IPC socket. Created here so the daemon can bind
# even if nothing else did. Mode 0770 keeps the socket group-private.
mkdir -p "${TARGET_DIR}/run/aether"
chmod 770 "${TARGET_DIR}/run/aether"
mkdir -p "${TARGET_DIR}/var/log/aether"
chmod 750 "${TARGET_DIR}/var/log/aether"

# ===========================================================================
# 8. Root password: verify a hash is present, without ever printing it
# ===========================================================================
# Buildroot writes the crypt hash generated from BR2_TARGET_GENERIC_ROOT_PASSWD.
# We only assert that *some* hash is present and is not empty/unlocked.
if [ -f "${TARGET_DIR}/etc/shadow" ]; then
    ROOT_HASH=$(awk -F: '$1=="root"{print $2}' "${TARGET_DIR}/etc/shadow")
    case "$ROOT_HASH" in
        ""|"!"|"!!"|"*")
            echo "ERROR: root account has no usable password hash." >&2
            echo "       Set AEOS_ROOT_PASSWORD before building (see scripts/build.sh)." >&2
            exit 1
            ;;
        *)
            echo ">>>   root password: hash present ($(printf '%s' "$ROOT_HASH" | cut -c1-3)… redacted)"
            ;;
    esac
fi

echo ">>> [aether-edgeos] post-build: done"
