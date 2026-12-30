pub mod api_client;
pub mod input;
pub mod screens;

use std::{
    collections::VecDeque,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::Context;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Tabs, Wrap},
};
use screens::{actions::ActionFormState, log::LogScroll};
use tank_core::{PlayerAction, SaveFile, TankSnapshot};

use api_client::ApiClient;

pub const AUTO_ADVANCE_INTERVAL: Duration = Duration::from_millis(150);
const STATUS_TTL: Duration = Duration::from_secs(4);
const HISTORY_CAPACITY: usize = 96;
/// The API gives and takes up to 2 MiB of compact JSON. This program writes it with line breaks and indents,
/// which take up to eight times that.
const MAX_SAVE_BYTES: u64 = 16 * 1024 * 1024;

/// Text of a file or a server. A control character would reach the terminal as a command. It is spelled out, so that
/// two names that differ only there still differ, also from one that has the spelling as its text.
fn printable(text: &str) -> String {
    let spell = |c: char| match c {
        '\\' => r"\\".into(),
        c if c.is_control() => c.escape_unicode().to_string(),
        c => c.into(),
    };
    text.chars().map(spell).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Chemistry,
    Biology,
    Actions,
    Log,
}

impl Screen {
    pub const ALL: [Self; 5] = [
        Self::Overview,
        Self::Chemistry,
        Self::Biology,
        Self::Actions,
        Self::Log,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "1 Overview",
            Self::Chemistry => "2 Chemistry",
            Self::Biology => "3 Biology",
            Self::Actions => "4 Actions",
            Self::Log => "5 Log",
        }
    }

    pub fn next(self) -> Self {
        let index = (self.index() + 1) % Self::ALL.len();
        Self::ALL[index]
    }

    pub fn from_digit(digit: char) -> Option<Self> {
        match digit {
            '1' => Some(Self::Overview),
            '2' => Some(Self::Chemistry),
            '3' => Some(Self::Biology),
            '4' => Some(Self::Actions),
            '5' => Some(Self::Log),
            _ => None,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Overview => 0,
            Self::Chemistry => 1,
            Self::Biology => 2,
            Self::Actions => 3,
            Self::Log => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TankSizePreset {
    pub label: &'static str,
    pub size_scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FillPreset {
    pub label: &'static str,
    pub fill_ratio: f64,
}

pub const TANK_SIZE_PRESETS: [TankSizePreset; 3] = [
    TankSizePreset {
        label: "Compact",
        size_scale: 0.8,
    },
    TankSizePreset {
        label: "Baseline",
        size_scale: 1.0,
    },
    TankSizePreset {
        label: "Large",
        size_scale: 1.25,
    },
];

pub const FILL_PRESETS: [FillPreset; 3] = [
    FillPreset {
        label: "75%",
        fill_ratio: 0.75,
    },
    FillPreset {
        label: "90%",
        fill_ratio: 0.9,
    },
    FillPreset {
        label: "100%",
        fill_ratio: 1.0,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub text: String,
    pub level: StatusLevel,
    expires_at: Instant,
}

#[derive(Debug, Clone)]
pub struct TuiApp {
    pub active_screen: Screen,
    pub api: ApiClient,
    pub snapshot: TankSnapshot,
    pub auto_advance: bool,
    pub status_message: Option<StatusMessage>,
    pub action_form: ActionFormState,
    pub save_file_path: PathBuf,
    /// What the file held when this session loaded or wrote it, as long as its tank is the one that runs.
    known_save: Option<Vec<u8>>,
    /// The care that waited in this tank when it was last looked at. More may join it until the hour runs.
    waiting: Vec<PlayerAction>,
    /// What the file holds that the next key may overwrite, if it is `y`, and `swaps` as it stood then.
    asks_to_overwrite: Option<(Vec<u8>, u32)>,
    /// How often another tank has come to the server.
    swaps: u32,
    pub scenario_label: String,
    snapshot_history: VecDeque<TankSnapshot>,
    log_scroll: LogScroll,
}

impl TuiApp {
    pub fn new(
        api: ApiClient,
        initial_snapshot: TankSnapshot,
        save_file_path: PathBuf,
        scenario_label: impl Into<String>,
        source_water_ids: Vec<String>,
    ) -> Self {
        let mut snapshot_history = VecDeque::with_capacity(HISTORY_CAPACITY);
        snapshot_history.push_back(initial_snapshot.clone());

        Self {
            active_screen: Screen::Overview,
            api,
            snapshot: initial_snapshot,
            auto_advance: false,
            status_message: None,
            action_form: ActionFormState::new(source_water_ids),
            save_file_path,
            known_save: None,
            waiting: Vec::new(),
            asks_to_overwrite: None,
            swaps: 0,
            scenario_label: scenario_label.into(),
            snapshot_history,
            log_scroll: LogScroll::default(),
        }
    }

    pub fn set_screen(&mut self, screen: Screen) {
        self.active_screen = screen;
    }

    pub fn next_screen(&mut self) {
        self.active_screen = self.active_screen.next();
    }

    pub fn toggle_auto_advance(&mut self) {
        self.auto_advance = !self.auto_advance;
        let state = if self.auto_advance {
            "enabled"
        } else {
            "paused"
        };
        self.set_status(StatusLevel::Info, format!("Auto-advance {state}"));
    }

    pub fn apply_action(&mut self, action: PlayerAction) {
        match self.api.apply_action(&action) {
            Ok(()) => {
                self.set_status(StatusLevel::Info, format!("Queued action: {action:?}"));
            }
            Err(error) => {
                self.set_status(StatusLevel::Error, format!("Action rejected: {error:#}"));
            }
        }
    }

    pub fn step_hours(&mut self, hours: u32) {
        let save = self.api.get_save().ok();
        let stepped = self.look_for_another_tank(save.as_ref());
        match stepped.and_then(|()| self.api.step_hours(hours)) {
            Ok(snapshot) => {
                self.waiting.clear();
                self.show_snapshot(snapshot);
                let label = match hours {
                    1 => "Stepped 1 hour".to_string(),
                    24 => "Stepped 1 day".to_string(),
                    168 => "Stepped 1 week".to_string(),
                    _ => format!("Stepped {hours} hours"),
                };
                self.set_status(StatusLevel::Info, label);
            }
            Err(error) => {
                self.set_status(StatusLevel::Error, format!("Step failed: {error:#}"));
            }
        }
    }

    /// Another program may have put another tank on the server. Then the file is not known to hold this one, and a yes
    /// was not meant for it. `save` is the tank as it was fetched just before.
    fn look_for_another_tank(&mut self, save: Option<&SaveFile>) -> anyhow::Result<()> {
        let snapshot = self.api.get_snapshot()?;
        let waiting = save.map_or(&[][..], |save| &save.queued_actions);
        // Readings do not show the care that waits. If some of it is gone, this is a copy from before it.
        if snapshot != self.snapshot || !waiting.starts_with(&self.waiting) {
            self.known_save = None;
            self.swaps += 1;
        }
        self.waiting = waiting.to_vec();
        if snapshot != self.snapshot {
            self.show_snapshot(snapshot);
        }
        Ok(())
    }

    /// Save the tank. A file that may hold another tank is only replaced if it still holds what was `agreed` to go,
    /// for the tank that was there then.
    pub fn save_to_disk(&mut self, agreed: Option<(Vec<u8>, u32)>) -> anyhow::Result<()> {
        // The tank to save comes first, so that one which replaces it meanwhile is noticed. The file is not known to hold
        // that one.
        let swaps = self.swaps;
        let save = self.api.get_save().context("failed to fetch save state")?;
        self.look_for_another_tank(Some(&save))?;
        let older = self.read_save_file()?;
        if older.is_some() && older != self.known_save {
            let question = older.map(|older| (older, self.swaps));
            if question != agreed {
                self.asks_to_overwrite = question;
                return Ok(());
            }
        }
        let json = serde_json::to_vec_pretty(&save).context("failed to serialize save file")?;
        replace_file(&self.save_file_path, &json)
            .with_context(|| format!("failed to write {}", self.save_file_path.display()))?;
        self.known_save = (self.swaps == swaps).then_some(json);
        self.set_status(
            StatusLevel::Info,
            format!("Saved to {}", self.save_file_path.display()),
        );
        Ok(())
    }

    /// What the file holds, or nothing if there is none. A link that leads nowhere is an error.
    fn read_save_file(&self) -> anyhow::Result<Option<Vec<u8>>> {
        let path = &self.save_file_path;
        if fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
            return Ok(None);
        }
        let mut raw = Vec::new();
        // A year of the largest tank takes some 70 kB. Reading stops there, however long the file grows.
        fs::File::open(path)
            .and_then(|file| file.take(MAX_SAVE_BYTES + 1).read_to_end(&mut raw))
            .with_context(|| format!("failed to read {}", path.display()))?;
        Ok(Some(raw))
    }

    pub fn load_from_disk(&mut self) -> anyhow::Result<()> {
        let path = self.save_file_path.display();
        let raw = self
            .read_save_file()?
            .with_context(|| format!("there is no {path}"))?;
        anyhow::ensure!(
            raw.len() as u64 <= MAX_SAVE_BYTES,
            "{path} is larger than 16 MiB"
        );
        let save: serde_json::Value =
            serde_json::from_slice(&raw).context("failed to parse save file")?;
        let snapshot = self
            .api
            .post_load(&save)
            .context("failed to load save to API")?;
        // The file is only known to hold this tank if the care that waits in it is there too.
        let waits = save["queued_actions"].as_array().map(Vec::len);
        let now = self.api.get_save().map(|save| save.queued_actions);
        let now = now.ok().filter(|now| Some(now.len()) == waits);
        self.known_save = now.is_some().then_some(raw);
        self.waiting = now.unwrap_or_default();
        self.snapshot = snapshot;
        self.snapshot_history.clear();
        self.push_history();
        self.log_scroll.latest();
        // Refresh source water IDs from the API so the action form reflects
        // the loaded save's catalog (which may differ from the startup set).
        if let Ok(ids) = self.api.get_source_water_ids() {
            self.action_form = ActionFormState::new(ids);
        }
        self.set_status(
            StatusLevel::Info,
            format!("Loaded {}", self.save_file_path.display()),
        );
        Ok(())
    }

    pub fn clear_expired_status(&mut self) {
        if self
            .status_message
            .as_ref()
            .is_some_and(|message| Instant::now() >= message.expires_at)
        {
            self.status_message = None;
        }
    }

    pub fn history_values<F>(&self, metric: F) -> Vec<f64>
    where
        F: Fn(&TankSnapshot) -> f64,
    {
        self.snapshot_history.iter().map(metric).collect()
    }

    pub fn active_warning_lines(&self) -> Vec<String> {
        self.snapshot
            .recent_events
            .iter()
            .rev()
            .filter(|event| !matches!(event.severity, tank_core::EventSeverity::Info))
            .take(4)
            .map(|event| {
                format!(
                    "Day {} {:02}:00 {:?}: {}",
                    event.day, event.hour, event.kind, event.summary
                )
            })
            .collect()
    }

    pub fn show_status(&mut self, level: StatusLevel, text: impl Into<String>) {
        self.set_status(level, text);
    }

    pub fn render(&mut self, frame: &mut Frame<'_>) {
        let area = frame.size();
        let footer = Paragraph::new(self.footer_lines())
            .block(Block::default().borders(Borders::ALL))
            .wrap(Wrap { trim: true });
        const TABS_HEIGHT: u16 = 3;
        const MIN_SCREEN_HEIGHT: u16 = 4;
        // Let status text use more of a short terminal, with room for the
        // tabs and at least two content rows inside the main screen's border.
        let footer_height = (footer.line_count(area.width.saturating_sub(2)) + 2).min(usize::from(
            area.height.saturating_sub(TABS_HEIGHT + MIN_SCREEN_HEIGHT),
        )) as u16;
        let chunks = Layout::vertical([
            Constraint::Length(TABS_HEIGHT),
            Constraint::Min(MIN_SCREEN_HEIGHT),
            Constraint::Length(footer_height),
        ])
        .split(area);

        let titles = Screen::ALL
            .iter()
            .map(|screen| Line::from(screen.title()))
            .collect::<Vec<_>>();
        let tabs = Tabs::new(titles)
            .select(self.active_screen.index())
            .block(
                Block::default()
                    .title(format!(" Tank Sim · {} ", self.scenario_label))
                    .borders(Borders::ALL),
            )
            .highlight_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );
        frame.render_widget(tabs, chunks[0]);

        screens::render_screen(self.active_screen, frame, chunks[1], self);

        frame.render_widget(footer, chunks[2]);
    }

    fn show_snapshot(&mut self, snapshot: TankSnapshot) {
        self.log_scroll
            .retain_view(&self.snapshot.recent_events, &snapshot.recent_events);
        self.snapshot = snapshot;
        self.push_history();
    }

    fn push_history(&mut self) {
        if self.snapshot_history.len() == HISTORY_CAPACITY {
            self.snapshot_history.pop_front();
        }
        self.snapshot_history.push_back(self.snapshot.clone());
    }

    fn set_status(&mut self, level: StatusLevel, text: impl Into<String>) {
        self.status_message = Some(StatusMessage {
            text: printable(&text.into()),
            level,
            expires_at: Instant::now() + STATUS_TTL,
        });
    }

    fn footer_lines(&self) -> Vec<Line<'static>> {
        let shortcuts = Line::from(vec![
            Span::styled("Tab/1-5 switch", Style::default().fg(Color::DarkGray)),
            Span::raw("  "),
            Span::styled("h", Style::default().fg(Color::Cyan)),
            Span::raw(" hour  "),
            Span::styled("d", Style::default().fg(Color::Cyan)),
            Span::raw(" day  "),
            Span::styled("w", Style::default().fg(Color::Cyan)),
            Span::raw(" week  "),
            Span::styled("space", Style::default().fg(Color::Cyan)),
            Span::raw(" auto  "),
            Span::styled("s/l", Style::default().fg(Color::Cyan)),
            Span::raw(" save/load  "),
            Span::styled("q", Style::default().fg(Color::Cyan)),
            Span::raw(" quit"),
        ]);
        let mut lines = vec![shortcuts];
        if self.asks_to_overwrite.is_some() {
            // It stays until a key answers it, also while the tank runs on.
            let path = self.save_file_path.display();
            lines.push(Line::styled(
                format!("Press y to overwrite {path}, which may hold another tank"),
                Style::default().fg(Color::Yellow),
            ));
        } else if let Some(message) = &self.status_message {
            let color = match message.level {
                StatusLevel::Info => Color::Green,
                StatusLevel::Warning => Color::Yellow,
                StatusLevel::Error => Color::Red,
            };
            lines.push(Line::styled(
                message.text.clone(),
                Style::default().fg(color),
            ));
        }
        lines
    }
}

/// Write a new file beside `path` and rename it over that, so that the old one stays whole if anything fails.
/// A link stays, and a file that is protected from writing is refused. So is a new file that is there already.
fn replace_file(path: &Path, text: &[u8]) -> io::Result<()> {
    let path = &fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let old = fs::metadata(path).ok().map(|file| file.permissions());
    if old.as_ref().is_some_and(|old| old.readonly()) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.new", std::process::id()));
    let new = path.with_file_name(name);
    let mut file = fs::File::create_new(&new)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", new.display())))?;
    let written = old
        .map_or(Ok(()), |old| file.set_permissions(old))
        .and_then(|()| file.write_all(text))
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&new, path));
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

