//! Rendering. Pure function of `&App` -> frame, so it is deterministic and
//! testable with ratatui's `TestBackend`.
//!
//! Ratatui's double buffering means only cells that changed since the previous
//! frame are written to the terminal, which satisfies the "no full-screen
//! repaint" requirement without any manual diffing here.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState, Wrap};
use ratatui::Frame;

use crate::app::{App, Page};

/// Colour palette (kept small so 8/16-colour terminals still look right).
const STYLE_ACCENT: Style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
const STYLE_DIM: Style = Style::new().fg(Color::DarkGray);
const STYLE_OK: Style = Style::new().fg(Color::Green);
const STYLE_WARN: Style = Style::new().fg(Color::Yellow);
const STYLE_ERR: Style = Style::new().fg(Color::Red);
const STYLE_SELECTED: Style = Style::new()
    .fg(Color::Black)
    .bg(Color::Cyan)
    .add_modifier(Modifier::BOLD);

/// Draws the whole frame.
pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title bar
            Constraint::Length(1), // tabs
            Constraint::Min(3),    // body
            Constraint::Length(1), // footer
        ])
        .split(area);

    render_title(f, chunks[0], app);
    render_tabs(f, chunks[1], app);

    match app.page {
        Page::Dashboard => render_dashboard(f, chunks[2], app),
        Page::Devices => render_records(f, chunks[2], app, "Devices", &app.devices,
                                        &["class", "bus", "name", "driver"]),
        Page::Processes => render_processes(f, chunks[2], app),
        Page::Services => render_services(f, chunks[2], app),
        Page::Network => render_records(f, chunks[2], app, "Network interfaces", &app.network,
                                        &["name", "state", "mac", "driver", "rx_bytes", "tx_bytes"]),
        Page::Storage => render_records(f, chunks[2], app, "Storage", &app.storage,
                                        &["name", "kib", "fstype", "mount", "pct"]),
        Page::Settings => render_settings(f, chunks[2], app),
        Page::Robotics => render_robotics(f, chunks[2], app),
    }

    render_footer(f, chunks[3], app);
}

