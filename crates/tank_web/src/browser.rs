use std::time::Duration;

use eframe::egui::{self, Color32, ComboBox, Context, RichText, Ui};
use tank_core::{SimSeed, TankSnapshot};
use tank_scenarios::{
    default_scenario_ids, startup_defaults_for_scenario, startup_source_water_ids,
    StartupHeaterPreset, StartupLightPreset, StartupOverrides, StartupPlantSelection,
    StartupSubstratePreset,
};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{HtmlCanvasElement, HtmlInputElement, HtmlSelectElement};

use crate::{
    action::ActionKind,
    compare::{self, Comparison, Loaded},
    drawing::{Drawing, ACCENT},
    model::Tank,
};

mod files;
mod plans;
mod readings;

const NARROW_WIDTH: f32 = 720.0;
const SHORT_HEIGHT: f32 = 500.0;
const TOUCH_SIZE: f32 = 44.0;
const FRAME_BUDGET_MS: f64 = 5.0;
const ERROR: Color32 = Color32::from_rgb(255, 153, 135);
const SPEEDS: [(u32, &str); 3] = [(1, "1 hour/s"), (24, "1 day/s"), (168, "7 days/s")];

#[wasm_bindgen]
pub async fn start() -> Result<(), JsValue> {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas = document
        .get_element_by_id("tank-canvas")
        .ok_or_else(|| JsValue::from_str("Missing tank canvas"))?
        .dyn_into::<HtmlCanvasElement>()?;
    let speech = document
        .get_element_by_id("tank-speech")
        .ok_or_else(|| JsValue::from_str("Missing speech control"))?
        .dyn_into::<HtmlInputElement>()?;
    let scale = document
        .get_element_by_id("tank-scale")
        .ok_or_else(|| JsValue::from_str("Missing interface size control"))?
        .dyn_into::<HtmlSelectElement>()?;
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(move |cc| {
                let mut visuals = egui::Visuals::dark();
                visuals.panel_fill = Color32::from_rgb(17, 26, 31);
                visuals.window_fill = Color32::from_rgb(22, 34, 40);
                visuals.selection.bg_fill = Color32::from_rgb(23, 88, 76);
                cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
                cc.egui_ctx.set_visuals_of(egui::Theme::Dark, visuals);
                cc.egui_ctx.style_mut(|style| {
                    style.spacing.button_padding = egui::vec2(8.0, 4.0);
                    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
                });
                let app = BrowserApp::new(&cc.egui_ctx, speech)?;
                let change = Closure::<dyn FnMut(web_sys::Event)>::new({
                    let ctx = cc.egui_ctx.clone();
                    move |event: web_sys::Event| {
                        if let Some(select) = event
                            .target()
                            .and_then(|target| target.dyn_into::<HtmlSelectElement>().ok())
                        {
                            apply_scale(&ctx, &select);
                        }
                    }
                });
                apply_scale(&cc.egui_ctx, &scale);
                scale.set_onchange(Some(change.into_js_value().unchecked_ref()));
                Ok(Box::new(app))
            }),
        )
        .await
}

fn apply_scale(ctx: &Context, select: &HtmlSelectElement) {
    if let Ok(percent) = select.value().parse::<u32>() {
        ctx.set_zoom_factor(percent.clamp(100, 150) as f32 / 100.0);
    }
}

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media("(prefers-reduced-motion: reduce)").ok())
        .flatten()
        .is_some_and(|query| query.matches())
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Tab {
    Readings,
    History,
    Events,
    Summary,
    Care,
}

enum Session {
    Tank(Box<Tank>),
    Compare(Comparison),
}

impl Session {
    fn snapshot(&self) -> &TankSnapshot {
        match self {
            Self::Tank(tank) => tank.snapshot(),
            Self::Compare(comparison) => comparison.snapshot(),
        }
    }

    fn seed(&self) -> SimSeed {
        match self {
            Self::Tank(tank) => tank.seed(),
            Self::Compare(comparison) => comparison.sides()[0].tank().seed(),
        }
    }

    fn remaining(&self) -> u32 {
        match self {
            Self::Tank(tank) => tank.remaining(),
            Self::Compare(comparison) => comparison.remaining(),
        }
    }

