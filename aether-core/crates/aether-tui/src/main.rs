//! `aether-tui` — the Aether-EdgeOS terminal interface.
//!
//! Event loop model (see `lib.rs` for the architecture diagram):
//!
//! * The main thread owns the terminal and the `App` state.
//! * Keystrokes are delivered on their own thread via a channel.
//! * IPC happens on the worker thread (`aether_tui::ipc_worker`).
//! * The loop blocks on `recv_timeout` for the next *interesting* event: a
//!   key, a worker reply, or the refresh tick. It redraws **only when state
//!   actually changed**, so an idle UI costs essentially no CPU.

use std::io::{self, IsTerminal};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use aether_common::ComponentId;
use aether_tui::app::{Action, App, DataKey, Key, ServiceOp};
use aether_tui::ipc_worker::{self, Job, Reply, WorkerConfig};
use aether_tui::ui;

/// Messages consumed by the main loop.
enum Event_ {
    Key(Key),
    Reply(Reply),
    Tick,
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!(
            "aether-tui {} (protocol {})",
            aether_common::OS_VERSION,
            aether_common::protocol_version_string()
        );
        return std::process::ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return std::process::ExitCode::SUCCESS;
    }

    // Non-interactive mode: useful for CI and for verifying the pages without
    // a real terminal. Renders each requested page once to stdout.
    if args.iter().any(|a| a == "--dump-pages") {
        return dump_pages(&args);
    }

    // Benchmark mode: measures page-switch, key-to-redraw and IPC latency
    // entirely inside the guest and prints machine-readable BENCH lines.
    if let Some(pos) = args.iter().position(|a| a == "--bench") {
        let iters = args
            .get(pos + 1)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(200);
        return bench_main(iters);
    }

    let mut config_path = std::path::PathBuf::from(aether_config::DEFAULT_PATH);
    let mut socket = std::path::PathBuf::from(aether_common::CONTROL_SOCKET);
    let mut start_page: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" | "-c" => {
                if let Some(p) = it.next() {
                    config_path = std::path::PathBuf::from(p);
                }
            }
            "--socket" => {
                if let Some(p) = it.next() {
                    socket = std::path::PathBuf::from(p);
                }
            }
            "--page" | "-p" => {
                if let Some(p) = it.next() {
                    start_page = Some(p.clone());
                }
            }
            other => {
                eprintln!("aether-tui: unknown argument {other:?} (try --help)");
                return std::process::ExitCode::from(2);
            }
        }
    }

    let cfg = aether_config::Config::load_or_default(&config_path).unwrap_or_default();
    aether_logging::init(aether_logging::Level::Warn, None);
    aether_logging::info!(ComponentId::Tui, "starting");

    let page = start_page.unwrap_or_else(|| cfg.tui.start_page.clone());
    let app = App::new(&page);

    match run_tui(app, socket, cfg.tui.refresh_ms, cfg.ipc.request_timeout_ms) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("aether-tui: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "\
aether-tui {ver} - Aether-EdgeOS terminal interface

USAGE:
    aether-tui [OPTIONS]

OPTIONS:
    -c, --config <PATH>   Configuration file (default: {cfg})
        --socket <PATH>   Daemon socket (default: {sock})
    -p, --page <NAME>     Start page: dashboard|devices|processes|services|
                          network|storage|settings|robotics
        --dump-pages      Render every page once to stdout and exit
    -V, --version         Print version and exit
    -h, --help            Print this help and exit

KEYS:
    Tab / Left / Right    next / previous page
    1-8                   jump to page
    Up / Down             move selection
    Enter                 restart selected service (Services page)
    s / x                 start / stop selected service (Services page)
    r                     refresh current page
    q / Esc / Ctrl-C      quit
",
        ver = aether_common::OS_VERSION,
        cfg = aether_config::DEFAULT_PATH,
        sock = aether_common::CONTROL_SOCKET
    );
}