#[cfg(test)]
mod tests {
    use std::{
        io::BufRead,
        sync::{Arc, Mutex},
    };

    use ratatui::backend::TestBackend;
    use serde_json::json;
    use tank_core::{
        Engine, EventCause, EventKind, EventSeverity, SimEvent, SimSeed, SimulationEngine,
    };

    use super::*;
    use crossterm::event::KeyCode;
    use input::{handle_key_event, InputOutcome};

    fn test_app() -> anyhow::Result<TuiApp> {
        let snapshot = TankSnapshot::from_state(&tank_core::TankState::new(tank_core::SimSeed(42)));
        Ok(TuiApp::new(
            ApiClient::new("http://127.0.0.1:3000")?,
            snapshot,
            PathBuf::new(),
            "test",
            vec![],
        ))
    }

    #[test]
    fn a_file_larger_than_a_save_is_refused_before_it_is_read() -> anyhow::Result<()> {
        let mut app = test_app()?;
        app.save_file_path = std::env::temp_dir().join(format!("tank-{}.json", std::process::id()));
        // Neither takes room on the disk, and the second is more than there is in memory.
        for (bytes, refusal) in [(15 << 20, "parse"), (1 << 40, "larger than 16 MiB")] {
            fs::File::create(&app.save_file_path)?.set_len(bytes)?;
            let error = app.load_from_disk().unwrap_err().to_string();
            fs::remove_file(&app.save_file_path)?;
            assert!(error.contains(refusal), "{bytes} bytes: {error}");
        }
        Ok(())
    }