    fn available_hours(&self) -> u32 {
        match self {
            Self::Tank(tank) => tank.available_hours(),
            Self::Compare(comparison) => comparison.available_hours(),
        }
    }

    fn schedule(&mut self, hours: u32) -> Result<(), String> {
        match self {
            Self::Tank(tank) => tank.schedule(hours).map_err(|error| error.to_string()),
            Self::Compare(comparison) => comparison.schedule(hours),
        }
    }

    fn cancel(&mut self) {
        match self {
            Self::Tank(tank) => tank.cancel(),
            Self::Compare(comparison) => comparison.cancel(),
        }
    }

    /// A failed single tank stops playback; a stopped comparison side does not.
    fn advance_slice(&mut self, has_time: impl FnMut() -> bool) -> Result<(), (String, bool)> {
        match self {
            Self::Tank(tank) => tank
                .advance_slice(has_time)
                .map_err(|error| (error.to_string(), true)),
            Self::Compare(comparison) => {
                let stopped = comparison.advance_slice(has_time);
                if stopped.is_empty() {
                    Ok(())
                } else {
                    Err((stopped.join(" "), false))
                }
            }
        }
    }
}

struct BrowserApp {
    setup: Setup,
    show_setup: bool,
    tank: Option<Session>,
    tab: Tab,
    controls_open: bool,
    form: CareForm,
    plans: plans::Plans,
    playing: bool,
    speed: u32,
    next_play: f64,
    message: Option<Result<String, String>>,
    files: files::Files,
    speech: HtmlInputElement,
    drawing: Drawing,
}

impl BrowserApp {
    fn new(ctx: &Context, speech: HtmlInputElement) -> Result<Self, String> {
        Ok(Self {
            setup: Setup::new()?,
            show_setup: true,
            tank: None,
            tab: Tab::Readings,
            controls_open: false,
            form: CareForm::default(),
            plans: plans::Plans::default(),
            playing: false,
            speed: 24,
            next_play: 0.0,
            message: None,
            files: files::Files::new(ctx.clone())?,
            speech,
            drawing: Drawing::new(prefers_reduced_motion()),
        })
    }

    fn open(&mut self, tank: Session) {
        match &tank {
            Session::Tank(tank) => self.form.pick_source(tank.sources()),
            Session::Compare(comparison) => {
                self.plans = plans::Plans::new(comparison);
                self.form
                    .pick_source(comparison.sides()[0].tank().sources());
            }
        }
        self.tank = Some(tank);
        self.show_setup = false;
        self.tab = Tab::Readings;
        self.controls_open = false;
        self.playing = false;
        self.message = None;
    }

    fn advance(&mut self, ctx: &Context) {
        let Some(tank) = &mut self.tank else { return };
        let clock = web_sys::window().unwrap().performance().unwrap();
        let now = clock.now();
        let result = (|| {
            if self.playing && tank.remaining() == 0 && now >= self.next_play {
                tank.schedule(self.speed).map_err(|error| (error, true))?;
                self.next_play = now + 1_000.0;
            }
            let deadline = now + FRAME_BUDGET_MS;
            tank.advance_slice(|| clock.now() < deadline)
        })();
        if let Err((error, pause)) = result {
            self.playing &= !pause;
            self.message = Some(Err(error));
        }
        if tank.remaining() > 0 {
            ctx.request_repaint();
        } else if tank.available_hours() == 0 {
            self.playing = false;
        } else if self.playing {
            let remaining_ms = (self.next_play - clock.now()).max(0.0);
            ctx.request_repaint_after(Duration::from_secs_f64(remaining_ms / 1_000.0));
        }
    }

