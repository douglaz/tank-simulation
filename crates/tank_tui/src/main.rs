use std::{
    io::{self, Stdout},
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::Context;
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Terminal,
};
use tank_core::{SaveFile, SimSeed, TankGeometry};
use tank_scenarios::{
    load_named_scenario, seeded_state_with_full_overrides, startup_defaults_for_scenario,
    startup_shrimp_ids, startup_shrimp_profile, startup_shrimp_suitability,
    startup_source_water_ids, StartupHeaterPreset, StartupLightPreset, StartupMoss,
    StartupOverrides, StartupPlantSelection, StartupSubstrate,
};
use tank_tui::{
    api_client::ApiClient,
    input::{handle_key_event, InputOutcome},
    TuiApp, AUTO_ADVANCE_INTERVAL, FILL_PRESETS, TANK_SIZE_PRESETS,
};

const STARTUP_SHRIMP_COUNTS: [u32; 5] = [0, 5, 10, 15, 20];

fn main() -> anyhow::Result<()> {
    let api_url = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "http://127.0.0.1:3000".to_string());

    let api = ApiClient::new(&api_url).context("failed to create API client")?;

    // Fetch source water IDs from the API server
    let source_water_ids = api
        .get_source_water_ids()
        .context("failed to connect to tank_api server — is it running?")?;

    enable_raw_mode().context("failed to enable raw mode")?;
    let _restored = TerminalGuard;
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        // Its message would go with the alternate screen.
        drop(TerminalGuard);
        report(panic);
    }));
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).context("failed to enter alternate screen")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("failed to initialize terminal")?;

    run(&mut terminal, api, source_water_ids)
}

/// Gives the terminal back however the program ends.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
    }
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    api: ApiClient,
    source_water_ids: Vec<String>,
) -> anyhow::Result<()> {
    let Some(selection) = select_startup_config(terminal)? else {
        return Ok(());
    };

    let scenario =
        load_named_scenario(selection.scenario_id()).context("failed to load scenario")?;
    let seed = SimSeed(seed_from_clock());
    let state = seeded_state_with_full_overrides(
        seed,
        selection.scenario_id(),
        selection.startup_overrides(),
    )
    .context("failed to materialize selected scenario")?;
    let scenario_label = format!(
        "{} · {} · fill {} · {} shrimp",
        scenario.name,
        selection.size_preset().label,
        selection.fill_preset().label,
        selection.initial_shrimp_count
    );
    let save_file_path = default_save_path(selection.scenario_id());

    // Push the constructed state to the API server
    let save = SaveFile::new(state, vec![]);
    let initial_snapshot = api
        .post_load(&save)
        .context("failed to push initial state to API server")?;

    // Refresh source water IDs from the just-loaded engine state so the
    // action form matches the scenario's catalog, not the pre-load server.
    let source_water_ids = api.get_source_water_ids().unwrap_or(source_water_ids);

    let mut app = TuiApp::new(
        api,
        initial_snapshot,
        save_file_path,
        scenario_label,
        source_water_ids,
    );

    loop {
        app.clear_expired_status();
        terminal
            .draw(|frame| app.render(frame))
            .context("failed to render TUI frame")?;

        if event::poll(AUTO_ADVANCE_INTERVAL).context("failed to poll for events")? {
            if let Event::Key(key) = event::read().context("failed to read terminal event")? {
                if key.kind == KeyEventKind::Press
                    && handle_key_event(&mut app, key) == InputOutcome::Quit
                {
                    break;
                }
            }
        } else if app.auto_advance {
            app.step_hours(1);
        }
    }

    Ok(())
}

fn default_save_path(scenario_id: &str) -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(format!("{scenario_id}-save.json"))
}

fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_secs()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectionField {
    Scenario,
    Size,
    Fill,
    SourceWater,
    Substrate,
    Plants,
    Moss,
    Filter,
    Light,
    Heater,
    Aeration,
    ShrimpSpecies,
    ShrimpCount,
    Launch,
}

impl SelectionField {
    const ALL: [Self; 14] = [
        Self::Scenario,
        Self::Size,
        Self::Fill,
        Self::SourceWater,
        Self::Substrate,
        Self::Plants,
        Self::Moss,
        Self::Filter,
        Self::Light,
        Self::Heater,
        Self::Aeration,
        Self::ShrimpSpecies,
        Self::ShrimpCount,
        Self::Launch,
    ];

    fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|field| *field == self)
            .unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    fn previous(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|field| *field == self)
            .unwrap_or(0);
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, PartialEq)]
struct StartupSelection {
    scenario_index: usize,
    size_index: usize,
    fill_index: usize,
    source_water_id: String,
    substrate: StartupSubstrate,
    plant_selection: StartupPlantSelection,
    moss: StartupMoss,
    filter_enabled: bool,
    light_preset: StartupLightPreset,
    heater_preset: StartupHeaterPreset,
    aeration_enabled: bool,
    shrimp_id: &'static str,
    initial_shrimp_count: u32,
    field: SelectionField,
}

impl Default for StartupSelection {
    fn default() -> Self {
        let mut selection = Self {
            scenario_index: 0,
            size_index: 1,
            fill_index: 1,
            source_water_id: String::new(),
            substrate: StartupSubstrate::ALL[0],
            plant_selection: StartupPlantSelection::FastStemOnly,
            moss: StartupMoss::None,
            filter_enabled: true,
            light_preset: StartupLightPreset::Hours8,
            heater_preset: StartupHeaterPreset::Off,
            aeration_enabled: false,
            shrimp_id: startup_shrimp_ids()[0],
            initial_shrimp_count: 0,
            field: SelectionField::Scenario,
        };
        selection
            .reset_template_fields()
            .expect("default startup scenario should load");
        selection
    }
}

fn cycle_choice<T: Copy + PartialEq>(current: &mut T, options: &[T], forward: bool) {
    let index = options
        .iter()
        .position(|option| *option == *current)
        .unwrap_or(0);
    let next_index = if forward {
        (index + 1) % options.len()
    } else {
        (index + options.len() - 1) % options.len()
    };
    *current = options[next_index];
}

fn on_off(enabled: bool) -> &'static str {
    if enabled {
        "On"
    } else {
        "Off"
    }
}

fn source_water_label(id: &str) -> String {
    id.replace('_', " ")
}

impl StartupSelection {
    fn reset_template_fields(&mut self) -> anyhow::Result<()> {
        let defaults = startup_defaults_for_scenario(self.scenario_id()).with_context(|| {
            format!("failed to load startup defaults for {}", self.scenario_id())
        })?;

        self.substrate = StartupSubstrate::of(&defaults).unwrap_or(StartupSubstrate::ALL[0]);
        self.source_water_id = defaults
            .source_water_profile_id
            .unwrap_or_else(|| "moderate".to_string());
        self.plant_selection = defaults
            .plant_selection
            .unwrap_or(StartupPlantSelection::FastStemOnly);
        self.moss = defaults.moss.unwrap_or(StartupMoss::None);
        self.filter_enabled = defaults.filter_enabled.unwrap_or(true);
        self.light_preset = defaults.light_preset.unwrap_or(StartupLightPreset::Hours8);
        self.heater_preset = defaults.heater_preset.unwrap_or(StartupHeaterPreset::Off);
        self.aeration_enabled = defaults.aeration_enabled.unwrap_or(false);
        self.shrimp_id = startup_shrimp_ids()
            .iter()
            .copied()
            .find(|id| Some(*id) == defaults.shrimp_profile_id.as_deref())
            .unwrap_or(startup_shrimp_ids()[0]);
        self.initial_shrimp_count = defaults.initial_adult_shrimp_count.unwrap_or(0);
        Ok(())
    }

    fn set_scenario_index(&mut self, scenario_index: usize) -> anyhow::Result<()> {
        self.scenario_index = scenario_index;
        self.reset_template_fields()
    }

    fn startup_overrides(&self) -> StartupOverrides {
        StartupOverrides {
            geometry: tank_scenarios::ScenarioGeometryOverrides {
                size_scale: self.size_preset().size_scale,
                fill_ratio: self.fill_preset().fill_ratio,
            },
            source_water_profile_id: Some(self.source_water_id.clone()),
            shrimp_profile_id: Some(self.shrimp_id.into()),
            substrate_preset: Some(self.substrate.preset),
            fresh_exchange_acidity: Some(self.substrate.fresh),
            plant_selection: Some(self.plant_selection),
            moss: Some(self.moss),
            filter_enabled: Some(self.filter_enabled),
            light_preset: Some(self.light_preset),
            heater_preset: Some(self.heater_preset),
            aeration_enabled: Some(self.aeration_enabled),
            initial_adult_shrimp_count: Some(self.initial_shrimp_count),
            ..StartupOverrides::default()
        }
    }