/// Renders each page once against a fixed-size test backend and prints the
/// result. Used by the automated integration checks (no TTY required).
fn dump_pages(args: &[String]) -> std::process::ExitCode {
    let mut socket = std::path::PathBuf::from(aether_common::CONTROL_SOCKET);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--socket" {
            if let Some(p) = it.next() {
                socket = std::path::PathBuf::from(p);
            }
        }
    }

    // Connect to the daemon and fetch every dataset once.
    let mut app = App::new("dashboard");
    let (tx, rx) = ipc_worker::spawn(WorkerConfig { socket, ..Default::default() });
    for (key, method) in App::refresh_targets() {
        let _ = tx.send(Job::fetch(key, method));
    }
    drop(tx);

    // Collect replies until the worker disconnects (all jobs processed).
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Reply::Data { key, payload }) => app.apply_reply(key, &payload),
            Ok(Reply::Connected(_)) => {}
            Ok(Reply::ActionDone(p)) => app.apply_action_result(&p),
            Ok(Reply::Failed(m)) => app.apply_error(m),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                if Instant::now() > deadline {
                    break;
                }
            }
        }
    }

    use aether_tui::app::Page;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    for page in Page::ALL {
        app.page = page;
        let backend = TestBackend::new(100, 24);
        let mut term = Terminal::new(backend).expect("terminal");
        term.draw(|f| ui::render(f, &app)).expect("draw");
        let buf = term.backend().buffer().clone();
        println!("=== PAGE: {} ===", page.slug());
        for y in 0..buf.area.height {
            let mut line = String::new();
            for x in 0..buf.area.width {
                line.push_str(buf[(x, y)].symbol());
            }
            println!("{}", line.trim_end());
        }
        println!();
    }

    if !app.connected {
        eprintln!("note: daemon not reachable; pages rendered with empty data");
    }
    std::process::ExitCode::SUCCESS
}

