Buildroot applies the following patch series to busybox-1.37.0 before building.
They come from the Buildroot 2026.02.3 tree (linux/buildroot/package/busybox/)
and are redistributed here unmodified, as GPL-2.0 requires the source as built.

To reproduce the BusyBox source that produced the binaries in this release:

    tar -xjf ../busybox-1.37.0.tar.bz2
    cd busybox-1.37.0
    for p in *.patch; do patch -p1 < "$p"; done
    # then use ../busybox.config as the configuration
    make O=../busybox-build oldconfig
    make O=../busybox-build

The exact patch files are listed in ../SOURCE-MANIFEST.txt with their SHA256.
