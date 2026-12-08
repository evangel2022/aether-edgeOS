//! `aetherd` — the Aether-EdgeOS system daemon.
//!
//! Responsibilities:
//! * own the IPC control socket and serve the TUI (and any other client),
//! * sample the system monitor at a low fixed rate,
//! * supervise the registered services,
//! * enforce authorisation for state-changing requests (via peer credentials),
//! * keep running even if an individual subsystem fails.
//!
//! Deliberate non-goals: no dependency injection framework, no async runtime.
//! A handful of threads with clear ownership is both smaller and easier to
//! reason about for this workload, and gives predictable latency.

mod daemon;
mod handlers;
mod render;

use std::process::ExitCode;

use aether_common::ComponentId;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // ---- argument handling -------------------------------------------------
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("aetherd {} (protocol {})", aether_common::OS_VERSION,
                 aether_common::protocol_version_string());
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    let mut config_path = std::path::PathBuf::from(aether_config::DEFAULT_PATH);
    let mut foreground = false;
    let mut level = aether_logging::Level::Info;

    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" | "-c" => {
                if let Some(p) = it.next() {
                    config_path = std::path::PathBuf::from(p);
                }
            }
            "--foreground" | "-f" => foreground = true,
            "--log-level" => {
                if let Some(l) = it.next() {
                    if let Some(lv) = aether_logging::Level::from_str_opt(l) {
                        level = lv;
                    } else {
                        eprintln!("aetherd: invalid log level {l:?}");
                        return ExitCode::from(2);
                    }
                }
            }
            "--dump-config" => {
                let cfg = aether_config::Config::load_or_default(&config_path)
                    .unwrap_or_default();
                print!("{}", cfg.to_text());
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("aetherd: unknown argument {other:?} (try --help)");
                return ExitCode::from(2);
            }
        }
    }

    aether_logging::init(level, None);
    aether_logging::info!(
        ComponentId::Daemon,
        "aetherd starting ({} {})",
        aether_common::OS_NAME,
        aether_common::OS_VERSION
    );

    let cfg = match aether_config::Config::load_or_default(&config_path) {
        Ok(c) => c,
        Err(e) => {
            // A bad config must not prevent boot: fall back to defaults but
            // make the problem extremely visible.
            aether_logging::error!(
                ComponentId::Config,
                "configuration rejected ({}), falling back to defaults",
                e.full_message()
            );
            aether_config::Config::default()
        }
    };

    let _ = foreground;
    match daemon::Daemon::new(cfg) {
        Ok(d) => {
            if let Err(e) = d.run() {
                aether_logging::error!(ComponentId::Daemon, "fatal: {}", e.full_message());
                return ExitCode::FAILURE;
            }
        }
        Err(e) => {
            aether_logging::error!(ComponentId::Daemon, "startup failed: {}", e.full_message());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn print_help() {
    println!(
        "\
aetherd {ver} - Aether-EdgeOS system daemon

USAGE:
    aetherd [OPTIONS]

OPTIONS:
    -c, --config <PATH>     Configuration file (default: {cfg})
    -f, --foreground        Run in the foreground (no daemonise)
        --log-level <LVL>   error|warn|info|debug|trace
        --dump-config       Print the effective configuration and exit
    -V, --version           Print version and exit
    -h, --help              Print this help and exit

SOCKET:
    {sock}  (mode 0660, group-owned; privileged requests require uid 0)
",
        ver = aether_common::OS_VERSION,
        cfg = aether_config::DEFAULT_PATH,
        sock = aether_common::CONTROL_SOCKET
    );
}
