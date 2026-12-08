//! Application state and event handling. No rendering happens here, which
//! makes every transition unit-testable without a terminal.

use std::collections::BTreeMap;

use aether_common::ServiceName;
use aether_ipc::protocol::{parse_fields, Fields};

/// The eight pages required by AEOS-002-E.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Page {
    /// System overview.
    #[default]
    Dashboard,
    /// Device inventory.
    Devices,
    /// Process list and control.
    Processes,
    /// Service supervision.
    Services,
    /// Network interfaces.
    Network,
    /// Disks and filesystems.
    Storage,
    /// Settings and logs.
    Settings,
    /// Robotics extension point (honest placeholder).
    Robotics,
}

impl Page {
    /// All pages in tab order.
    pub const ALL: [Page; 8] = [
        Self::Dashboard,
        Self::Devices,
        Self::Processes,
        Self::Services,
        Self::Network,
        Self::Storage,
        Self::Settings,
        Self::Robotics,
    ];

    /// Tab title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Devices => "Devices",
            Self::Processes => "Processes",
            Self::Services => "Services",
            Self::Network => "Network",
            Self::Storage => "Storage",
            Self::Settings => "Settings",
            Self::Robotics => "Robotics",
        }
    }

    /// Stable identifier used for `tui.start_page` in the config file.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Devices => "devices",
            Self::Processes => "processes",
            Self::Services => "services",
            Self::Network => "network",
            Self::Storage => "storage",
            Self::Settings => "settings",
            Self::Robotics => "robotics",
        }
    }

    /// Parses a slug; returns `Dashboard` for anything unrecognised.
    #[must_use]
    pub fn from_slug(s: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|p| p.slug() == s.to_ascii_lowercase())
            .unwrap_or(Self::Dashboard)
    }

    /// Index in the tab strip.
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
}

/// A parsed row of the service list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceRow {
    /// Unit name.
    pub name: String,
    /// State label.
    pub state: String,
    /// Pid, or `-`.
    pub pid: String,
    /// Restart count.
    pub restarts: u32,
    /// Detail text.
    pub detail: String,
}

/// A parsed process row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRow {
    /// Pid.
    pub pid: u32,
    /// Command name.
    pub name: String,
    /// State char.
    pub state: char,
    /// Rss in KiB.
    pub rss_kib: u64,
    /// Owner uid.
    pub uid: u32,
}

/// Generic `key=value` record list used by the simpler pages.
pub type Records = Vec<BTreeMap<String, String>>;

/// An action the UI wants the worker thread to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Fetch a method and store the result under `target`.
    Fetch {
        /// Logical cache key.
        target: DataKey,
        /// IPC method to call.
        method: aether_ipc::Method,
    },
    /// Service lifecycle action.
    ServiceOp {
        /// Operation.
        op: ServiceOp,
        /// Unit name.
        name: ServiceName,
    },
    /// Quit the UI.
    Quit,
}

/// Service lifecycle operations available from the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceOp {
    /// Start.
    Start,
    /// Stop.
    Stop,
    /// Restart.
    Restart,
}

/// Which cached dataset a reply belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DataKey {
    /// Daemon/OS info.
    Info,
    /// System snapshot.
    Snapshot,
    /// Process list.
    Processes,
    /// Device list.
    Devices,
    /// Network list.
    Network,
    /// Storage list.
    Storage,
    /// Service list.
    Services,
    /// Settings.
    Settings,
    /// Log tail.
    Logs,
}

impl DataKey {
    /// The refresh interval category, in milliseconds. `None` means "only on
    /// demand". Keeping per-key intervals avoids re-fetching static data
    /// (devices, settings) at the same rate as volatile data (CPU).
    #[must_use]
    pub const fn refresh_ms(self) -> Option<u64> {
        match self {
            // Volatile: refresh at ~1 Hz, matching the daemon sample rate.
            Self::Snapshot => Some(1000),
            Self::Processes => Some(2000),
            Self::Services => Some(1500),
            Self::Logs => Some(2000),
            // Effectively static.
            Self::Info => Some(5000),
            Self::Devices => Some(5000),
            Self::Network => Some(3000),
            Self::Storage => Some(3000),
            Self::Settings => None,
        }
    }
}