    fn header(&mut self, ui: &mut Ui, compact_tank: bool) {
        ui.add_space(7.0);
        ui.horizontal_wrapped(|ui| {
            if !compact_tank {
                ui.label(
                    RichText::new("Tank Simulation")
                        .size(25.0)
                        .strong()
                        .color(ACCENT),
                );
                ui.separator();
            }
            if let Some(tank) = self.tank.as_mut().filter(|_| !self.show_setup) {
                if !compact_tank {
                    ui.label(
                        RichText::new(clock_text(tank.snapshot()))
                            .size(19.0)
                            .strong(),
                    );
                }
                ui.add(egui::Label::new(format!("Seed {}", tank.seed().0)).extend());
                ui.separator();
                if ui.button("New tank").clicked() {
                    self.files.supersede();
                    self.show_setup = true;
                    self.playing = false;
                    tank.cancel();
                    self.message = None;
                }
                match tank {
                    Session::Tank(single) => {
                        if ui.button("Download JSON").clicked() {
                            let result =
                                single.save().map_err(|e| e.to_string()).and_then(|json| {
                                    files::download(&json, "tank-save.json", "application/json")
                                });
                            self.message = Some(result.map(|()| "Download started.".into()));
                        }
                        if ui.button("Compare from here").clicked() {
                            self.files.supersede();
                            self.playing = false;
                            single.cancel();
                            let comparison = Comparison::fork(single);
                            self.message = Some(Ok(format!(
                                "Comparison started at {}. Give each side its own care.",
                                clock_text(single.snapshot())
                            )));
                            self.plans = plans::Plans::new(&comparison);
                            *tank = Session::Compare(comparison);
                        }
                    }
                    Session::Compare(comparison) => {
                        let mut keep = None;
                        for (index, side) in comparison.sides().iter().enumerate() {
                            if ui.button(format!("Keep {}", side.name)).clicked() {
                                keep = Some(index);
                            }
                        }
                        // Mid-batch one side is an hour behind; a file needs both at one hour.
                        let download = ui
                            .add_enabled(
                                comparison.synchronized(),
                                egui::Button::new("Download comparison"),
                            )
                            .on_disabled_hover_text(
                                "Available once both sides reach the same hour.",
                            );
                        if download.clicked() {
                            let result = comparison.save().and_then(|json| {
                                files::download(&json, "tank-comparison.json", "application/json")
                            });
                            self.message = Some(result.map(|()| "Download started.".into()));
                        }
                        if ui.button("Download CSV").clicked() {
                            let result = files::download(
                                &comparison.csv(),
                                "tank-comparison.csv",
                                "text/csv",
                            );
                            self.message = Some(result.map(|()| "Download started.".into()));
                        }
                        if let Some(index) = keep {
                            self.files.supersede();
                            self.playing = false;
                            let Some(Session::Compare(comparison)) = self.tank.take() else {
                                unreachable!()
                            };
                            let name = comparison.sides()[index].name.clone();
                            self.tank = Some(Session::Tank(Box::new(comparison.keep(index))));
                            if self.tab == Tab::Summary {
                                self.tab = Tab::Readings;
                            }
                            self.message =
                                Some(Ok(format!("Kept {name}. Its care rules no longer run.")));
                        }
                    }
                }
            }
            if ui.button("Load JSON").clicked() {
                self.files.pick();
            }
            if ui.button("Speech settings").clicked() {
                let _ = self.speech.focus();
            }
        });
        ui.add_space(7.0);
    }

    fn controls(&mut self, ui: &mut Ui, compact: bool) {
        let tank = self.tank.as_mut().unwrap();
        let ctx = ui.ctx().clone();
        ui.add_space(5.0);
        ui.horizontal_wrapped(|ui| {
            let manual = !self.playing && tank.remaining() > 0;
            for (label, hours) in [("+1 hour", 1), ("+1 day", 24), ("+7 days", 168)] {
                if ui
                    .add_enabled(!self.playing && !manual, egui::Button::new(label))
                    .clicked()
                {
                    self.files.supersede();
                    self.message = tank
                        .schedule(hours)
                        .err()
                        .map(|error| Err(error.to_string()));
                    ctx.request_repaint();
                }
            }
            if compact {
                ui.end_row();
            } else {
                ui.separator();
            }
            let label = if self.playing { "Pause" } else { "Play" };
            if ui.add_enabled(!manual, egui::Button::new(label)).clicked() {
                self.files.supersede();
                self.playing = !self.playing;
                if self.playing {
                    self.next_play = 0.0;
                    ctx.request_repaint();
                } else {
                    tank.cancel();
                }
            }
            let previous_speed = self.speed;
            if compact {
                ui.label("Speed");
            }
            choose(
                ui,
                "speed",
                if compact { "" } else { "Speed" },
                &mut self.speed,
                &SPEEDS.map(|(hours, _)| hours),
                |hours| {
                    SPEEDS
                        .iter()
                        .find(|(speed, _)| *speed == hours)
                        .unwrap()
                        .1
                        .into()
                },
            );
            if self.speed != previous_speed {
                self.files.supersede();
            }
            if manual && ui.button("Stop step").clicked() {
                self.files.supersede();
                tank.cancel();
            }
            if tank.remaining() > 0 {
                ui.spinner();
                ui.label(format!("Running · {} h remaining", tank.remaining()));
            } else {
                ui.label(if self.playing { "Playing" } else { "Paused" });
            }
        });
        ui.add_space(5.0);
    }