fn render_title(f: &mut Frame, area: Rect, app: &App) {
    let version = app.info.get("version").map(String::as_str).unwrap_or("?");
    let host = app.info.get("hostname").map(String::as_str).unwrap_or("aether-edgeos");
    let line = Line::from(vec![
        Span::styled(" Aether-EdgeOS ", STYLE_ACCENT),
        Span::styled(format!("{version} "), STYLE_DIM),
        Span::raw("— "),
        Span::styled(app.page.title(), STYLE_ACCENT),
        Span::raw("  "),
        Span::styled(host, STYLE_DIM),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

fn render_tabs(f: &mut Frame, area: Rect, app: &App) {
    let mut spans: Vec<Span> = Vec::new();
    for (i, p) in Page::ALL.iter().enumerate() {
        let label = format!(" {}:{} ", i + 1, p.title());
        if *p == app.page {
            spans.push(Span::styled(label, STYLE_SELECTED));
        } else {
            spans.push(Span::styled(label, STYLE_DIM));
        }
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let conn = if app.connected {
        Span::styled("● connected", STYLE_OK)
    } else {
        Span::styled("○ daemon unreachable", STYLE_ERR)
    };

    let mut spans = vec![
        conn,
        Span::raw("  "),
        Span::styled("Tab/←→ 1-8 pages  ↑↓ select  Enter restart  s start  x stop  r refresh  q quit",
                     STYLE_DIM),
    ];
    if let Some(st) = &app.status {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(st.clone(), STYLE_OK));
    }
    if let Some(e) = &app.last_error {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(format!("! {e}"), STYLE_ERR));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn gauge(pct: Option<f32>, width: usize) -> (String, Style) {
    let Some(p) = pct else {
        return ("[ no measurement yet ]".to_string(), STYLE_DIM);
    };
    let p = p.clamp(0.0, 100.0);
    let filled = ((p / 100.0) * width as f32).round() as usize;
    let bar: String = "█".repeat(filled.min(width)) + &"·".repeat(width.saturating_sub(filled));
    let style = if p >= 90.0 {
        STYLE_ERR
    } else if p >= 70.0 {
        STYLE_WARN
    } else {
        STYLE_OK
    };
    (format!("[{bar}] {p:5.1}%"), style)
}

fn render_dashboard(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default().borders(Borders::ALL).title(" System overview ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let s = &app.snapshot;
    let get = |k: &str| s.get(k).cloned().unwrap_or_default();

    let cpu_pct: Option<f32> = get("cpu_busy_pct").parse().ok();
    let mem_pct: Option<f32> = get("mem_used_pct").parse().ok();

    let (cpu_bar, cpu_style) = gauge(cpu_pct, 28);
    let (mem_bar, mem_style) = gauge(mem_pct, 28);

    let mem_total = get("mem_total_kib").parse::<u64>().unwrap_or(0);
    let mem_used = get("mem_used_kib").parse::<u64>().unwrap_or(0);

    let mut lines = vec![
        Line::from(vec![Span::styled("CPU    ", STYLE_ACCENT), Span::styled(cpu_bar, cpu_style)]),
        Line::from(vec![
            Span::styled("Memory ", STYLE_ACCENT),
            Span::styled(mem_bar, mem_style),
            Span::styled(
                format!("  {}/{} MiB", mem_used / 1024, mem_total / 1024),
                STYLE_DIM,
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("CPUs   ", STYLE_ACCENT),
            Span::raw(get("cpus")),
            Span::raw("    "),
            Span::styled("Load 1m ", STYLE_ACCENT),
            Span::raw(get("load1")),
            Span::raw("    "),
            Span::styled("Uptime ", STYLE_ACCENT),
            Span::raw(fmt_uptime(get("uptime_s").parse().unwrap_or(0))),
        ]),
        Line::from(""),
    ];

    // Services summary.
    let running = app.services.iter().filter(|s| s.state == "running").count();
    let failed = app.services.iter().filter(|s| s.state == "failed").count();
    lines.push(Line::from(vec![
        Span::styled("Services ", STYLE_ACCENT),
        Span::styled(format!("{running} running"), STYLE_OK),
        Span::raw("  "),
        if failed > 0 {
            Span::styled(format!("{failed} failed"), STYLE_ERR)
        } else {
            Span::styled("0 failed", STYLE_DIM)
        },
    ]));

    // CPU trend from history.
    let hist = get("cpu_history");
    if !hist.is_empty() {
        let vals: Vec<f32> = hist.split(',').filter_map(|v| v.parse().ok()).collect();
        let spark = sparkline(&vals, 48);
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("CPU trend ", STYLE_ACCENT),
            Span::styled(spark, STYLE_OK),
        ]));
    }

    if s.get("cpu_measured").map(String::as_str) == Some("false") {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "CPU usage appears after the second sample (about 1 s).",
            STYLE_DIM,
        )));
    }

    f.render_widget(Paragraph::new(lines).block(Block::default()).wrap(Wrap { trim: false }), inner);
}

fn sparkline(vals: &[f32], width: usize) -> String {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let take = vals.len().min(width);
    vals[vals.len() - take..]
        .iter()
        .map(|v| {
            let idx = ((v.clamp(0.0, 100.0) / 100.0) * 7.0).round() as usize;
            BARS[idx.min(7)]
        })
        .collect()
}

