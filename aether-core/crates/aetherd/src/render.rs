//! Rendering of responses into the IPC `key=value` text payloads.
//!
//! Keeping formatting in one module means every client (TUI, CLI tools, tests)
//! sees exactly the same shapes, and it is trivial to unit test the output.

use aether_common::{ServiceName, Timestamp};
use aether_ipc::protocol::escape;
use aether_runtime::{ServiceState, ServiceStatus};

use crate::daemon::State;

fn kv(out: &mut String, k: &str, v: impl std::fmt::Display) {
    out.push_str(k);
    out.push('=');
    out.push_str(&escape(&v.to_string()));
    out.push('\n');
}

/// Daemon / OS identity.
pub fn info(state: &State) -> String {
    let mut s = String::new();
    kv(&mut s, "name", aether_common::OS_NAME);
    kv(&mut s, "version", aether_common::OS_VERSION);
    kv(&mut s, "protocol", aether_common::protocol_version_string());
    kv(&mut s, "arch", std::env::consts::ARCH);
    kv(&mut s, "kernel", kernel_version());
    kv(&mut s, "hostname", hostname());
    kv(&mut s, "uptime_s", state.started_at.elapsed().as_micros() / 1_000_000);
    kv(&mut s, "timestamp", Timestamp::now().rfc3339());
    kv(&mut s, "units", state.supervisor.lock().map(|g| g.len()).unwrap_or(0));
    kv(&mut s, "requests", state.requests.load(std::sync::atomic::Ordering::Relaxed));
    s
}

/// Liveness response.
pub fn health(state: &State) -> String {
    let mut s = String::new();
    kv(&mut s, "status", "ok");
    kv(&mut s, "uptime_s", state.started_at.elapsed().as_micros() / 1_000_000);
    kv(&mut s, "requests", state.requests.load(std::sync::atomic::Ordering::Relaxed));
    s
}

/// CPU / memory / load snapshot.
pub fn system_snapshot(state: &State) -> String {
    let sample = state.last_sample.lock().ok().and_then(|g| *g);
    let mut s = String::new();
    match sample {
        Some(smp) => {
            kv(&mut s, "cpu_busy_pct", smp.cpu_busy_pct.map(|v| format!("{v:.1}")).unwrap_or_default());
            kv(&mut s, "cpu_measured", smp.cpu_busy_pct.is_some());
            kv(&mut s, "cpus", smp.cpus);
            kv(&mut s, "mem_total_kib", smp.mem_total_kib);
            kv(&mut s, "mem_used_kib", smp.mem_used_kib);
            kv(&mut s, "mem_avail_kib", smp.mem_available_kib);
            kv(&mut s, "mem_used_pct", smp.mem_used_pct().map(|v| format!("{v:.1}")).unwrap_or_default());
            kv(&mut s, "load1", format!("{:.2}", smp.load1));
            kv(&mut s, "uptime_s", smp.uptime.as_micros() / 1_000_000);
            kv(&mut s, "sampled_at", smp.at.0.elapsed().as_micros());
        }
        None => {
            // Before the first sample: report "no measurement" honestly rather
            // than zeros that would look like a reading.
            kv(&mut s, "cpu_measured", "false");
            kv(&mut s, "cpus", cpu_count());
        }
    }
    let hist: Vec<String> = state
        .monitor
        .lock()
        .map(|m| {
            m.history()
                .iter()
                .filter_map(|x| x.cpu_busy_pct)
                .map(|v| format!("{v:.1}"))
                .collect()
        })
        .unwrap_or_default();
    kv(&mut s, "cpu_history", hist.join(","));
    s
}

/// Processes, one record per line, `field=value` space separated.
pub fn process_list() -> String {
    let procs = aether_runtime::list_processes(200);
    let mut s = String::new();
    kv(&mut s, "count", procs.len());
    for p in procs {
        s.push_str("\nproc\t");
        s.push_str(&format!("pid={} ", p.pid));
        s.push_str(&format!("ppid={} ", p.ppid));
        s.push_str(&format!("state={} ", p.state));
        s.push_str(&format!("uid={} ", p.uid));
        s.push_str(&format!("rss_kib={} ", p.rss_kib));
        s.push_str(&format!("name={}", escape(&p.name)));
    }
    s.push('\n');
    s
}