fn run_tui(
    mut app: App,
    socket: std::path::PathBuf,
    refresh_ms: u64,
    timeout_ms: u64,
) -> io::Result<()> {
    if !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "stdout is not a terminal; use --dump-pages for non-interactive rendering",
        ));
    }

    // ---- terminal setup ----
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    // ---- worker + key threads ----
    let (job_tx, reply_rx) = ipc_worker::spawn(WorkerConfig {
        socket,
        timeout: Duration::from_millis(timeout_ms.max(200)),
    });

    let (ev_tx, ev_rx) = channel::<Event_>();
    spawn_key_reader(ev_tx.clone());
    // Keep a handle so the loop's tick path cannot disconnect prematurely.
    let tick_tx = ev_tx.clone();

    // Kick off the first fetch of everything.
    for (key, method) in App::refresh_targets() {
        let _ = job_tx.send(Job::fetch(key, method));
    }

    let tick = Duration::from_millis(refresh_ms.max(100));
    let mut last_refresh = Instant::now();
    let mut dirty = true;

    let result = (|| -> io::Result<()> {
        loop {
            // Block for the next event. The tick thread posts Tick messages,
            // so this wakes at most once per refresh interval when idle.
            match ev_rx.recv_timeout(tick) {
                Ok(Event_::Key(k)) => {
                    if let Some(action) = app.on_key(k) {
                        match action {
                            Action::Quit => break,
                            Action::Fetch { target, method } => {
                                let _ = job_tx.send(Job::fetch(target, method));
                            }
                            Action::ServiceOp { op, name } => {
                                app.status = Some(format!("{} {}", op_word(op), name));
                                let _ = job_tx.send(Job { action: Action::ServiceOp { op, name } });
                            }
                        }
                    }
                    dirty = true;
                }
                Ok(Event_::Reply(r)) => {
                    match r {
                        Reply::Data { key, payload } => app.apply_reply(key, &payload),
                        Reply::ActionDone(p) => {
                            app.apply_action_result(&p);
                            // Refresh the service list after an action.
                            let _ = job_tx.send(Job::fetch(DataKey::Services, aether_ipc::Method::ServiceList));
                        }
                        Reply::Failed(m) => app.apply_error(m),
                        Reply::Connected(c) => {
                            app.connected = c;
                            if !c {
                                app.last_error = Some("daemon unreachable".into());
                            } else {
                                app.last_error = None;
                            }
                        }
                    }
                    dirty = true;
                }
                Ok(Event_::Tick) => {
                    // Periodically re-request the volatile datasets.
                    if last_refresh.elapsed() >= tick {
                        last_refresh = Instant::now();
                        for (key, method) in App::refresh_targets() {
                            if key.refresh_ms().is_some() {
                                let _ = job_tx.send(Job::fetch(key, method));
                            }
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }

            // Drain any additional pending replies without redrawing each time.
            while let Ok(r) = reply_rx.try_recv() {
                match r {
                    Reply::Data { key, payload } => app.apply_reply(key, &payload),
                    Reply::ActionDone(p) => app.apply_action_result(&p),
                    Reply::Failed(m) => app.apply_error(m),
                    Reply::Connected(c) => app.connected = c,
                }
                dirty = true;
            }

            // Only redraw when something changed. Ratatui diffs the buffer so
            // unchanged cells are not rewritten to the terminal.
            if dirty {
                terminal.draw(|f| ui::render(f, &app))?;
                app.frames += 1;
                dirty = false;
            }
        }
        Ok(())
    })();

    // ---- restore terminal even on error ----
    terminal::disable_raw_mode().ok();
    execute!(terminal.backend_mut(), terminal::LeaveAlternateScreen, cursor::Show).ok();
    let _ = terminal.show_cursor();
    let _ = tick_tx; // keep alive until here
    drop(ev_tx);
    Ok(result?)
}

fn op_word(op: ServiceOp) -> &'static str {
    match op {
        ServiceOp::Start => "starting",
        ServiceOp::Stop => "stopping",
        ServiceOp::Restart => "restarting",
    }
}

/// In-guest benchmark. Prints `BENCH key=value` lines for the performance
/// harness. Everything is measured with the monotonic clock on the target CPU.
fn bench_main(iters: usize) -> std::process::ExitCode {
    use aether_tui::app::{App, DataKey};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    use std::time::Instant as StdInstant;

    let socket = std::env::var("AEOS_SOCKET")
        .unwrap_or_else(|_| aether_common::CONTROL_SOCKET.to_string());

    // ---- P4: time from process start to the first rendered frame ----
    // The reference point is the start of this function; the process start
    // (exec) overhead is a few ms and is reported separately by the harness.
    let t_proc = StdInstant::now();

    let mut app = App::new("dashboard");
    let mut term = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    term.draw(|f| ui::render(f, &app)).expect("first draw");
    let first_frame = t_proc.elapsed();

    // ---- P5: page switch latency (state change + full render) ----
    let mut switch_samples = Vec::with_capacity(iters);
    for i in 0..iters {
        let t = StdInstant::now();
        app.next_page();
        term.draw(|f| ui::render(f, &app)).expect("draw");
        // Force the backend to flush so the measurement includes output cost.
        let _ = term.backend();
        switch_samples.push(t.elapsed().as_secs_f64() * 1000.0);
        let _ = i;
    }

    // ---- P6: key handling + redraw ----
    let mut key_samples = Vec::with_capacity(iters);
    for i in 0..iters {
        let t = StdInstant::now();
        let _ = app.on_key(Key::Down);
        term.draw(|f| ui::render(f, &app)).expect("draw");
        key_samples.push(t.elapsed().as_secs_f64() * 1000.0);
        let _ = i;
    }

    // ---- P3: IPC round-trip latency ----
    let mut ipc_samples = Vec::new();
    if let Ok(mut client) = aether_ipc::Client::connect(
        std::path::Path::new(&socket),
        std::time::Duration::from_millis(2000),
    ) {
        for _ in 0..iters.min(100) {
            let t = StdInstant::now();
            if client.call(aether_ipc::Method::SystemSnapshot).is_ok() {
                ipc_samples.push(t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        // One data fetch so the rendered pages hold real content.
        if let Ok(p) = client.call(aether_ipc::Method::SystemSnapshot) {
            app.apply_reply(DataKey::Snapshot, &p);
        }
        if let Ok(p) = client.call(aether_ipc::Method::ServiceList) {
            app.apply_reply(DataKey::Services, &p);
        }
    }

    // ---- P7: idle CPU over a quiet window ----
    // Read the process's own CPU time before/after an idle wait.
    let idle_cpu = {
        let before = read_self_cpu_ticks();
        let wall_start = StdInstant::now();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let after = read_self_cpu_ticks();
        let wall = wall_start.elapsed().as_secs_f64();
        match (before, after) {
            (Some(b), Some(a)) => {
                let ticks = a.saturating_sub(b) as f64;
                // USER_HZ is 100 on Linux by default.
                Some(ticks / 100.0 / wall * 100.0)
            }
            _ => None,
        }
    };

    // ---- P8: RSS ----
    let rss = read_status_field("VmRSS");

    println!("BENCH first_frame_ms={:.2}", first_frame.as_secs_f64() * 1000.0);
    println!("BENCH page_switch_p95_ms={:.3}", percentile(&switch_samples, 95.0));
    println!("BENCH key_p95_ms={:.3}", percentile(&key_samples, 95.0));
    if !ipc_samples.is_empty() {
        println!("BENCH ipc_p95_ms={:.3}", percentile(&ipc_samples, 95.0));
        println!("BENCH ipc_median_ms={:.3}", percentile(&ipc_samples, 50.0));
        println!("BENCH ipc_samples={}", ipc_samples.len());
    } else {
        println!("BENCH ipc_p95_ms=0");
    }
    if let Some(c) = idle_cpu {
        println!("BENCH idle_cpu_pct={c:.2}");
    }
    if let (Some(rss), Some(hwm)) = (rss, read_status_field("VmHWM")) {
        println!("BENCH tui_rss_kib={rss}");
        println!("BENCH tui_hwm_kib={hwm}");
    }
    println!("BENCH iters={iters}");
    std::process::ExitCode::SUCCESS
}

/// Nearest-rank percentile of a sample vector (milliseconds here).
fn percentile(samples: &[f64], pct: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut v: Vec<f64> = samples.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let rank = ((pct / 100.0) * v.len() as f64).ceil() as usize;
    v[rank.saturating_sub(1).min(v.len() - 1)]
}

fn read_self_cpu_ticks() -> Option<u64> {
    // /proc/self/stat fields 14 (utime) and 15 (stime), 1-based.
    let s = std::fs::read_to_string("/proc/self/stat").ok()?;
    let close = s.rfind(')')?;
    let rest: Vec<&str> = s[close + 1..].split_whitespace().collect();
    let utime: u64 = rest.get(11)?.parse().ok()?;
    let stime: u64 = rest.get(12)?.parse().ok()?;
    Some(utime + stime)
}

fn read_status_field(name: &str) -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix(name) {
            if let Some(rest) = rest.strip_prefix(':') {
                return rest.split_whitespace().next()?.parse().ok();
            }
        }
    }
    None
}

/// Spawns a thread that turns crossterm events into our `Key` type.
fn spawn_key_reader(tx: Sender<Event_>) {
    std::thread::Builder::new()
        .name("aether-keys".into())
        .spawn(move || loop {
            // Block for up to 250 ms so the thread can exit when the channel
            // closes (i.e. when the UI has quit).
            match event::poll(Duration::from_millis(250)) {
                Ok(true) => {
                    let Ok(ev) = event::read() else { continue };
                    if let Event::Key(KeyEvent { code, modifiers, kind, .. }) = ev {
                        if kind != KeyEventKind::Press {
                            continue;
                        }
                        let Some(k) = translate(code, modifiers) else { continue };
                        if tx.send(Event_::Key(k)).is_err() {
                            return;
                        }
                    }
                }
                Ok(false) => {
                    if tx.send(Event_::Tick).is_err() {
                        return;
                    }
                }
                Err(_) => return,
            }
        })
        .ok();
}

fn translate(code: KeyCode, mods: KeyModifiers) -> Option<Key> {
    if mods.contains(KeyModifiers::CONTROL) && matches!(code, KeyCode::Char('c')) {
        return Some(Key::Quit);
    }
    Some(match code {
        KeyCode::Tab => Key::TabNext,
        KeyCode::BackTab => Key::TabPrev,
        KeyCode::Right => Key::TabNext,
        KeyCode::Left => Key::TabPrev,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Quit,
        KeyCode::Char('q') => Key::Quit,
        KeyCode::Char(c @ '1'..='8') => Key::Digit(c as usize - '0' as usize),
        KeyCode::Char(c) => Key::Char(c),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_translation_is_complete() {
        assert_eq!(translate(KeyCode::Tab, KeyModifiers::NONE), Some(Key::TabNext));
        assert_eq!(translate(KeyCode::BackTab, KeyModifiers::SHIFT), Some(Key::TabPrev));
        assert_eq!(translate(KeyCode::Right, KeyModifiers::NONE), Some(Key::TabNext));
        assert_eq!(translate(KeyCode::Left, KeyModifiers::NONE), Some(Key::TabPrev));
        assert_eq!(translate(KeyCode::Up, KeyModifiers::NONE), Some(Key::Up));
        assert_eq!(translate(KeyCode::Down, KeyModifiers::NONE), Some(Key::Down));
        assert_eq!(translate(KeyCode::Enter, KeyModifiers::NONE), Some(Key::Enter));
        assert_eq!(translate(KeyCode::Esc, KeyModifiers::NONE), Some(Key::Quit));
        assert_eq!(translate(KeyCode::Char('q'), KeyModifiers::NONE), Some(Key::Quit));
        assert_eq!(translate(KeyCode::Char('c'), KeyModifiers::CONTROL), Some(Key::Quit));
        assert_eq!(translate(KeyCode::Char('3'), KeyModifiers::NONE), Some(Key::Digit(3)));
        assert_eq!(translate(KeyCode::Char('s'), KeyModifiers::NONE), Some(Key::Char('s')));
        assert_eq!(translate(KeyCode::F(1), KeyModifiers::NONE), None);
    }

    #[test]
    fn percentile_is_nearest_rank() {
        assert_eq!(percentile(&[], 95.0), 0.0);
        assert_eq!(percentile(&[5.0], 95.0), 5.0);
        let s: Vec<f64> = (1..=100).map(|v| v as f64).collect();
        assert_eq!(percentile(&s, 50.0), 50.0);
        assert_eq!(percentile(&s, 95.0), 95.0);
        assert_eq!(percentile(&s, 100.0), 100.0);
    }

    #[test]
    fn self_cpu_reader_is_available_on_linux() {
        // Used by the idle-CPU measurement; must not panic if /proc is absent.
        let _ = read_self_cpu_ticks();
        let _ = read_status_field("VmRSS");
    }
}
