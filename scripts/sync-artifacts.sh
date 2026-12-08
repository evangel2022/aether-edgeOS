#!/bin/bash
# Aether-EdgeOS - sync build artifacts from the native ext4 workspace back
# into the fixed project directory E:\OS\aether-edgeOS.
#
# The native workspace exists because E:\ is a 9p share inside WSL and is
# ~98x slower than native ext4 for small-file trees (see docs/01 §6.1).
set -euo pipefail
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

WS="${AEOS_WS:-/root/aeos-build}"
PROJ=/mnt/e/OS/aether-edgeOS
DEST=$PROJ/output
VERSION="${AEOS_BUILD_ID:-AEOS-002}"

echo "##### 1. sync output/images (authoritative artifacts) #####"
mkdir -p "$DEST/images"
# Remove stale copies first so a removed file cannot linger.
rm -f "$DEST/images"/rootfs.ext4 "$DEST/images/aether-data.img" 2>/dev/null || true
rsync -a --delete \
      --exclude 'aether-data.img' \
      "$WS/output/images/" "$DEST/images/"
echo "--- images ---"
ls -la "$DEST/images"

echo
echo "##### 2. sync .config (the configuration actually built) #####"
# The .config contains the resolved plaintext root password on the build
# host; do NOT copy it into the delivery set. Record only a redacted copy.
mkdir -p "$DEST/config"
sed -E 's|^(BR2_TARGET_GENERIC_ROOT_PASSWD=).*|\1"<redacted>"|' \
    "$WS/output/.config" > "$DEST/config/buildroot.config.redacted"
echo "saved .config (redacted): $(grep -c '^BR2_' "$DEST/config/buildroot.config.redacted") symbols"
grep -n 'ROOT_PASSWD' "$DEST/config/buildroot.config.redacted"

echo
echo "##### 3. record toolchain + artifact facts #####"
mkdir -p "$DEST/host-info"
{
  echo "Build ID   : $VERSION"
  echo "Built at   : $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
  echo "Host       : $(uname -srm)"
  echo "Rust       : $(/root/.cargo/bin/rustc --version 2>/dev/null || echo 'n/a')"
  echo "Cargo      : $(/root/.cargo/bin/cargo --version 2>/dev/null || echo 'n/a')"
  echo "Cross GCC  : $("$WS/output/host/bin/aarch64-buildroot-linux-gnu-gcc" --version 2>/dev/null | head -1 || echo 'n/a')"
} > "$DEST/host-info/BUILD-INFO.txt"
cat "$DEST/host-info/BUILD-INFO.txt"

echo
echo "##### 4. record image content summary #####"
MNT=/mnt/aeos-sync; mkdir -p "$MNT"; umount "$MNT" 2>/dev/null || true
if mount -o loop,ro "$DEST/images/rootfs.ext2" "$MNT" 2>/dev/null || \
   mount -o loop "$DEST/images/rootfs.ext2" "$MNT" 2>/dev/null; then
  {
    echo "rootfs.ext2 contents: $(find "$MNT" -type f | wc -l) files"
    echo "--- /etc/init.d ---"
    ls "$MNT/etc/init.d" | tr '\n' ' '; echo
    echo "--- getty line ---"
    grep -E 'getty' "$MNT/etc/inittab"
    echo "--- root shadow (hash redacted) ---"
    awk -F: '$1=="root"{print "root:" substr($2,1,3) "…(" length($2) " chars)"}' "$MNT/etc/shadow"
    echo "--- aether binaries ---"
    ls -l "$MNT/usr/bin/aether"* "$MNT/usr/sbin/aether"* 2>/dev/null || echo "(none yet)"
  } > "$DEST/host-info/IMAGE-CONTENT.txt"
  cat "$DEST/host-info/IMAGE-CONTENT.txt"
  umount "$MNT"
else
  echo "loop mount failed; skipping content summary"
fi

echo
echo "##### 5. verify artifacts #####"
cd "$DEST/images"
sha256sum -c SHA256SUMS 2>&1 || sha256sum Image rootfs.ext2

echo
echo "##### 6. sizes #####"
du -sh "$DEST/images" "$PROJ"