/// Devices: one record per line.
pub fn device_list() -> String {
    let devs = aether_device::enumerate();
    let mut s = String::new();
    kv(&mut s, "count", devs.len());
    for d in devs {
        s.push_str("\ndev\t");
        s.push_str(&format!("class={} ", d.class.label()));
        s.push_str(&format!("bus={} ", escape(&d.id.bus)));
        s.push_str(&format!("name={} ", escape(&d.id.name)));
        s.push_str(&format!("driver={} ", escape(d.driver.as_deref().unwrap_or("-"))));
        s.push_str(&format!("modalias={}", escape(d.modalias.as_deref().unwrap_or("-"))));
    }
    s.push('\n');
    s
}

/// Network interfaces.
pub fn network_list() -> String {
    let mut s = String::new();
    let mut count = 0;
    if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let dir = e.path();
            let read = |f: &str| {
                std::fs::read_to_string(dir.join(f)).ok().map(|v| v.trim().to_owned())
            };
            s.push_str("\niface\t");
            s.push_str(&format!("name={} ", escape(&name)));
            s.push_str(&format!("mac={} ", escape(&read("address").unwrap_or_default())));
            s.push_str(&format!("state={} ", escape(&read("operstate").unwrap_or_default())));
            s.push_str(&format!("mtu={} ", escape(&read("mtu").unwrap_or_default())));
            s.push_str(&format!("driver={} ", escape(&read("device/uevent").unwrap_or_default().lines()
                .find_map(|l| l.strip_prefix("DRIVER=")).unwrap_or("-"))));
            s.push_str(&format!("rx_bytes={} ", read("statistics/rx_bytes").unwrap_or_default()));
            s.push_str(&format!("tx_bytes={}", read("statistics/tx_bytes").unwrap_or_default()));
            s.push('\n');
            count += 1;
        }
    }
    // Addresses from /proc/net/fib_trie would be imprecise; prefer `ip`-like
    // data from /proc/net/route for the default gateway.
    if let Ok(route) = std::fs::read_to_string("/proc/net/route") {
        if let Some(l) = route.lines().skip(1).find(|l| l.split_whitespace().nth(1) == Some("00000000")) {
            let cols: Vec<&str> = l.split_whitespace().collect();
            if cols.len() > 2 {
                let gw = u32::from_str_radix(cols[2], 16).unwrap_or(0);
                s.push_str("\nroute\t");
                s.push_str(&format!("iface={} ", escape(cols[0])));
                s.push_str(&format!("gateway={}.{}.{}.{} ",
                    gw & 0xff, (gw >> 8) & 0xff, (gw >> 16) & 0xff, (gw >> 24) & 0xff));
                s.push('\n');
            }
        }
    }
    let mut head = String::new();
    kv(&mut head, "count", count);
    head + &s
}

/// Block devices and filesystems.
pub fn storage_list() -> String {
    let entries = aether_device::storage_with_mounts();
    let mut s = String::new();
    kv(&mut s, "count", entries.len());
    for e in entries {
        s.push_str("\nblk\t");
        s.push_str(&format!("name={} ", escape(&e.name)));
        s.push_str(&format!("kib={} ", e.sectors * 512 / 1024));
        s.push_str(&format!("fstype={} ", escape(e.fstype.as_deref().unwrap_or("-"))));
        s.push_str(&format!("mount={} ", escape(e.mount.as_deref().unwrap_or("-"))));
        match e.stat {
            Some(st) => {
                s.push_str(&format!("total_kib={} used_kib={} avail_kib={} pct={}",
                    st.total_kib, st.used_kib, st.avail_kib, st.used_pct()));
            }
            None => s.push_str("pct=-"),
        }
        s.push('\n');
    }
    s
}

/// Services as a table: header line then one line per unit.
pub fn service_table(units: &[ServiceStatus]) -> String {
    let mut s = String::new();
    kv(&mut s, "count", units.len());
    for u in units {
        s.push_str("\nsvc\t");
        s.push_str(&format!("name={} ", u.name.as_str()));
        s.push_str(&format!("state={} ", u.state.label()));
        s.push_str(&format!("pid={} ", u.pid.map(|p| p.to_string()).unwrap_or_else(|| "-".into())));
        s.push_str(&format!("restarts={} ", u.restarts));
        s.push_str(&format!("last_exit={} ", u.last_exit.map(|c| c.to_string()).unwrap_or_else(|| "-".into())));
        s.push_str(&format!("detail={}", escape(&u.detail)));
        s.push('\n');
    }
    s
}

/// Confirmation of a service lifecycle action.
pub fn service_action_result(action: &str, name: &ServiceName) -> String {
    let mut s = String::new();
    kv(&mut s, "result", action);
    kv(&mut s, "service", name.as_str());
    s
}