/// Everything the UI needs to draw.
#[derive(Debug, Default)]
pub struct App {
    /// Current page.
    pub page: Page,
    /// Whether the app should exit.
    pub should_quit: bool,
    /// Connection status shown in the footer.
    pub connected: bool,
    /// Last error shown in the footer.
    pub last_error: Option<String>,
    /// Raw payloads by key.
    pub data: BTreeMap<DataKey, String>,
    /// Selected row per page (for list pages).
    pub selected: BTreeMap<Page, usize>,
    /// Services parsed from the last reply.
    pub services: Vec<ServiceRow>,
    /// Processes parsed from the last reply.
    pub processes: Vec<ProcessRow>,
    /// Generic record lists.
    pub devices: Records,
    /// Network records.
    pub network: Records,
    /// Storage records.
    pub storage: Records,
    /// Log records.
    pub logs: Records,
    /// Snapshot fields.
    pub snapshot: Fields,
    /// Info fields.
    pub info: Fields,
    /// Settings fields.
    pub settings: Fields,
    /// Status line message (e.g. result of a service action).
    pub status: Option<String>,
    /// Number of frames rendered (test/diagnostic).
    pub frames: u64,
    /// Number of data updates applied (used to decide whether to redraw).
    pub updates: u64,
}

impl App {
    /// Creates the app on the requested start page.
    #[must_use]
    pub fn new(start_page: &str) -> Self {
        Self { page: Page::from_slug(start_page), ..Self::default() }
    }

    /// Moves to the next page.
    pub fn next_page(&mut self) {
        let i = self.page.index();
        self.page = Page::ALL[(i + 1) % Page::ALL.len()];
    }

    /// Moves to the previous page.
    pub fn prev_page(&mut self) {
        let i = self.page.index();
        self.page = Page::ALL[(i + Page::ALL.len() - 1) % Page::ALL.len()];
    }

    /// Selects the page shown in the Nth tab (1-based digit shortcuts).
    pub fn goto_tab(&mut self, one_based: usize) {
        if one_based >= 1 && one_based <= Page::ALL.len() {
            self.page = Page::ALL[one_based - 1];
        }
    }

    /// Row count of the current page's list.
    #[must_use]
    pub fn row_count(&self) -> usize {
        match self.page {
            Page::Processes => self.processes.len(),
            Page::Services => self.services.len(),
            Page::Devices => self.devices.len(),
            Page::Network => self.network.len(),
            Page::Storage => self.storage.len(),
            Page::Settings => self.logs.len(),
            Page::Dashboard | Page::Robotics => 0,
        }
    }

    /// Currently selected index on the current page.
    #[must_use]
    pub fn sel(&self) -> usize {
        *self.selected.get(&self.page).unwrap_or(&0)
    }

    /// Moves the selection down by one, clamped to the available rows.
    pub fn select_down(&mut self) {
        let n = self.row_count();
        if n == 0 {
            return;
        }
        let cur = self.sel();
        self.selected.insert(self.page, (cur + 1).min(n - 1));
    }

    /// Moves the selection up by one.
    pub fn select_up(&mut self) {
        let cur = self.sel();
        self.selected.insert(self.page, cur.saturating_sub(1));
    }

    /// Applies a successful reply.
    pub fn apply_reply(&mut self, key: DataKey, payload: &str) {
        self.data.insert(key, payload.to_owned());
        self.updates += 1;
        self.connected = true;
        match key {
            DataKey::Info => self.info = parse_fields(payload).unwrap_or_default(),
            DataKey::Snapshot => self.snapshot = parse_fields(payload).unwrap_or_default(),
            DataKey::Settings => self.settings = parse_fields(payload).unwrap_or_default(),
            DataKey::Processes => self.processes = parse_processes(payload),
            DataKey::Services => self.services = parse_services(payload),
            DataKey::Devices => self.devices = parse_records(payload, "dev"),
            DataKey::Network => self.network = parse_records(payload, "iface"),
            DataKey::Storage => self.storage = parse_records(payload, "blk"),
            DataKey::Logs => self.logs = parse_records(payload, "log"),
        }
        // Keep the selection valid after the list shrank.
        let n = self.row_count();
        let cur = self.sel();
        if n > 0 && cur >= n {
            self.selected.insert(self.page, n - 1);
        }
    }