    /// A server of one tank, as far as steps and saves need it.
    fn serve(tank: Arc<Mutex<Engine>>) -> anyhow::Result<ApiClient> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let api = ApiClient::new(&format!("http://{}", listener.local_addr()?))?;
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = io::BufReader::new(stream.unwrap());
                let (mut head, mut length) = (String::new(), 0);
                while !head.ends_with("\r\n\r\n") {
                    let start = head.len();
                    stream.read_line(&mut head).unwrap();
                    if let Some(bytes) =
                        head[start..].to_lowercase().strip_prefix("content-length:")
                    {
                        length = bytes.trim().parse().unwrap();
                    }
                }
                let mut sent = vec![0; length];
                stream.read_exact(&mut sent).unwrap();
                let mut tank = tank.lock().unwrap();
                let body = match head.split(' ').nth(1).unwrap() {
                    "/save" => json!(SaveFile::from_engine(&tank).unwrap()),
                    "/snapshot" => json!(tank.snapshot()),
                    "/time/step" => {
                        tank.step_hours(1).unwrap();
                        json!(tank.snapshot())
                    }
                    "/load" => {
                        let save = serde_json::from_slice(&sent).unwrap();
                        *tank = SaveFile::load_engine_value(save).unwrap();
                        json!({ "snapshot": tank.snapshot() })
                    }
                    "/actions" => {
                        let action = serde_json::from_slice(&sent).unwrap();
                        json!(tank.apply_action(action).unwrap())
                    }
                    _ => json!([]),
                }
                .to_string();
                let head = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length:";
                let answer = format!("{head} {}\r\n\r\n{body}", body.len());
                stream.get_mut().write_all(answer.as_bytes()).unwrap();
            }
        });
        Ok(api)
    }

    #[test]
    fn a_save_that_may_hold_another_tank_is_overwritten_only_after_a_yes() -> anyhow::Result<()> {
        let aged = |seed| {
            let state = tank_core::TankState::seeded_example(SimSeed(seed));
            let mut tank = Engine::from_parts(state, vec![]);
            tank.apply_action(PlayerAction::AddShrimp { count: seed as u32 })
                .unwrap();
            tank.step_hours(5).unwrap();
            tank
        };
        let tank = Arc::new(Mutex::new(aged(1)));
        let mut app = test_app()?;
        app.api = serve(tank.clone())?;
        app.snapshot = app.api.get_snapshot()?;
        let folder = std::env::temp_dir().join(format!("tank-saves-{}", std::process::id()));
        fs::create_dir_all(&folder)?;
        let path = folder.join("save.json");
        app.save_file_path = path.clone();
        let now =
            || serde_json::to_vec_pretty(&SaveFile::from_engine(&tank.lock().unwrap()).unwrap());
        // Press the keys, and tell whether the last one asks. If not, it has saved.
        let asks = |app: &mut TuiApp, keys: &str| {
            keys.chars().for_each(|key| press(app, KeyCode::Char(key)));
            let asks = app.asks_to_overwrite.is_some();
            assert_eq!(fs::read(&path).unwrap() == now().unwrap(), !asks, "{keys}");
            asks
        };

        // Ordinary use: nothing there, a step, an action that waits, a load.
        assert!(!asks(&mut app, "s"));
        assert!(!asks(&mut app, "hs"));
        app.apply_action(PlayerAction::Feed { grams: 0.02 });
        assert!(!asks(&mut app, "s"));
        assert!(!asks(&mut app, "hhlhs"));

        // Another file. A held key and any other than `y` leave it.
        fs::write(&path, "older")?;
        assert!(asks(&mut app, "ysssjys"));
        // It changes once more before the answer.
        fs::write(&path, "newer")?;
        assert!(asks(&mut app, "y"));
        assert!(!asks(&mut app, "y"));
        // One that is loaded first is known.
        fs::write(&path, SaveFile::from_engine(&aged(3))?.to_json()?)?;
        assert!(!asks(&mut app, "lhs"));

        // A copy of the tank from before the care that waits in it.
        for (before, after) in [('s', "s"), ('l', "hs")] {
            let bare = SaveFile::load_engine_json(std::str::from_utf8(&now()?)?)?;
            app.apply_action(PlayerAction::Feed { grams: 0.02 });
            assert!(!asks(&mut app, "s"));
            press(&mut app, KeyCode::Char(before));
            *tank.lock().unwrap() = bare;
            assert!(asks(&mut app, after));
            assert!(!asks(&mut app, "yhs"));
        }

        // Another tank of the same age, seen when it is saved or when it steps.
        for keys in ["s", "hs"] {
            let mut other = aged(2);
            let hours = app.snapshot.day * 24 + u32::from(app.snapshot.hour);
            other.step_hours(hours - 5)?;
            *tank.lock().unwrap() = other;
            assert!(asks(&mut app, keys), "{keys}");
            assert!(!asks(&mut app, "ylhs"));
            *tank.lock().unwrap() = aged(1);
            assert!(!asks(&mut app, "hsyhs"));
        }
        // The tank is swapped after the question, and once more the clock runs on before the answer. The
        // clock alone makes no other tank.
        for steps in [0, 1] {
            fs::write(&path, "older")?;
            assert!(asks(&mut app, "s"));
            *tank.lock().unwrap() = aged(4 + steps);
            (0..steps).for_each(|_| app.step_hours(1));
            assert!(asks(&mut app, "y"), "{steps} steps after the swap");
            app.step_hours(1);
            assert!(!asks(&mut app, "y"));
        }

        // Nothing can be renamed over a folder, and the new file goes.
        fs::create_dir(folder.join("taken"))?;
        assert!(replace_file(&folder.join("taken"), b"new").is_err());
        assert_eq!(fs::read_dir(&folder)?.count(), 2);
        // A file of someone else in the place of the new one stays, and so does the save.
        let theirs = folder.join(format!("save.json.{}.new", std::process::id()));
        fs::write(&theirs, "theirs")?;
        let saved = fs::read(&path)?;
        press(&mut app, KeyCode::Char('s'));
        let status = &app.status_message.as_ref().unwrap().text;
        assert!(
            status.starts_with("Save failed") && status.contains(".new"),
            "{status}"
        );
        assert_eq!(fs::read(&theirs)?, b"theirs");
        assert_eq!(fs::read(&path)?, saved);
        fs::remove_file(&theirs)?;
        #[cfg(unix)]
        {
            app.save_file_path = folder.join("link.json");
            std::os::unix::fs::symlink(&path, &app.save_file_path)?;
            assert!(!asks(&mut app, "hs"));
            // Now it leads nowhere.
            fs::remove_file(&path)?;
            assert!(app.save_to_disk(None).is_err());
            assert!(fs::symlink_metadata(&app.save_file_path)?.is_symlink());
        }
        fs::remove_dir_all(&folder)?;
        Ok(())
    }

    /// The text inside the last bordered box starting at or above row `bottom`,
    /// with wrapped lines joined by single spaces.
    fn box_text(buffer: &Buffer, bottom: u16) -> (u16, String) {
        let top = (0..bottom)
            .rfind(|&y| buffer.get(0, y).symbol() == "┌")
            .unwrap();
        let text: String = (top + 1..bottom)
            .flat_map(|y| (0..buffer.area.width).map(move |x| (x, y)))
            .map(|(x, y)| match buffer.get(x, y).symbol() {
                "│" => " ",
                symbol => symbol,
            })
            .collect();
        (top, text.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn narrow_log_shows_every_life_stage_count() -> anyhow::Result<()> {
        let mut app = test_app()?;
        app.set_screen(Screen::Log);
        let died = "Shrimp died: 14 adult, 25 sub-adult, 36 juvenile";
        let molted = "Successful molts: 47 adult, 58 sub-adult, 69 juvenile";
        app.snapshot.recent_events = vec![
            SimEvent::new(
                12,
                0,
                EventSeverity::Warning,
                EventKind::ShrimpDied,
                vec![EventCause::RoutineMortality],
                died,
            ),
            SimEvent::new(
                12,
                0,
                EventSeverity::Info,
                EventKind::MoltSucceeded,
                vec![EventCause::RoutineAction],
                molted,
            ),
        ];

        let mut terminal = Terminal::new(TestBackend::new(32, 24))?;
        terminal.draw(|frame| app.render(frame))?;
        let buffer = terminal.backend().buffer();
        let (footer_top, _) = box_text(buffer, 23);
        let (_, log) = box_text(buffer, footer_top - 1);
        assert!(log.contains(died), "{log}");
        assert!(log.contains(molted), "{log}");
        Ok(())
    }

    fn numbered_event(number: u32) -> SimEvent {
        SimEvent::new(
            number,
            0,
            EventSeverity::Info,
            EventKind::MoltSucceeded,
            vec![EventCause::RoutineAction],
            format!("Successful molts: {number} adult, 58 sub-adult"),
        )
    }

    fn summary(number: u32) -> String {
        numbered_event(number).summary + " [RoutineAction]"
    }

    /// The Log screen with events 101 to 120, as many as a snapshot retains.
    fn log_app() -> anyhow::Result<TuiApp> {
        let mut app = test_app()?;
        app.set_screen(Screen::Log);
        app.snapshot.recent_events = (101..=120).map(numbered_event).collect();
        Ok(app)
    }

    /// The Log pane's title row and wrapped text.
    fn draw_log(app: &mut TuiApp, (width, height): (u16, u16)) -> anyhow::Result<(String, String)> {
        let mut terminal = Terminal::new(TestBackend::new(width, height))?;
        terminal.draw(|frame| app.render(frame))?;
        let buffer = terminal.backend().buffer();
        let (footer_top, _) = box_text(buffer, height - 1);
        let (top, text) = box_text(buffer, footer_top - 1);
        let title = (0..width).map(|x| buffer.get(x, top).symbol()).collect();
        Ok((title, text))
    }

    fn press(app: &mut TuiApp, code: KeyCode) {
        assert_eq!(
            handle_key_event(app, code.into()),
            InputOutcome::Continue,
            "{code:?}"
        );
    }

    #[test]
    fn log_scrolls_through_every_retained_event_and_follows_the_latest() -> anyhow::Result<()> {
        for size in [(80, 13), (80, 15), (32, 15), (32, 24)] {
            let mut app = log_app()?;
            let (title, text) = draw_log(&mut app, size)?;
            assert!(text.ends_with(&summary(120)), "{size:?} {text}");
            assert!(title.contains("↑") && !title.contains("↓"), "{title}");

            // Each event comes into view whole on the way up to the oldest.
            let mut unseen: Vec<_> = (101..=120).map(summary).collect();
            for _ in 0..200 {
                let (title, text) = draw_log(&mut app, size)?;
                unseen.retain(|summary| !text.contains(summary));
                // The key pressed on the oldest row must not move the view.
                press(&mut app, KeyCode::Up);
                if !title.contains("↑") {
                    break;
                }
            }
            assert!(unseen.is_empty(), "{size:?} {unseen:?}");
            let (title, text) = draw_log(&mut app, size)?;
            assert!(text.starts_with("Day 101 00:00 Info"), "{size:?} {text}");
            assert!(title.contains("Recent events 1-"), "{title}");
            assert!(title.contains("↓") && !title.contains("↑"), "{title}");

            for _ in 0..200 {
                press(&mut app, KeyCode::Down);
            }
            let (_, text) = draw_log(&mut app, size)?;
            assert!(text.ends_with(&summary(120)), "{size:?} {text}");
            // Reaching the end follows new events again.
            app.snapshot.recent_events.push(numbered_event(121));
            let (_, text) = draw_log(&mut app, size)?;
            assert!(text.ends_with(&summary(121)), "{size:?} {text}");
        }
        Ok(())
    }

    #[test]
    fn log_keys_move_by_rows_pages_and_ends() -> anyhow::Result<()> {
        // Twenty events of two rows each, seven rows at a time.
        let size = (80, 15);
        let mut app = log_app()?;
        for (code, range) in [
            (KeyCode::Char('k'), "33-39/40 ↑↓"),
            (KeyCode::Up, "32-38/40 ↑↓"),
            (KeyCode::Char('j'), "33-39/40 ↑↓"),
            (KeyCode::PageUp, "26-32/40 ↑↓"),
            (KeyCode::PageDown, "33-39/40 ↑↓"),
            (KeyCode::PageDown, "34-40/40 ↑"),
            (KeyCode::Home, "1-7/40 ↓"),
            (KeyCode::PageUp, "1-7/40 ↓"),
            (KeyCode::Down, "2-8/40 ↑↓"),
            (KeyCode::End, "34-40/40 ↑"),
        ] {
            draw_log(&mut app, size)?;
            press(&mut app, code);
            let (title, _) = draw_log(&mut app, size)?;
            assert!(
                title.contains(&format!("Recent events {range}─")),
                "{code:?} {title}"
            );
        }

        // Without overflow there is no range and nothing to scroll.
        app.snapshot.recent_events.truncate(2);
        for code in [KeyCode::Home, KeyCode::Up, KeyCode::Down] {
            press(&mut app, code);
            let (title, text) = draw_log(&mut app, size)?;
            assert!(title.contains("Recent events─"), "{title}");
            assert!(text.contains(&summary(101)) && text.contains(&summary(102)));
        }

        press(&mut app, KeyCode::Char('1'));
        assert_eq!(app.active_screen, Screen::Overview);
        assert_eq!(
            handle_key_event(&mut app, KeyCode::Char('q').into()),
            InputOutcome::Quit
        );
        Ok(())
    }

    #[test]
    fn log_reaches_both_ends_past_u16_max_rows() -> anyhow::Result<()> {
        // Two 15-column words never share one of the 30-column rows.
        const WORDS: usize = 66_001;
        let size = (32, 15);
        let mut app = log_app()?;
        app.snapshot.recent_events.truncate(2);
        app.snapshot.recent_events[0].summary = "fifteen-columns ".repeat(WORDS);

        let (title, text) = draw_log(&mut app, size)?;
        assert!(text.ends_with(&summary(102)), "{text}");
        // The whole range fits once the title is shortened.
        assert!(title.starts_with("┌Events 66004-66008/66008 ↑─"), "{title}");

        press(&mut app, KeyCode::Up);
        let (title, _) = draw_log(&mut app, size)?;
        assert!(
            title.starts_with("┌Events 66003-66007/66008 ↑↓─"),
            "{title}"
        );

        press(&mut app, KeyCode::Home);
        let (title, text) = draw_log(&mut app, size)?;
        assert!(text.starts_with("Day 101 00:00 Info"), "{text}");
        assert!(title.starts_with("┌Recent events 1-5/66008 ↓─"), "{title}");

        press(&mut app, KeyCode::End);
        let (_, text) = draw_log(&mut app, size)?;
        assert!(text.ends_with(&summary(102)), "{text}");
        Ok(())
    }

    #[test]
    fn log_without_content_rows_shows_no_range() -> anyhow::Result<()> {
        let mut terminal = Terminal::new(TestBackend::new(80, 2))?;
        let mut app = log_app()?;
        terminal.draw(|frame| screens::log::render(frame, frame.size(), &mut app))?;
        let buffer = terminal.backend().buffer();
        let title: String = (0..80).map(|x| buffer.get(x, 0).symbol()).collect();
        assert!(title.starts_with("┌Recent events─"), "{title}");
        Ok(())
    }

    #[test]
    fn scrolled_log_keeps_its_place_as_new_events_arrive() -> anyhow::Result<()> {
        for size in [(80, 13), (32, 15)] {
            let mut app = log_app()?;
            draw_log(&mut app, size)?;
            for _ in 0..12 {
                press(&mut app, KeyCode::Up);
            }
            let (_, before) = draw_log(&mut app, size)?;
            let mut next = app.snapshot.clone();
            next.recent_events = (103..=122).map(numbered_event).collect();
            app.show_snapshot(next);
            let (_, after) = draw_log(&mut app, size)?;
            assert_eq!(after, before, "{size:?}");

            press(&mut app, KeyCode::End);
            let (_, text) = draw_log(&mut app, size)?;
            assert!(text.ends_with(&summary(122)), "{size:?} {text}");
        }
        Ok(())
    }

    #[test]
    fn a_loaded_text_gives_the_terminal_no_command() -> anyhow::Result<()> {
        let mut state = tank_core::TankState::new(SimSeed(1));
        state.shrimp_params.species_name = "red\u{1b}[2J\u{9b}2J".into();
        let kind = (EventSeverity::Info, EventKind::MoltSucceeded);
        let summary = "\u{1b}]0;title\u{7}";
        state.event_log = vec![SimEvent::new(0, 0, kind.0, kind.1, vec![], summary)];
        let mut app = test_app()?;
        app.api = serve(Arc::new(Mutex::new(Engine::from_parts(state, vec![]))))?;
        app.snapshot = app.api.get_snapshot()?;
        app.show_status(StatusLevel::Error, "no \u{1b}[31m file");
        for screen in Screen::ALL {
            app.set_screen(screen);
            let mut terminal = Terminal::new(TestBackend::new(100, 40))?;
            terminal.draw(|frame| app.render(frame))?;
            let cells = terminal.backend().buffer().content().iter();
            let sent: String = cells.map(|cell| cell.symbol()).collect();
            assert!(!sent.contains(char::is_control), "{screen:?}: {sent:?}");
        }
        for other in ["red\u{7}", r"red\u{1b}"] {
            assert_ne!(printable("red\u{1b}"), printable(other));
        }
        Ok(())
    }

    #[test]
    fn footer_displays_save_rejection_reason() -> anyhow::Result<()> {
        let mut app = test_app()?;
        let rejection = tank_core::SaveFile::load_engine_value(serde_json::json!({
            "schema_version": tank_core::SCHEMA_VERSION + 1
        }))
        .unwrap_err()
        .to_string();
        app.show_status(
            StatusLevel::Error,
            format!("Load failed: failed to load save to API: HTTP 400 Bad Request: {rejection}"),
        );

        let shortcuts = "Tab/1-5 switch h hour d day w week space auto s/l save/load q quit";
        app.snapshot.recent_events = (101..=120).map(numbered_event).collect();
        let mut clipped = Vec::new();
        for screen in [Screen::Overview, Screen::Log] {
            app.set_screen(screen);
            for (width, height, message) in [
                (80, 24, rejection.as_str()),
                (80, 14, &rejection),
                (80, 13, &rejection),
                (32, 24, &rejection),
                // The minimum size has room for the first line of the error.
                (32, 13, "Load failed: failed to load"),
            ] {
                let mut terminal = Terminal::new(TestBackend::new(width, height))?;
                terminal.draw(|frame| app.render(frame))?;
                let (_, footer) = box_text(terminal.backend().buffer(), height - 1);
                if !footer.contains(message) || !footer.contains(shortcuts) {
                    clipped.push((screen, width, height, footer));
                }
            }
        }
        assert!(clipped.is_empty(), "{clipped:?}");
        Ok(())
    }
}