    fn care(&mut self, ui: &mut Ui, narrow: bool) {
        let Some(Session::Tank(tank)) = self.tank.as_mut() else {
            return plans::show(self, ui, narrow);
        };
        ui.add_space(10.0);
        ui.heading("Tank care");
        ui.add_space(8.0);
        self.form.show(ui, narrow, tank.sources());
        ui.add_space(7.0);
        if ui.button("Queue action").clicked() {
            self.files.supersede();
            let result = self.form.build().and_then(|action| tank.queue(action));
            self.message = Some(
                result.map(|()| format!("{} queued for the next hour.", self.form.action.label())),
            );
        }
    }

    fn message(&mut self, ui: &mut Ui) {
        let Some(message) = &self.message else { return };
        let dismissed = ui
            .horizontal_wrapped(|ui| {
                match message {
                    Ok(text) => ui.colored_label(ACCENT, text),
                    Err(error) => ui.colored_label(ERROR, error),
                };
                ui.button("Dismiss").clicked()
            })
            .inner;
        if dismissed {
            self.message = None;
        }
    }

    fn tabs(&mut self, ui: &mut Ui, compact: bool, selected: Tab) {
        ui.horizontal_wrapped(|ui| {
            let comparing = matches!(self.tank, Some(Session::Compare(_)));
            for (tab, label) in [
                (Tab::Readings, "Overview"),
                (Tab::History, "History"),
                (Tab::Events, "Events"),
                (Tab::Summary, "Summary"),
                (
                    Tab::Care,
                    if comparing { "Care plans" } else { "Tank care" },
                ),
            ] {
                if (tab != Tab::Care || compact)
                    && (tab != Tab::Summary || comparing)
                    && ui
                        .add(egui::Button::selectable(selected == tab, label))
                        .clicked()
                {
                    self.tab = tab;
                    self.controls_open = false;
                }
            }
        });
        ui.separator();
    }
}