    /// Applies a reply that is not tied to a data key (action confirmations).
    pub fn apply_action_result(&mut self, payload: &str) {
        let f = parse_fields(payload).unwrap_or_default();
        let result = f.get("result").cloned().unwrap_or_else(|| "ok".into());
        let svc = f.get("service").cloned().unwrap_or_default();
        self.status = Some(format!("service {svc} {result}"));
        self.connected = true;
        self.updates += 1;
    }

    /// Records a connection or request failure.
    pub fn apply_error(&mut self, msg: impl Into<String>) {
        self.last_error = Some(msg.into());
        self.connected = false;
        self.updates += 1;
    }

    /// Returns the selected service name, if the Services page has a row.
    #[must_use]
    pub fn selected_service(&self) -> Option<ServiceName> {
        self.services
            .get(self.sel())
            .and_then(|r| ServiceName::new(&r.name).ok())
    }

    /// Handles a key press, returning an action to perform (if any).
    ///
    /// Keys are intentionally uniform across pages so navigation is learnable:
    /// `Tab`/`Shift-Tab` and `Left`/`Right` change page, `Up`/`Down` move the
    /// selection, `Enter` acts on the selection, `Esc` quits, `q` quits.
    pub fn on_key(&mut self, key: Key) -> Option<Action> {
        match key {
            Key::TabNext | Key::PageDown => self.next_page(),
            Key::TabPrev | Key::PageUp => self.prev_page(),
            Key::Up => self.select_up(),
            Key::Down => self.select_down(),
            Key::Digit(n) => self.goto_tab(n),
            Key::Enter => {
                if self.page == Page::Services {
                    if let Some(name) = self.selected_service() {
                        return Some(Action::ServiceOp { op: ServiceOp::Restart, name });
                    }
                }
            }
            Key::Char('s') if self.page == Page::Services => {
                if let Some(name) = self.selected_service() {
                    return Some(Action::ServiceOp { op: ServiceOp::Start, name });
                }
            }
            Key::Char('x') if self.page == Page::Services => {
                if let Some(name) = self.selected_service() {
                    return Some(Action::ServiceOp { op: ServiceOp::Stop, name });
                }
            }
            Key::Char('r') => {
                // Manual refresh of the current page.
                if let Some((k, m)) = self.page_method(self.page) {
                    return Some(Action::Fetch { target: k, method: m });
                }
            }
            Key::Quit => {
                self.should_quit = true;
                return Some(Action::Quit);
            }
            _ => {}
        }
        None
    }

    /// The primary data source for a page.
    #[must_use]
    pub fn page_method(&self, page: Page) -> Option<(DataKey, aether_ipc::Method)> {
        let m = match page {
            Page::Dashboard => (DataKey::Snapshot, aether_ipc::Method::SystemSnapshot),
            Page::Devices => (DataKey::Devices, aether_ipc::Method::DeviceList),
            Page::Processes => (DataKey::Processes, aether_ipc::Method::ProcessList),
            Page::Services => (DataKey::Services, aether_ipc::Method::ServiceList),
            Page::Network => (DataKey::Network, aether_ipc::Method::NetworkList),
            Page::Storage => (DataKey::Storage, aether_ipc::Method::StorageList),
            Page::Settings => (DataKey::Logs, aether_ipc::Method::LogTail(64)),
            Page::Robotics => return None,
        };
        Some(m)
    }

