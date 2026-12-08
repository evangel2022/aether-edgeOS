//! Aether-EdgeOS device enumeration.
//!
//! Everything here reads from `sysfs`, `procfs` or `/dev` — no privileged
//! ioctls, no kernel modules. That keeps the device manager usable by the
//! daemon (root) and the TUI (which only ever sees the daemon's rendered
//! output).
//!
//! Robustness rule: **a device that fails to read must never take down the
//! caller**. Each reader returns what it could, and missing attributes are
//! simply absent rather than errors.

// `statvfs(2)` has no safe `std` wrapper, so unsafe is *denied by default*
// and permitted only inside the single `fs_stat_impl` function.
#![deny(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::path::Path;

/// Stable identifier for a discovered device.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId {
    /// Bus or subsystem the device came from, e.g. `"virtio"`, `"platform"`.
    pub bus: String,
    /// Device name within that bus.
    pub name: String,
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.bus, self.name)
    }
}

/// Broad device category, used to group the TUI listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeviceClass {
    /// Storage / block devices.
    Storage,
    /// Network interfaces.
    Network,
    /// CPU / ISA-level devices.
    Cpu,
    /// Serial and console devices.
    Serial,
    /// Input devices.
    Input,
    /// Graphics / framebuffer.
    Graphics,
    /// Anything else discovered.
    Other,
}

impl DeviceClass {
    /// Short label for display.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Storage => "storage",
            Self::Network => "network",
            Self::Cpu => "cpu",
            Self::Serial => "serial",
            Self::Input => "input",
            Self::Graphics => "graphics",
            Self::Other => "other",
        }
    }
}

/// One discovered device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// Identifier.
    pub id: DeviceId,
    /// Category.
    pub class: DeviceClass,
    /// Bound kernel driver, if any.
    pub driver: Option<String>,
    /// sysfs modalias/vendor hint, if present.
    pub modalias: Option<String>,
    /// Free-form attributes for the detail pane.
    pub attrs: Vec<(String, String)>,
}

/// Block-device / mounted-filesystem row used by the Storage page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEntry {
    /// Kernel device name, e.g. `vda`.
    pub name: String,
    /// Size in 512-byte sectors as reported by `/proc/partitions`.
    pub sectors: u64,
    /// Filesystem type if mounted.
    pub fstype: Option<String>,
    /// Mount point if mounted.
    pub mount: Option<String>,
    /// Size / used / available in KiB if statfs succeeded.
    pub stat: Option<FsStat>,
}

/// Filesystem usage from `statvfs(2)`-equivalent fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FsStat {
    /// Total size in KiB.
    pub total_kib: u64,
    /// Used size in KiB.
    pub used_kib: u64,
    /// Available to unprivileged users, KiB.
    pub avail_kib: u64,
}

impl FsStat {
    /// Percentage used (0..=100), 0 when total is 0.
    #[must_use]
    pub fn used_pct(&self) -> u8 {
        if self.total_kib == 0 {
            return 0;
        }
        let pct = (self.used_kib.saturating_mul(100)) / self.total_kib;
        pct.min(100) as u8
    }
}

/// Reads a trimmed sysfs attribute, `None` if unreadable.
fn read_attr(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
}