fn fmt_uptime(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if d > 0 {
        format!("{d}d {h}h {m}m")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

fn render_records(
    f: &mut Frame,
    area: Rect,
    app: &App,
    title: &str,
    records: &crate::app::Records,
    cols: &[&str],
) {
    let header = Row::new(cols.iter().map(|c| Cell::from(*c)).collect::<Vec<_>>()).style(STYLE_ACCENT);

    let rows: Vec<Row> = records
        .iter()
        .map(|r| {
            Row::new(
                cols.iter()
                    .map(|c| Cell::from(r.get(*c).cloned().unwrap_or_else(|| "-".into())))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();

    let widths: Vec<Constraint> = match cols.len() {
        4 => vec![Constraint::Length(10), Constraint::Length(10), Constraint::Length(16), Constraint::Min(10)],
        5 => vec![
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(18),
            Constraint::Length(18),
            Constraint::Length(10),
            Constraint::Min(6),
        ][..5]
            .to_vec(),
        6 => vec![
            Constraint::Length(8),
            Constraint::Length(9),
            Constraint::Length(18),
            Constraint::Length(10),
            Constraint::Length(12),
            Constraint::Min(12),
        ],
        _ => cols.iter().map(|_| Constraint::Min(8)).collect(),
    };

    let mut state = TableState::default();
    if !records.is_empty() {
        state.select(Some(app.sel().min(records.len() - 1)));
    }

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" {title} ({} entries) ", records.len())),
        )
        .row_highlight_style(STYLE_SELECTED);

    f.render_stateful_widget(table, area, &mut state);
}

fn render_processes(f: &mut Frame, area: Rect, app: &App) {
    let header = Row::new(["  PID", "STATE", "  RSS KiB", "UID", "COMMAND"])
        .style(STYLE_ACCENT);
    let rows: Vec<Row> = app
        .processes
        .iter()
        .map(|p| {
            Row::new(vec![
                Cell::from(p.pid.to_string()),
                Cell::from(p.state.to_string()),
                Cell::from(p.rss_kib.to_string()),
                Cell::from(p.uid.to_string()),
                Cell::from(p.name.clone()),
            ])
        })
        .collect();

    let mut state = TableState::default();
    if !app.processes.is_empty() {
        state.select(Some(app.sel().min(app.processes.len() - 1)));
    }
    let table = Table::new(
        rows,
        [
            Constraint::Length(7),
            Constraint::Length(6),
            Constraint::Length(10),
            Constraint::Length(6),
            Constraint::Min(12),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" Processes ({} total) ", app.processes.len())),
    )
    .row_highlight_style(STYLE_SELECTED);
    f.render_stateful_widget(table, area, &mut state);
}

fn render_services(f: &mut Frame, area: Rect, app: &App) {
    let header = Row::new(["SERVICE", "STATE", "PID", "RESTARTS", "DETAIL"]).style(STYLE_ACCENT);
    let rows: Vec<Row> = app
        .services
        .iter()
        .map(|s| {
            let style = match s.state.as_str() {
                "running" => STYLE_OK,
                "failed" => STYLE_ERR,
                "backing-off" => STYLE_WARN,
                _ => STYLE_DIM,
            };
            Row::new(vec![
                Cell::from(s.name.clone()),
                Cell::from(s.state.clone()).style(style),
                Cell::from(s.pid.clone()),
                Cell::from(s.restarts.to_string()),
                Cell::from(s.detail.clone()),
            ])
        })
        .collect();

    let mut state = TableState::default();
    if !app.services.is_empty() {
        state.select(Some(app.sel().min(app.services.len() - 1)));
    }
    let table = Table::new(
        rows,
        [
            Constraint::Min(18),
            Constraint::Length(12),
            Constraint::Length(7),
            Constraint::Length(9),
            Constraint::Min(20),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Services — Enter:restart  s:start  x:stop "),
    )
    .row_highlight_style(STYLE_SELECTED);
    f.render_stateful_widget(table, area, &mut state);
}

fn render_settings(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);

    // Effective configuration
    let cfg_lines: Vec<Line> = app
        .settings
        .iter()
        .map(|(k, v)| {
            Line::from(vec![
                Span::styled(format!("{k:<30}"), STYLE_DIM),
                Span::raw(v.clone()),
            ])
        })
        .collect();
    f.render_widget(
        Paragraph::new(cfg_lines)
            .block(Block::default().borders(Borders::ALL).title(" Effective configuration ")),
        chunks[0],
    );

    // Log tail
    let log_lines: Vec<Line> = app
        .logs
        .iter()
        .rev()
        .take(chunks[1].height.saturating_sub(2) as usize)
        .rev()
        .map(|r| {
            let level = r.get("level").cloned().unwrap_or_default();
            let style = match level.as_str() {
                "ERROR" => STYLE_ERR,
                "WARN" => STYLE_WARN,
                _ => STYLE_DIM,
            };
            Line::from(vec![
                Span::styled(format!("{:<5} ", level), style),
                Span::raw(r.get("component").cloned().unwrap_or_default()),
                Span::raw(" "),
                Span::raw(r.get("msg").cloned().unwrap_or_default()),
            ])
        })
        .collect();

    f.render_widget(
        Paragraph::new(log_lines)
            .block(Block::default().borders(Borders::ALL).title(" Recent log ")),
        chunks[1],
    );
}

fn render_robotics(f: &mut Frame, area: Rect, app: &App) {
    let lines = vec![
        Line::from(Span::styled("Robotics — reserved extension point", STYLE_ACCENT)),
        Line::from(""),
        Line::from("No robotics hardware or device driver is present in this image."),
        Line::from("This page intentionally reports no data rather than inventing"),
        Line::from("device capabilities."),
        Line::from(""),
        Line::from(Span::styled("Planned integration points (not implemented):", STYLE_DIM)),
        Line::from(vec![
            Span::styled("  · ", STYLE_DIM),
            Span::raw("CAN / serial robot bus enumeration via aether-device"),
        ]),
        Line::from(vec![
            Span::styled("  · ", STYLE_DIM),
            Span::raw("motor-controller and sensor health units in aether-runtime"),
        ]),
        Line::from(vec![
            Span::styled("  · ", STYLE_DIM),
            Span::raw("telemetry streaming as IPC events"),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            format!("Daemon reachable: {}", if app.connected { "yes" } else { "no" }),
            if app.connected { STYLE_OK } else { STYLE_ERR },
        )),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title(" Robotics "))
            .wrap(Wrap { trim: false }),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn draw(app: &App) -> String {
        let backend = TestBackend::new(120, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render(f, app)).unwrap();
        let buf = terminal.backend().buffer().clone();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn every_page_renders_without_panicking() {
        let mut app = App::new("dashboard");
        app.apply_reply(
            crate::app::DataKey::Snapshot,
            "cpu_measured=true\ncpu_busy_pct=12.5\ncpus=2\nmem_total_kib=524288\nmem_used_kib=100000\nmem_used_pct=19.1\nload1=0.10\nuptime_s=42\ncpu_history=5.0,10.0,12.5\n",
        );
        app.apply_reply(
            crate::app::DataKey::Services,
            "count=1\nsvc\tname=aetherd state=running pid=12 restarts=0 last_exit=- detail=ok\n",
        );
        app.apply_reply(
            crate::app::DataKey::Processes,
            "count=1\nproc\tpid=1 ppid=0 state=S uid=0 rss_kib=512 name=init\n",
        );
        app.apply_reply(
            crate::app::DataKey::Devices,
            "count=1\ndev\tclass=storage bus=block name=vda driver=virtio_blk modalias=x\n",
        );
        app.apply_reply(
            crate::app::DataKey::Network,
            "count=1\niface\tname=eth0 mac=52:54:00:12:34:56 state=up mtu=1500 driver=virtio_net rx_bytes=1 tx_bytes=2\n",
        );
        app.apply_reply(
            crate::app::DataKey::Storage,
            "count=1\nblk\tname=vda kib=131072 fstype=ext4 mount=/ total_kib=114000 used_kib=13000 avail_kib=92000 pct=11\n",
        );
        app.apply_reply(
            crate::app::DataKey::Logs,
            "count=1\nlog\tts=2026-01-01T00:00:00Z level=INFO component=aetherd msg=hello\n",
        );
        app.apply_reply(crate::app::DataKey::Settings, "tui.refresh_ms=500\n");
        app.apply_reply(crate::app::DataKey::Info, "version=AEOS-002\nhostname=aether-edgeos\n");

        for p in Page::ALL {
            app.page = p;
            let screen = draw(&app);
            assert!(screen.contains(p.title()), "page {} title missing", p.title());
        }
    }

    #[test]
    fn empty_state_renders_placeholder_not_zero() {
        let app = App::new("dashboard");
        let screen = draw(&app);
        assert!(
            screen.contains("no measurement yet"),
            "dashboard must show an explicit 'no measurement' state, got:\n{screen}"
        );
    }

    #[test]
    fn robotics_page_states_no_hardware() {
        let mut app = App::new("robotics");
        app.page = Page::Robotics;
        let screen = draw(&app);
        assert!(screen.contains("No robotics hardware"));
        assert!(screen.contains("not implemented"));
    }

    #[test]
    fn footer_shows_connection_state() {
        let mut app = App::new("dashboard");
        app.connected = false;
        let screen = draw(&app);
        assert!(screen.contains("daemon unreachable"));
        app.connected = true;
        let screen = draw(&app);
        assert!(screen.contains("connected"));
    }

    #[test]
    fn service_colours_distinguish_failure() {
        let mut app = App::new("services");
        app.page = Page::Services;
        app.apply_reply(
            crate::app::DataKey::Services,
            "count=2\nsvc\tname=ok state=running pid=1 restarts=0 last_exit=- detail=\nsvc\tname=bad state=failed pid=- restarts=3 last_exit=1 detail=crash\n",
        );
        let screen = draw(&app);
        assert!(screen.contains("running"));
        assert!(screen.contains("failed"));
    }

    #[test]
    fn sparkline_bounded() {
        assert_eq!(sparkline(&[], 10), "");
        let s = sparkline(&[0.0, 50.0, 100.0], 10);
        assert_eq!(s.chars().count(), 3);
    }

    #[test]
    fn uptime_formatting() {
        assert_eq!(fmt_uptime(5), "5s");
        assert_eq!(fmt_uptime(65), "1m 5s");
        assert_eq!(fmt_uptime(3700), "1h 1m");
        assert_eq!(fmt_uptime(90_000), "1d 1h 0m");
    }
}