impl eframe::App for BrowserApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let viewport = ctx.content_rect();
        let compact = viewport.width() < NARROW_WIDTH || viewport.height() < SHORT_HEIGHT;
        // Keep a scrollable viewport even when the tab row wraps at high magnification.
        let inline_tabs = viewport.height() < 200.0;
        let desktop_size = egui::Spacing::default().interact_size;
        let control_size = if compact {
            egui::Vec2::splat(TOUCH_SIZE)
        } else {
            desktop_size
        };
        if ctx.style().spacing.interact_size != control_size {
            ctx.style_mut(|style| {
                style.spacing.interact_size = control_size;
                let defaults = egui::Style::default();
                for kind in [egui::TextStyle::Body, egui::TextStyle::Button] {
                    let mut font = defaults.text_styles[&kind].clone();
                    if compact {
                        font.size = 14.0;
                    }
                    style.text_styles.insert(kind, font);
                }
            });
        }
        ctx.options_mut(|options| options.screen_reader = self.speech.checked());
        if !self.show_setup {
            self.advance(ctx);
        }
        self.drawing.begin_frame(self.playing);
        if !compact {
            egui::TopBottomPanel::top("header").show(ctx, |ui| self.header(ui, false));
        }
        if self.show_setup {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if compact {
                            self.header(ui, false);
                        }
                        ui.set_max_width(560.0);
                        ui.add_space(15.0);
                        ui.heading("Set up your tank");
                        ui.add_space(10.0);
                        self.setup.show(ui, &mut self.message, compact);
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            let label = if self.tank.is_some() {
                                "Replace tank"
                            } else {
                                "Start tank"
                            };
                            let start = ui
                                .button(RichText::new(label).strong().color(ACCENT))
                                .clicked();
                            let compare = ui.button("Start a comparison").clicked();
                            if start || compare {
                                self.files.supersede();
                                match self.setup.start() {
                                    Ok(tank) if compare => {
                                        self.open(Session::Compare(Comparison::fork(&tank)))
                                    }
                                    Ok(tank) => self.open(Session::Tank(Box::new(tank))),
                                    Err(error) => self.message = Some(Err(error)),
                                }
                            }
                            if self.tank.is_some() && ui.button("Back to tank").clicked() {
                                self.files.supersede();
                                self.show_setup = false;
                                self.message = None;
                            }
                        });
                        self.message(ui);
                    });
            });
        } else {
            if !compact {
                egui::TopBottomPanel::top("time").show(ctx, |ui| self.controls(ui, false));
                egui::SidePanel::right("care")
                    .resizable(false)
                    .exact_width(262.0)
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.care(ui, false);
                            self.message(ui);
                        });
                    });
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                let comparing = matches!(self.tank, Some(Session::Compare(_)));
                let visible_tab = |tab| {
                    if (!compact && tab == Tab::Care) || (!comparing && tab == Tab::Summary) {
                        Tab::Readings
                    } else {
                        tab
                    }
                };
                if !inline_tabs {
                    self.tabs(ui, compact, visible_tab(self.tab));
                }
                egui::ScrollArea::vertical()
                    .id_salt((compact, visible_tab(self.tab)))
                    .auto_shrink([!compact, true])
                    .show(ui, |ui| {
                        if inline_tabs {
                            self.tabs(ui, compact, visible_tab(self.tab));
                        }
                        if compact {
                            let clock = clock_text(self.tank.as_ref().unwrap().snapshot());
                            controls_bar(ui, &mut self.controls_open, &clock);
                            if self.controls_open {
                                self.header(ui, true);
                                self.controls(ui, true);
                            }
                            self.message(ui);
                        }
                        if self.show_setup {
                            return;
                        }
                        self.drawing.set_playing(self.playing);
                        match (visible_tab(self.tab), self.tank.as_ref().unwrap()) {
                            (Tab::Care, _) => self.care(ui, true),
                            (Tab::Readings, Session::Tank(tank)) => {
                                self.drawing.single(ui, tank);
                                readings::overview(ui, tank.snapshot())
                            }
                            (Tab::History, Session::Tank(tank)) => {
                                readings::history(ui, &[("", tank.history())], compact)
                            }
                            (Tab::Events, Session::Tank(tank)) => readings::events(
                                ui,
                                tank.events().iter().rev().map(|event| ("", event)),
                            ),
                            (Tab::Readings, Session::Compare(comparison)) => {
                                readings::compare_overview(ui, comparison, &mut self.drawing)
                            }
                            (Tab::History, Session::Compare(comparison)) => {
                                readings::compare_history(ui, comparison, compact)
                            }
                            (Tab::Events, Session::Compare(comparison)) => {
                                readings::compare_events(ui, comparison)
                            }
                            (_, Session::Compare(comparison)) => readings::summary(ui, comparison),
                            (Tab::Summary, Session::Tank(_)) => unreachable!(),
                        }
                    });
            });
        }

        self.drawing.end_frame(ctx);

        // Let a pointer click finish before a load can replace its tank.
        if let Some(result) = self.files.take(ctx) {
            match result.and_then(|json| compare::load(&json)) {
                Ok(Loaded::Tank(tank)) => {
                    self.open(Session::Tank(tank));
                    self.message = Some(Ok("Save loaded.".into()));
                }
                Ok(Loaded::Comparison(comparison)) => {
                    self.open(Session::Compare(comparison));
                    self.message = Some(Ok("Comparison loaded.".into()));
                }
                Err(error) => self.message = Some(Err(error)),
            }
            ctx.request_repaint();
        }
    }
}

struct CareForm {
    action: ActionKind,
    values: [String; ActionKind::ALL.len()],
    water_source: String,
    aeration: bool,
}

impl Default for CareForm {
    fn default() -> Self {
        Self {
            action: ActionKind::Feed,
            values: ActionKind::ALL.map(|kind| kind.field().1.into()),
            water_source: String::new(),
            aeration: true,
        }
    }
}