    /// The full set of datasets the UI wants refreshed over time.
    #[must_use]
    pub fn refresh_targets() -> Vec<(DataKey, aether_ipc::Method)> {
        vec![
            (DataKey::Info, aether_ipc::Method::Info),
            (DataKey::Snapshot, aether_ipc::Method::SystemSnapshot),
            (DataKey::Services, aether_ipc::Method::ServiceList),
            (DataKey::Processes, aether_ipc::Method::ProcessList),
            (DataKey::Devices, aether_ipc::Method::DeviceList),
            (DataKey::Network, aether_ipc::Method::NetworkList),
            (DataKey::Storage, aether_ipc::Method::StorageList),
            (DataKey::Logs, aether_ipc::Method::LogTail(64)),
        ]
    }
}

/// A decoded key press, independent of crossterm so tests need no terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Tab / Right arrow.
    TabNext,
    /// Shift-Tab / Left arrow.
    TabPrev,
    /// Page down.
    PageDown,
    /// Page up.
    PageUp,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Enter.
    Enter,
    /// Digit 1..=8.
    Digit(usize),
    /// A plain character key.
    Char(char),
    /// Escape.
    Esc,
    /// Quit (`q` / Ctrl-C).
    Quit,
}

fn parse_records(payload: &str, tag: &str) -> Records {
    let mut out = Vec::new();
    for line in payload.lines() {
        let Some(rest) = line.strip_prefix(tag) else { continue };
        let rest = rest.trim_start_matches('\t');
        let mut map = BTreeMap::new();
        for tok in rest.split_whitespace() {
            if let Some((k, v)) = tok.split_once('=') {
                map.insert(k.to_owned(), aether_ipc::protocol::unescape(v));
            }
        }
        if !map.is_empty() {
            out.push(map);
        }
    }
    out
}

fn parse_services(payload: &str) -> Vec<ServiceRow> {
    parse_records(payload, "svc")
        .into_iter()
        .map(|m| ServiceRow {
            name: m.get("name").cloned().unwrap_or_default(),
            state: m.get("state").cloned().unwrap_or_default(),
            pid: m.get("pid").cloned().unwrap_or_else(|| "-".into()),
            restarts: m.get("restarts").and_then(|v| v.parse().ok()).unwrap_or(0),
            detail: m.get("detail").cloned().unwrap_or_default(),
        })
        .collect()
}