/// Effective configuration (no secrets exist in it today; keep it that way).
pub fn settings(state: &State) -> String {
    let mut s = String::new();
    let c = &state.config;
    kv(&mut s, "monitor.interval_ms", c.monitor.interval_ms);
    kv(&mut s, "monitor.history_len", c.monitor.history_len);
    kv(&mut s, "runtime.max_services", c.runtime.max_services);
    kv(&mut s, "runtime.healthcheck_secs", c.runtime.healthcheck_secs);
    kv(&mut s, "runtime.restart_threshold", c.runtime.restart_threshold);
    kv(&mut s, "ipc.socket_path", c.ipc.socket_path.display());
    kv(&mut s, "ipc.request_timeout_ms", c.ipc.request_timeout_ms);
    kv(&mut s, "ipc.max_clients", c.ipc.max_clients);
    kv(&mut s, "tui.start_page", &c.tui.start_page);
    kv(&mut s, "tui.refresh_ms", c.tui.refresh_ms);
    kv(&mut s, "config_source", aether_config::DEFAULT_PATH);
    s
}

/// Recent structured log records.
pub fn log_tail(n: usize) -> String {
    let recs = aether_logging::recent(n.min(500));
    let mut s = String::new();
    kv(&mut s, "count", recs.len());
    for r in recs {
        s.push_str("\nlog\t");
        s.push_str(&format!("ts={} ", r.ts.rfc3339()));
        s.push_str(&format!("level={} ", r.level.tag().trim()));
        s.push_str(&format!("component={} ", r.component));
        s.push_str(&format!("msg={}", escape(&r.message)));
        s.push('\n');
    }
    s
}

// ---------------------------------------------------------------------------
// Small system helpers
// ---------------------------------------------------------------------------

fn kernel_version() -> String {
    std::fs::read_to_string("/proc/version")
        .ok()
        .and_then(|s| s.split_whitespace().nth(2).map(str::to_owned))
        .unwrap_or_else(|| "unknown".into())
}

fn hostname() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_owned())
        .unwrap_or_else(|_| "aether-edgeos".into())
}

fn cpu_count() -> usize {
    std::fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(1)
}

/// Unused but kept for symmetry with other state accessors.
#[allow(dead_code)]
fn state_label(s: ServiceState) -> &'static str {
    s.label()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_ipc::protocol::parse_fields;

    #[test]
    fn system_snapshot_reports_honest_measurement_flag() {
        // With no sample taken yet, cpu_measured must be false and no
        // cpu_busy_pct value may be reported (an empty field is omitted by the
        // line codec, which is exactly the desired "no reading" semantics).
        let state = crate::daemon::test_state();
        let out = system_snapshot(&state);
        let f = parse_fields(&out).unwrap();
        assert_eq!(f.get("cpu_measured").map(String::as_str), Some("false"));
        assert!(
            !f.contains_key("cpu_busy_pct"),
            "an unmeasured CPU percentage must not be reported at all"
        );
    }

    #[test]
    fn service_table_renders_records() {
        let units = vec![ServiceStatus {
            name: ServiceName::new("demo").unwrap(),
            state: ServiceState::Running,
            pid: Some(42),
            restarts: 1,
            last_exit: None,
            detail: "ok".into(),
        }];
        let out = service_table(&units);
        let f = parse_fields(&out).unwrap();
        assert_eq!(f.get("count").map(String::as_str), Some("1"));
        assert!(out.contains("name=demo"));
        assert!(out.contains("state=running"));
        assert!(out.contains("pid=42"));
    }

    #[test]
    fn settings_never_contain_credentials() {
        let state = crate::daemon::test_state();
        let out = settings(&state);
        let lower = out.to_lowercase();
        assert!(!lower.contains("password"), "settings must not expose passwords");
        assert!(!lower.contains("passwd"));
        assert!(!lower.contains("token"));
    }

    #[test]
    fn log_tail_is_bounded() {
        let out = log_tail(5);
        let f = parse_fields(&out).unwrap();
        let count: usize = f.get("count").and_then(|c| c.parse().ok()).unwrap_or(0);
        assert!(count <= 5);
    }

    #[test]
    fn process_and_device_lists_have_counts() {
        for out in [process_list(), device_list(), network_list(), storage_list()] {
            let f = parse_fields(&out).unwrap_or_default();
            assert!(f.contains_key("count"), "lists must report a count");
        }
    }
}