/// Extracts the final component of a symlink (e.g. the driver name).
fn symlink_leaf(path: &Path) -> Option<String> {
    let target = std::fs::read_link(path).ok()?;
    target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

/// Enumerates devices visible under a sysfs class directory.
fn scan_class(root: &Path, class: DeviceClass, bus: &str) -> Vec<Device> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else { return out };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let dev_dir = entry.path();

        let driver = symlink_leaf(&dev_dir.join("device/driver"))
            .or_else(|| symlink_leaf(&dev_dir.join("driver")));
        let modalias = read_attr(&dev_dir.join("device/modalias"))
            .or_else(|| read_attr(&dev_dir.join("modalias")));

        let mut attrs = Vec::new();
        for a in ["address", "operstate", "speed", "size", "ro", "removable"] {
            if let Some(v) = read_attr(&dev_dir.join(a)) {
                attrs.push((a.to_owned(), v));
            }
        }

        out.push(Device {
            id: DeviceId { bus: bus.to_owned(), name },
            class,
            driver,
            modalias,
            attrs,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Enumerates all devices Aether currently knows how to report.
///
/// Never fails: unreadable subsystems simply contribute nothing.
///
/// Note on `/sys/class/tty`: it contains a very large number of virtual
/// `vcs*`/`vcsa*` console entries that are not real hardware. They are
/// filtered out so the Device Manager shows meaningful devices only.
#[must_use]
pub fn enumerate() -> Vec<Device> {
    let mut all = Vec::new();
    all.extend(scan_class(Path::new("/sys/class/block"), DeviceClass::Storage, "block"));
    all.extend(scan_class(Path::new("/sys/class/net"), DeviceClass::Network, "net"));
    all.extend(
        scan_class(Path::new("/sys/class/tty"), DeviceClass::Serial, "tty")
            .into_iter()
            .filter(|d| is_reportable_tty(&d.id.name)),
    );
    all.extend(scan_class(Path::new("/sys/class/input"), DeviceClass::Input, "input"));
    all.extend(scan_class(Path::new("/sys/class/virtio-ports"), DeviceClass::Other, "virtio"));

    // VirtIO devices do not always expose a class entry; describe the
    // transport devices themselves so a QEMU guest shows its virtio bus.
    if let Ok(entries) = std::fs::read_dir("/sys/bus/virtio/devices") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let d = entry.path();
            let mut attrs = Vec::new();
            if let Some(v) = read_attr(&d.join("device")) {
                attrs.push(("device".to_owned(), v));
            }
            if let Some(v) = read_attr(&d.join("vendor")) {
                attrs.push(("vendor".to_owned(), v));
            }
            all.push(Device {
                id: DeviceId { bus: "virtio".to_owned(), name },
                class: DeviceClass::Other,
                driver: read_attr(&d.join("driver")),
                modalias: read_attr(&d.join("modalias")),
                attrs,
            });
        }
    }

    all
}

/// Filters out virtual console entries from `/sys/class/tty`.
///
/// `vcs`, `vcsa`, `vcs1..`, `vcsa1..` and `tty0..tty63` are kernel virtual
/// consoles, not devices a user can manage. Real serial/tty hardware
/// (`ttyAMA0`, `ttyS0`, `ttyUSB0`, `console`, `ttyprintk`) is kept.
fn is_reportable_tty(name: &str) -> bool {
    // Virtual consoles: vcs / vcsa / vcsu (+N) and ttyN (pure digits).
    if name.starts_with("vcs") {
        return false;
    }
    if let Some(rest) = name.strip_prefix("tty") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
    }
    true
}

/// Number of online CPUs (0 if `/proc/cpuinfo` is unreadable).
#[must_use]
pub fn cpu_count() -> usize {
    std::fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(0)
}

/// Parses `/proc/partitions` into storage entries (unmounted).
#[must_use]
pub fn block_devices() -> Vec<StorageEntry> {
    let Ok(text) = std::fs::read_to_string("/proc/partitions") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines().skip(2) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() != 4 {
            continue;
        }
        // major minor #blocks name   (#blocks is 1 KiB units)
        let Ok(blocks_kib) = cols[2].parse::<u64>() else { continue };
        out.push(StorageEntry {
            name: cols[3].to_owned(),
            sectors: blocks_kib.saturating_mul(2),
            fstype: None,
            mount: None,
            stat: None,
        });
    }
    out
}

/// Parses `/proc/mounts`, annotating matching block devices.
#[must_use]
pub fn storage_with_mounts() -> Vec<StorageEntry> {
    let mut devices = block_devices();

    let Ok(mounts) = std::fs::read_to_string("/proc/mounts") else {
        return devices;
    };
    for line in mounts.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 3 {
            continue;
        }
        let (source, mount, fstype) = (cols[0], cols[1], cols[2]);
        // Only annotate real block devices (/dev/...), skip tmpfs etc.
        let dev_name = source
            .strip_prefix("/dev/")
            .or_else(|| source.strip_prefix("/dev/root").map(|_| "root"))
            .unwrap_or("");

        for d in &mut devices {
            let matches = !dev_name.is_empty()
                && (d.name == dev_name || source.ends_with(&d.name));
            if matches && d.mount.is_none() {
                d.mount = Some(mount.to_owned());
                d.fstype = Some(fstype.to_owned());
                d.stat = fs_stat(mount);
                break;
            }
        }
    }

    // The root filesystem is often reported as `/dev/root`, which does not
    // match a kernel device name. Attach it to the largest unmounted device
    // only if nothing else claimed a "/" mount, and label it explicitly.
    if !devices.iter().any(|d| d.mount.as_deref() == Some("/")) {
        if let Some(root_stat) = fs_stat("/") {
            if let Some(d) = devices
                .iter_mut()
                .filter(|d| d.mount.is_none())
                .max_by_key(|d| d.sectors)
            {
                d.mount = Some("/".to_owned());
                d.fstype = read_attr(Path::new("/proc/mounts"))
                    .and_then(|t| t.lines().find(|l| l.split_whitespace().nth(1) == Some("/")).map(str::to_owned))
                    .and_then(|l| l.split_whitespace().nth(2).map(str::to_owned));
                d.stat = Some(root_stat);
            }
        }
    }

    devices
}