impl CareForm {
    fn show<'a>(&mut self, ui: &mut Ui, narrow: bool, sources: impl Iterator<Item = &'a str>) {
        choose(
            ui,
            "action",
            "",
            &mut self.action,
            &ActionKind::ALL,
            |kind| kind.label().into(),
        );
        ui.add_space(8.0);
        if self.action == ActionKind::WaterChange {
            let sources: Vec<String> = sources.map(str::to_owned).collect();
            // Each tank or comparison side has its own catalog.
            if !sources.contains(&self.water_source) {
                self.pick_source(sources.iter().map(String::as_str));
            }
            choose(
                ui,
                "care-water",
                "Source water",
                &mut self.water_source,
                &sources,
                source_label,
            );
        }
        if self.action == ActionKind::Aeration {
            ui.checkbox(&mut self.aeration, "Enabled");
        }
        let (field, _, range) = self.action.field();
        ui.label(field);
        ui.add(
            egui::TextEdit::singleline(&mut self.values[self.action as usize])
                .desired_width(150.0)
                .min_size(egui::vec2(0.0, if narrow { TOUCH_SIZE } else { 0.0 }))
                .char_limit(32),
        );
        ui.weak(range);
    }

    /// Select `moderate` water when offered, else the first source.
    fn pick_source<'a>(&mut self, sources: impl Iterator<Item = &'a str>) {
        let sources: Vec<&str> = sources.collect();
        self.water_source = sources
            .iter()
            .find(|id| **id == "moderate")
            .or(sources.first())
            .copied()
            .unwrap_or_default()
            .to_owned();
    }

    fn build(&self) -> Result<tank_core::PlayerAction, String> {
        self.action.build(
            &self.values[self.action as usize],
            &self.water_source,
            self.aeration,
        )
    }

    /// Fill the form from an existing action.
    fn fill(&mut self, action: &tank_core::PlayerAction) {
        let (kind, value) = ActionKind::split(action);
        self.action = kind;
        self.values[kind as usize] = value;
        match action {
            tank_core::PlayerAction::WaterChangePercent {
                source_profile_id, ..
            } => self.water_source.clone_from(source_profile_id),
            tank_core::PlayerAction::ChangeAeration { enabled, .. } => self.aeration = *enabled,
            _ => {}
        }
    }
}

struct Setup {
    scenario: &'static str,
    seed: String,
    options: StartupOverrides,
}

impl Setup {
    fn new() -> Result<Self, String> {
        let scenario = "nano_cycle";
        let options = startup_defaults_for_scenario(scenario).map_err(|e| e.to_string())?;
        let seed = ((js_sys::Math::random() * (1u64 << 53) as f64) as u64).to_string();
        Ok(Self {
            scenario,
            seed,
            options,
        })
    }

    fn start(&self) -> Result<Tank, String> {
        let seed = self
            .seed
            .trim()
            .parse()
            .map(SimSeed)
            .map_err(|_| "Seed must be a whole number from 0 to 18446744073709551615.")?;
        Tank::start(self.scenario, seed, self.options.clone())
    }