    fn effective_geometry(
        &self,
        tank_length_cm: f64,
        tank_width_cm: f64,
        tank_height_cm: f64,
        fill_height_cm: f64,
    ) -> TankGeometry {
        let size_scale = self.size_preset().size_scale;
        let length_cm = tank_length_cm * size_scale;
        let width_cm = tank_width_cm * size_scale;
        let height_cm = tank_height_cm * size_scale;
        let fill_height_cm =
            (fill_height_cm * size_scale * self.fill_preset().fill_ratio).min(height_cm);
        TankGeometry {
            length_cm,
            width_cm,
            height_cm,
            fill_height_cm,
            glass_thickness_mm: 5.0,
            open_top: true,
            lid_exchange_factor: 0.25,
            hardscape_area_cm2: 0.0,
        }
    }

    fn scenario_id(&self) -> &'static str {
        tank_scenarios::default_scenario_ids()[self.scenario_index]
    }

    fn size_preset(&self) -> tank_tui::TankSizePreset {
        TANK_SIZE_PRESETS[self.size_index]
    }

    fn fill_preset(&self) -> tank_tui::FillPreset {
        FILL_PRESETS[self.fill_index]
    }

    fn next_field(&mut self) {
        self.field = self.field.next();
    }

    fn previous_field(&mut self) {
        self.field = self.field.previous();
    }

    fn adjust_left(&mut self) -> anyhow::Result<()> {
        match self.field {
            SelectionField::Scenario => {
                let options = tank_scenarios::default_scenario_ids();
                let next_index = (self.scenario_index + options.len() - 1) % options.len();
                self.set_scenario_index(next_index)?;
            }
            SelectionField::Size => {
                self.size_index =
                    (self.size_index + TANK_SIZE_PRESETS.len() - 1) % TANK_SIZE_PRESETS.len();
            }
            SelectionField::Fill => {
                self.fill_index = (self.fill_index + FILL_PRESETS.len() - 1) % FILL_PRESETS.len();
            }
            SelectionField::SourceWater => {
                let options = startup_source_water_ids();
                let current_index = options
                    .iter()
                    .position(|id| *id == self.source_water_id)
                    .unwrap_or(0);
                let next_index = (current_index + options.len() - 1) % options.len();
                self.source_water_id = options[next_index].to_string();
            }
            SelectionField::Substrate => {
                cycle_choice(&mut self.substrate, &StartupSubstrate::ALL, false);
            }
            SelectionField::Plants => {
                cycle_choice(
                    &mut self.plant_selection,
                    &StartupPlantSelection::ALL,
                    false,
                );
            }
            SelectionField::Moss => cycle_choice(&mut self.moss, &StartupMoss::ALL, false),
            SelectionField::Filter => self.filter_enabled = !self.filter_enabled,
            SelectionField::Light => {
                cycle_choice(&mut self.light_preset, &StartupLightPreset::ALL, false);
            }
            SelectionField::Heater => {
                cycle_choice(&mut self.heater_preset, &StartupHeaterPreset::ALL, false);
            }
            SelectionField::Aeration => self.aeration_enabled = !self.aeration_enabled,
            SelectionField::ShrimpSpecies => {
                cycle_choice(&mut self.shrimp_id, startup_shrimp_ids(), false);
            }
            SelectionField::ShrimpCount => {
                cycle_choice(
                    &mut self.initial_shrimp_count,
                    &STARTUP_SHRIMP_COUNTS,
                    false,
                );
            }
            SelectionField::Launch => {}
        }
        Ok(())
    }

    fn adjust_right(&mut self) -> anyhow::Result<()> {
        match self.field {
            SelectionField::Scenario => {
                let next_index =
                    (self.scenario_index + 1) % tank_scenarios::default_scenario_ids().len();
                self.set_scenario_index(next_index)?;
            }
            SelectionField::Size => {
                self.size_index = (self.size_index + 1) % TANK_SIZE_PRESETS.len();
            }
            SelectionField::Fill => {
                self.fill_index = (self.fill_index + 1) % FILL_PRESETS.len();
            }
            SelectionField::SourceWater => {
                let options = startup_source_water_ids();
                let current_index = options
                    .iter()
                    .position(|id| *id == self.source_water_id)
                    .unwrap_or(0);
                let next_index = (current_index + 1) % options.len();
                self.source_water_id = options[next_index].to_string();
            }
            SelectionField::Substrate => {
                cycle_choice(&mut self.substrate, &StartupSubstrate::ALL, true);
            }
            SelectionField::Plants => {
                cycle_choice(&mut self.plant_selection, &StartupPlantSelection::ALL, true);
            }
            SelectionField::Moss => cycle_choice(&mut self.moss, &StartupMoss::ALL, true),
            SelectionField::Filter => self.filter_enabled = !self.filter_enabled,
            SelectionField::Light => {
                cycle_choice(&mut self.light_preset, &StartupLightPreset::ALL, true);
            }
            SelectionField::Heater => {
                cycle_choice(&mut self.heater_preset, &StartupHeaterPreset::ALL, true);
            }
            SelectionField::Aeration => self.aeration_enabled = !self.aeration_enabled,
            SelectionField::ShrimpSpecies => {
                cycle_choice(&mut self.shrimp_id, startup_shrimp_ids(), true);
            }
            SelectionField::ShrimpCount => {
                cycle_choice(&mut self.initial_shrimp_count, &STARTUP_SHRIMP_COUNTS, true);
            }
            SelectionField::Launch => {}
        }
        Ok(())
    }
}