fn parse_processes(payload: &str) -> Vec<ProcessRow> {
    parse_records(payload, "proc")
        .into_iter()
        .map(|m| ProcessRow {
            pid: m.get("pid").and_then(|v| v.parse().ok()).unwrap_or(0),
            name: m.get("name").cloned().unwrap_or_default(),
            state: m
                .get("state")
                .and_then(|s| s.chars().next())
                .unwrap_or('?'),
            rss_kib: m.get("rss_kib").and_then(|v| v.parse().ok()).unwrap_or(0),
            uid: m.get("uid").and_then(|v| v.parse().ok()).unwrap_or(0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_ipc::protocol::escape;

    #[test]
    fn eight_pages_in_order() {
        assert_eq!(Page::ALL.len(), 8);
        assert_eq!(Page::ALL[0], Page::Dashboard);
        assert_eq!(Page::ALL[7], Page::Robotics);
    }

    #[test]
    fn page_cycling_wraps() {
        let mut a = App::new("dashboard");
        for _ in 0..8 {
            a.next_page();
        }
        assert_eq!(a.page, Page::Dashboard);
        a.prev_page();
        assert_eq!(a.page, Page::Robotics);
    }

    #[test]
    fn digit_shortcuts_select_pages() {
        let mut a = App::new("dashboard");
        a.on_key(Key::Digit(5));
        assert_eq!(a.page, Page::Network);
        a.on_key(Key::Digit(9)); // out of range: ignored
        assert_eq!(a.page, Page::Network);
    }

    #[test]
    fn start_page_from_config() {
        assert_eq!(App::new("storage").page, Page::Storage);
        assert_eq!(App::new("nonexistent").page, Page::Dashboard);
    }

    #[test]
    fn quit_key_sets_flag_and_returns_quit() {
        let mut a = App::new("dashboard");
        assert_eq!(a.on_key(Key::Quit), Some(Action::Quit));
        assert!(a.should_quit);
    }

    #[test]
    fn selection_is_clamped() {
        let mut a = App::new("services");
        a.apply_reply(
            DataKey::Services,
            &format!(
                "count=2\nsvc\tname=a state=running pid=1 restarts=0 last_exit=- detail=\nsvc\tname=b state=stopped pid=- restarts=0 last_exit=- detail={}\n",
                escape("why")
            ),
        );
        assert_eq!(a.services.len(), 2);
        a.select_down();
        a.select_down();
        a.select_down();
        assert_eq!(a.sel(), 1, "selection must not run past the last row");
        for _ in 0..5 {
            a.select_up();
        }
        assert_eq!(a.sel(), 0);
    }

    #[test]
    fn enter_on_services_produces_restart_action() {
        let mut a = App::new("services");
        a.apply_reply(
            DataKey::Services,
            "count=1\nsvc\tname=aetherd state=running pid=1 restarts=0 last_exit=- detail=\n",
        );
        let act = a.on_key(Key::Enter);
        assert!(matches!(act, Some(Action::ServiceOp { op: ServiceOp::Restart, .. })));
        let act = a.on_key(Key::Char('s'));
        assert!(matches!(act, Some(Action::ServiceOp { op: ServiceOp::Start, .. })));
        let act = a.on_key(Key::Char('x'));
        assert!(matches!(act, Some(Action::ServiceOp { op: ServiceOp::Stop, .. })));
    }

    #[test]
    fn enter_on_non_service_page_does_nothing() {
        let mut a = App::new("dashboard");
        assert_eq!(a.on_key(Key::Enter), None);
    }

    #[test]
    fn reply_parsing_populates_models() {
        let mut a = App::new("dashboard");
        a.apply_reply(DataKey::Snapshot, "cpu_measured=true\ncpu_busy_pct=12.5\ncpus=2\n");
        assert_eq!(a.snapshot.get("cpu_busy_pct").map(String::as_str), Some("12.5"));

        a.apply_reply(
            DataKey::Processes,
            "count=1\nproc\tpid=10 ppid=1 state=S uid=0 rss_kib=512 name=init\n",
        );
        assert_eq!(a.processes.len(), 1);
        assert_eq!(a.processes[0].name, "init");
        assert_eq!(a.processes[0].state, 'S');
    }

    #[test]
    fn updates_counter_marks_state_changes() {
        let mut a = App::new("dashboard");
        let before = a.updates;
        a.apply_reply(DataKey::Info, "name=x\n");
        assert_eq!(a.updates, before + 1, "an update must be observable for redraw decisions");
    }

    #[test]
    fn selection_revalidates_after_list_shrinks() {
        let mut a = App::new("processes");
        let many: String = (0..5)
            .map(|i| format!("proc\tpid={i} ppid=0 state=S uid=0 rss_kib=1 name=p{i}\n"))
            .collect();
        a.apply_reply(DataKey::Processes, &many);
        for _ in 0..4 {
            a.select_down();
        }
        assert_eq!(a.sel(), 4);
        a.apply_reply(DataKey::Processes, "count=1\nproc\tpid=1 ppid=0 state=S uid=0 rss_kib=1 name=p\n");
        assert!(a.sel() < a.row_count(), "selection must be clamped after shrink");
    }

    #[test]
    fn refresh_intervals_are_low_frequency() {
        for key in [DataKey::Snapshot, DataKey::Processes, DataKey::Services, DataKey::Logs] {
            let ms = key.refresh_ms().expect("volatile keys have intervals");
            assert!(ms >= 500, "{key:?} refreshes too fast ({ms}ms)");
        }
    }

    #[test]
    fn robotics_page_has_no_fake_data_source() {
        let a = App::new("robotics");
        assert!(
            a.page_method(Page::Robotics).is_none(),
            "the Robotics placeholder must not pretend to have a data source"
        );
    }
}