    fn show(&mut self, ui: &mut Ui, message: &mut Option<Result<String, String>>, narrow: bool) {
        let column_width = if narrow {
            ((ui.available_width() - 18.0) / 2.0).clamp(1.0, 154.0)
        } else {
            f32::INFINITY
        };
        egui::Grid::new("setup-fields")
            .num_columns(2)
            .max_col_width(column_width)
            .spacing([18.0, 8.0])
            .show(ui, |ui| {
                let previous = self.scenario;
                ui.label("Scenario");
                choose(
                    ui,
                    "scenario",
                    "",
                    &mut self.scenario,
                    default_scenario_ids(),
                    source_label,
                );
                if previous != self.scenario {
                    match startup_defaults_for_scenario(self.scenario) {
                        Ok(options) => self.options = options,
                        Err(error) => {
                            self.scenario = previous;
                            *message = Some(Err(error.to_string()));
                        }
                    }
                }
                ui.end_row();

                let options = &mut self.options;
                ui.label("Source water");
                let source = options
                    .source_water_profile_id
                    .as_deref()
                    .unwrap_or_default();
                let mut selected = source;
                choose(
                    ui,
                    "startup-water",
                    "",
                    &mut selected,
                    startup_source_water_ids(),
                    source_label,
                );
                if source != selected {
                    options.source_water_profile_id = Some(selected.into());
                }
                ui.end_row();

                ui.label("Seed");
                ui.add(
                    egui::TextEdit::singleline(&mut self.seed)
                        .desired_width(if narrow { 154.0 } else { 192.0 })
                        .min_size(egui::vec2(0.0, if narrow { TOUCH_SIZE } else { 0.0 }))
                        .char_limit(24),
                );
                ui.end_row();

                ui.label("Tank size");
                choose(
                    ui,
                    "size",
                    "",
                    &mut options.geometry.size_scale,
                    &[0.8, 1.0, 1.25],
                    |scale| {
                        match scale {
                            0.8 => "Compact",
                            1.25 => "Large",
                            _ => "Baseline",
                        }
                        .into()
                    },
                );
                ui.end_row();
                ui.label("Fill");
                choose(
                    ui,
                    "fill",
                    "",
                    &mut options.geometry.fill_ratio,
                    &[0.75, 0.9, 1.0],
                    |ratio| format!("{:.0}%", ratio * 100.0),
                );
                ui.end_row();

                option_row(
                    ui,
                    "Substrate",
                    &mut options.substrate_preset,
                    StartupSubstratePreset::ALL,
                    StartupSubstratePreset::label,
                );
                option_row(
                    ui,
                    "Plants",
                    &mut options.plant_selection,
                    StartupPlantSelection::ALL,
                    StartupPlantSelection::label,
                );
                option_row(
                    ui,
                    "Photoperiod",
                    &mut options.light_preset,
                    StartupLightPreset::ALL,
                    StartupLightPreset::label,
                );
                option_row(
                    ui,
                    "Heater",
                    &mut options.heater_preset,
                    StartupHeaterPreset::ALL,
                    StartupHeaterPreset::label,
                );

                ui.label("Equipment");
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(options.filter_enabled.get_or_insert(true), "Filter");
                    ui.checkbox(options.aeration_enabled.get_or_insert(false), "Aeration");
                });
                ui.end_row();

                ui.label("Starting adult shrimp");
                choose(
                    ui,
                    "stock",
                    "",
                    options.initial_adult_shrimp_count.get_or_insert(0),
                    &[0, 5, 10, 15, 20],
                    |count| count.to_string(),
                );
                ui.end_row();
            });
    }
}

fn option_row<T: Copy + PartialEq, const N: usize>(
    ui: &mut Ui,
    label: &'static str,
    value: &mut Option<T>,
    options: [T; N],
    name: impl Fn(T) -> &'static str,
) {
    ui.label(label);
    choose(ui, label, "", value, &options.map(Some), |choice| {
        choice.map(&name).unwrap_or("Scenario default").into()
    });
    ui.end_row();
}

fn choose<T: Clone + PartialEq>(
    ui: &mut Ui,
    id: &'static str,
    label: &str,
    value: &mut T,
    options: &[T],
    name: impl Fn(T) -> String,
) {
    let selected = name(value.clone());
    let combo = ComboBox::new(id, label)
        .selected_text(&selected)
        .show_ui(ui, |ui| {
            for option in options {
                ui.selectable_value(value, option.clone(), name(option.clone()));
            }
        });
    combo.response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, ui.is_enabled(), &selected)
    });
}

/// The compact layout's Tank controls toggle, with an arrow that points
/// right while closed and down while open.
fn controls_bar(ui: &mut Ui, open: &mut bool, clock: &str) {
    let arrow = egui::Id::new("controls-arrow");
    let size = egui::Vec2::splat(ui.text_style_height(&egui::TextStyle::Button) * 0.8);
    let label = format!("Tank controls · {clock}");
    let bar = egui::Button::selectable(*open, (egui::Atom::custom(arrow, size), label)).atom_ui(ui);
    if bar.response.clicked() {
        *open = !*open;
    }
    if let Some(rect) = bar.rect(arrow) {
        let icon = bar.response.clone().with_new_rect(rect);
        egui::collapsing_header::paint_default_icon(ui, if *open { 1.0 } else { 0.0 }, &icon);
    }
}

fn source_label(id: impl AsRef<str>) -> String {
    id.as_ref().replace('_', " ")
}

fn clock_text(view: &TankSnapshot) -> String {
    hour_text(u64::from(view.day) * 24 + u64::from(view.hour))
}

/// Hours since day 0, 00:00, as the tank clock shows them.
fn hour_text(hour: u64) -> String {
    format!("Day {} · {:02}:00", hour / 24, hour % 24)
}