/// Reads filesystem usage for `mount`. Uses `/proc/mounts` statfs via a
/// small `statvfs` reimplementation through `statfs(2)`-free parsing is not
/// possible portably, so we call `libc::statvfs` behind a safe wrapper here.
#[must_use]
pub fn fs_stat(mount: &str) -> Option<FsStat> {
    fs_stat_impl(mount)
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn fs_stat_impl(mount: &str) -> Option<FsStat> {
    use std::ffi::CString;

    let cpath = CString::new(mount).ok()?;
    // SAFETY: `statvfs` writes only into the provided, properly sized and
    // aligned `libc::statvfs`, which is fully zero-initialised first.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `cpath.as_ptr()` is a valid NUL-terminated C string that
    // outlives the call, and `&mut st` is a valid out-parameter.
    let rc = unsafe { libc::statvfs(cpath.as_ptr(), &mut st) };
    if rc != 0 {
        return None;
    }
    let frsize = if st.f_frsize == 0 { st.f_bsize } else { st.f_frsize } as u64;
    let total = st.f_blocks as u64 * frsize / 1024;
    let free = st.f_bfree as u64 * frsize / 1024;
    let avail = st.f_bavail as u64 * frsize / 1024;
    Some(FsStat {
        total_kib: total,
        used_kib: total.saturating_sub(free),
        avail_kib: avail,
    })
}

#[cfg(not(target_os = "linux"))]
fn fs_stat_impl(_mount: &str) -> Option<FsStat> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerate_never_panics() {
        let _ = enumerate();
    }

    #[test]
    fn virtual_consoles_are_filtered() {
        assert!(!is_reportable_tty("vcs"));
        assert!(!is_reportable_tty("vcsa"));
        assert!(!is_reportable_tty("vcs1"));
        assert!(!is_reportable_tty("vcsa3"));
        assert!(!is_reportable_tty("tty0"));
        assert!(!is_reportable_tty("tty63"));
        // Real hardware tty devices must be kept.
        assert!(is_reportable_tty("ttyAMA0"));
        assert!(is_reportable_tty("ttyS0"));
        assert!(is_reportable_tty("ttyUSB0"));
        assert!(is_reportable_tty("console"));
    }

    #[test]
    fn enumerate_does_not_flood_with_console_entries() {
        // A host with many virtual consoles must not dominate the listing.
        let n = enumerate().len();
        assert!(n < 200, "device list looks inflated ({n} entries)");
    }

    #[test]
    fn cpu_count_is_sane() {
        // On any Linux host this is >= 1; on a weird chroot it may be 0, which
        // is still acceptable behaviour (no panic, no error).
        let n = cpu_count();
        assert!(n < 4096);
    }

    #[test]
    fn block_devices_parse() {
        // Whatever the environment, this must not panic and entries (if any)
        // must have a non-empty name.
        for d in block_devices() {
            assert!(!d.name.is_empty());
        }
    }

    #[test]
    fn fs_stat_on_root() {
        // "/" always exists on Linux; statvfs should succeed.
        if let Some(s) = fs_stat("/") {
            assert!(s.total_kib > 0);
            assert!(s.used_kib <= s.total_kib);
            assert!(s.used_pct() <= 100);
        }
    }

    #[test]
    fn fs_stat_missing_path_returns_none() {
        assert!(fs_stat("/definitely/not/mounted/here").is_none());
    }

    #[test]
    fn storage_entries_are_consistent() {
        for e in storage_with_mounts() {
            if let Some(m) = &e.mount {
                assert!(m.starts_with('/'));
            }
            if let Some(st) = e.stat {
                assert!(st.used_pct() <= 100);
            }
        }
    }
}