fn select_startup_config(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
) -> anyhow::Result<Option<StartupSelection>> {
    let mut selection = StartupSelection::default();

    loop {
        terminal.draw(|frame| render_startup(frame, &selection))?;

        if let Event::Key(key) = event::read().context("failed to read selection input")? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') => return Ok(None),
                KeyCode::Up => selection.previous_field(),
                KeyCode::Down => selection.next_field(),
                KeyCode::Left => selection.adjust_left()?,
                KeyCode::Right => selection.adjust_right()?,
                KeyCode::Enter if selection.field == SelectionField::Launch => {
                    return Ok(Some(selection));
                }
                KeyCode::Enter => selection.next_field(),
                _ => {}
            }
        }
    }
}

fn render_startup(frame: &mut Frame<'_>, selection: &StartupSelection) {
    let area = centered_rect(frame.size(), 92, 88);
    let layout = Layout::vertical([
        Constraint::Length(4),
        Constraint::Min(16),
        Constraint::Length(3),
    ])
    .split(area);
    let body = Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(layout[1]);

    let header = Paragraph::new(vec![
        Line::from(Span::styled(
            "Tank Sim terminal UI",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(
            "Choose a scenario template, then override water, planting, hardware, and starting stock.",
        ),
    ])
    .block(Block::default().title("Startup").borders(Borders::ALL));
    frame.render_widget(header, layout[0]);

    let scenario = load_named_scenario(selection.scenario_id()).ok();
    let fields = vec![
        startup_item(
            selection.field == SelectionField::Scenario,
            "Scenario",
            scenario
                .as_ref()
                .map(|item| format!("{} ({})", item.name, item.id))
                .unwrap_or_else(|| selection.scenario_id().to_string()),
        ),
        startup_item(
            selection.field == SelectionField::Size,
            "Tank size",
            selection.size_preset().label.to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Fill,
            "Fill height",
            selection.fill_preset().label.to_string(),
        ),
        startup_item(
            selection.field == SelectionField::SourceWater,
            "Source water",
            selection.source_water_id.clone(),
        ),
        startup_item(
            selection.field == SelectionField::Substrate,
            "Substrate",
            selection.substrate.name().to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Plants,
            "Plants",
            selection.plant_selection.label().to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Moss,
            "Moss",
            selection.moss.label().to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Filter,
            "Filter",
            on_off(selection.filter_enabled).to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Light,
            "Light",
            selection.light_preset.label().to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Heater,
            "Heater",
            selection.heater_preset.label().to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Aeration,
            "Aeration",
            on_off(selection.aeration_enabled).to_string(),
        ),
        startup_item(
            selection.field == SelectionField::ShrimpSpecies,
            "Shrimp species",
            startup_shrimp_profile(selection.shrimp_id)
                .map(|profile| format!("{} ({})", profile.name, profile.species))
                .unwrap_or_else(|_| selection.shrimp_id.into()),
        ),
        startup_item(
            selection.field == SelectionField::ShrimpCount,
            "Initial shrimp",
            selection.initial_shrimp_count.to_string(),
        ),
        startup_item(
            selection.field == SelectionField::Launch,
            "Launch",
            "Press Enter to start".to_string(),
        ),
    ];
    let options = List::new(fields).block(
        Block::default()
            .title("Configuration")
            .borders(Borders::ALL),
    );
    let at = SelectionField::ALL
        .iter()
        .position(|field| *field == selection.field);
    let mut rows = ListState::default().with_selected(at);
    frame.render_stateful_widget(options, body[0], &mut rows);

    let mut summary = scenario
        .map(|item| {
            let geometry = selection.effective_geometry(
                item.tank_length_cm,
                item.tank_width_cm,
                item.tank_height_cm,
                item.fill_height_cm,
            );
            let gross_volume_l = geometry.gross_water_volume_l();
            let net_volume_l = geometry
                .water_volume_l_with_substrate_depth(selection.substrate.preset.total_depth_cm());
            vec![
                Line::from(format!("Scenario template {} ({})", item.name, item.id)),
                Line::from(format!("Ambient {:.1} C", item.ambient_temp_c)),
                Line::from(format!(
                    "Geometry {:.1} x {:.1} x {:.1} cm · fill {:.1} cm",
                    geometry.length_cm,
                    geometry.width_cm,
                    geometry.height_cm,
                    geometry.fill_height_cm
                )),
                Line::from(format!("Filled capacity {:.1} L gross", gross_volume_l)),
                Line::from(format!(
                    "Net water volume {:.1} L after substrate displacement",
                    net_volume_l
                )),
                Line::from(format!(
                    "Source water {} ({})",
                    source_water_label(&selection.source_water_id),
                    selection.source_water_id
                )),
                Line::from(format!("Substrate {}", selection.substrate.name())),
                Line::from(format!("Plants {}", selection.plant_selection.label())),
                Line::from(format!("Moss {}", selection.moss.label())),
                Line::from(format!("Filter {}", on_off(selection.filter_enabled))),
                Line::from(format!(
                    "Light photoperiod {}",
                    selection.light_preset.label()
                )),
                Line::from(format!("Heater {}", selection.heater_preset.label())),
                Line::from(format!("Aeration {}", on_off(selection.aeration_enabled))),
                Line::from(format!(
                    "Initial shrimp {} adults",
                    selection.initial_shrimp_count
                )),
            ]
        })
        .unwrap_or_else(|| vec![Line::from("Scenario details unavailable")]);
    match startup_shrimp_suitability(selection.scenario_id(), selection.startup_overrides()) {
        Ok(reasons) if reasons.is_empty() => {
            summary.insert(0, Line::from("Water suits the selected shrimp."))
        }
        Ok(reasons) => {
            summary.splice(0..0, reasons.into_iter().map(Line::from));
        }
        Err(error) => summary.insert(0, Line::from(error.to_string())),
    }
    let summary_widget = Paragraph::new(summary)
        .block(
            Block::default()
                .title("Launch summary")
                .borders(Borders::ALL),
        )
        .wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(summary_widget, body[1]);

    let help = Paragraph::new(
        "Up/Down move between fields, Left/Right change values, Enter advances, q quits.",
    )
    .block(Block::default().borders(Borders::ALL));
    frame.render_widget(help, layout[2]);
}

fn startup_item(selected: bool, label: &str, value: String) -> ListItem<'static> {
    let style = if selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    ListItem::new(Line::from(vec![
        Span::styled(format!("{label}: "), style),
        Span::raw(value),
    ]))
}

fn centered_rect(area: Rect, width_percent: u16, height_percent: u16) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Percentage((100 - height_percent) / 2),
        Constraint::Percentage(height_percent),
        Constraint::Percentage((100 - height_percent) / 2),
    ])
    .split(area);
    let horizontal = Layout::horizontal([
        Constraint::Percentage((100 - width_percent) / 2),
        Constraint::Percentage(width_percent),
        Constraint::Percentage((100 - width_percent) / 2),
    ])
    .split(vertical[1]);
    horizontal[1]
}
