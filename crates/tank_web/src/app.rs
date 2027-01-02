//! The page's state: one tank or a comparison, playback, and what the page shows.
//!
//! The page sends [`Command`]s as JSON, calls [`App::tick`] every frame and
//! draws [`App::view`]. Nothing here needs a browser.

use std::mem::discriminant;

use serde::Deserialize;
use serde_json::{json, Value};
use tank_core::{GlassCells, GlassPane, GlassPart, PlayerAction};

use crate::{
    action::ActionKind,
    compare::{self, Comparison, Loaded, Rule, LETTERS, MAX_NAME_CHARS, MAX_RULES},
    model::Tank,
    quick::{preferred_source, Equipment, Flow, QuickAction, QuickResult, HOUR_S},
    readings,
    scene::{describe, expected, Scene, BASE_DRAWN_SHRIMP, MAX_DRAWN_SHRIMP, SHELL_SAID},
    setup::{plain, Setup},
};

/// Simulated seconds a second, the caption and what a screen reader says, which holds the caption
/// so that a voice command can name the button.
const SPEEDS: [(u32, &str, &str); 4] = [
    (1, "Real time", "Play in real time"),
    (3_600, "1 hour/s", "Fast forward, 1 hour/s"),
    (86_400, "1 day/s", "Fast forward, 1 day/s"),
    (604_800, "7 days/s", "Fast forward, 7 days/s"),
];
/// Hours, the caption and what a screen reader says.
const STEPS: [(u32, &str, &str); 3] = [
    (1, "+1 hour", "Skip ahead, +1 hour"),
    (24, "+1 day", "Skip ahead, +1 day"),
    (168, "+7 days", "Skip ahead, +7 days"),
];
/// Most time that passes in one frame, however slow it was.
const MOST_MS: f64 = 1_000.0;
/// No hour starts after this much of a frame, so that a slice never holds one up.
const FRAME_BUDGET_MS: f64 = 5.0;
const MAX_FILE_BYTES: usize = 1024 * 1024;

/// Hours since day 0, 00:00, as the tank clock shows them.
pub fn hour_text(hour: u64) -> String {
    format!("Day {} · {:02}:00", hour / 24, hour % 24)
}

/// The clock between the engine's whole hours, and how fast it runs.
struct Playback {
    playing: bool,
    /// Simulated seconds a second.
    speed: u32,
    /// When time last passed, or none before the first frame that plays.
    last_ms: Option<f64>,
    /// Seconds past the tank's hour, while hours are still running and once they
    /// are done. They are the same when none are.
    into_s: [f64; 2],
    /// The same for each side as last shown, where it stays when that side stops.
    shown_s: [f64; 2],
}

impl Playback {
    fn new() -> Self {
        Self {
            playing: false,
            speed: SPEEDS[0].0,
            last_ms: None,
            into_s: [0.0; 2],
            shown_s: [0.0; 2],
        }
    }

    fn play(&mut self) {
        self.playing = true;
        self.last_ms = None;
    }

    /// Let time pass until `now_ms`. Returns the hours that are over with it.
    fn pass(&mut self, now_ms: f64) -> u32 {
        let last_ms = self.last_ms.replace(now_ms).unwrap_or(now_ms);
        let passed_ms = (now_ms - last_ms).clamp(0.0, MOST_MS);
        let into_s = self.into_s[1] + passed_ms / 1_000.0 * f64::from(self.speed);
        let hours = (into_s / HOUR_S).floor();
        self.into_s[1] = (into_s - hours * HOUR_S).max(0.0);
        hours as u32
    }

    /// The hours that were running are done.
    fn settle(&mut self) {
        self.into_s[0] = self.into_s[1];
    }

    /// The hours that were still to run no longer will. The clock stays where it
    /// is, never earlier than what it showed.
    fn hold(&mut self) {
        self.into_s = [self.into_s[0].max(self.into_s[1]); 2];
    }

    fn status(&self, remaining: u32) -> String {
        match (self.playing, remaining) {
            (true, _) => "Playing".into(),
            (false, 0) => "Paused".into(),
            (false, hours) => format!("Running · {hours} h left"),
        }
    }
}

enum Session {
    Tank(Box<Tank>),
    Compare(Comparison),
}

impl Session {
    /// Both sides' names and tanks, or the single tank with no name.
    fn tanks(&self) -> Vec<(&str, &Tank)> {
        match self {
            Self::Tank(tank) => vec![("", tank)],
            Self::Compare(comparison) => comparison
                .sides()
                .iter()
                .map(|side| (side.name.as_str(), side.tank()))
                .collect(),
        }
    }

    fn tank(&self, side: usize) -> &Tank {
        match self {
            Self::Tank(tank) => tank,
            Self::Compare(comparison) => comparison.sides()[side].tank(),
        }
    }

    /// The tank for care by hand.
    fn running(&mut self, side: usize) -> Result<&mut Tank, String> {
        match self {
            Self::Tank(tank) => Ok(tank),
            Self::Compare(comparison) => comparison.side_mut(side)?.running(),
        }
    }

    fn check_side(&self, side: usize) -> Result<(), String> {
        if side <= usize::from(matches!(self, Self::Compare(_))) {
            Ok(())
        } else {
            Err("No such side.".into())
        }
    }

    fn hours(&self) -> [u64; 2] {
        match self {
            Self::Tank(tank) => [tank.hour(); 2],
            Self::Compare(comparison) => {
                comparison.sides().each_ref().map(|side| side.tank().hour())
            }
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

    /// Whether the tank shown has hours of the batch left to run.
    fn is_behind(&self, side: usize) -> bool {
        match self {
            Self::Tank(tank) => tank.remaining() > 0,
            Self::Compare(comparison) => comparison.is_behind(side),
        }
    }

    /// Care that the hour under way applies to the tank of `side`, in order, or
    /// why that hour will fail.
    fn waiting(&self, side: usize) -> Result<Vec<PlayerAction>, String> {
        match self {
            Self::Tank(tank) => Ok(tank.queued_actions()),
            Self::Compare(comparison) => comparison.sides()[side].waiting(),
        }
    }

    /// The equipment as the picture shows it, with the care that waits.
    fn shown_equipment(&self, side: usize) -> Equipment {
        let care = self.waiting(side).unwrap_or_default();
        self.tank(side).equipment_after(&care)
    }

    /// Why time cannot run on, if it cannot.
    fn check_clock(&mut self) -> Result<(), String> {
        if self.remaining() == 0 && self.available_hours() == 0 {
            // Scheduling names the reason.
            self.schedule(1)?;
        }
        Ok(())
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
                let stopped = comparison.advance_frame(has_time);
                if stopped.is_empty() {
                    Ok(())
                } else {
                    Err((stopped.join(" "), false))
                }
            }
        }
    }
}

/// What the last one-tap care did.
struct Notice {
    side: usize,
    /// What the tap did and to what, or why it could not.
    result: Result<(QuickResult, String), String>,
    /// The tank's hour at the tap. Queued care has run once the clock moves on.
    hour: u64,
}

impl Notice {
    fn text(&self, tank: &Tank, still: bool) -> Option<Result<String, String>> {
        let waiting = self.hour == tank.hour();
        Some(match &self.result {
            Ok((QuickResult::Queued, what)) if waiting => {
                let queued = match tank.queued_actions().len() {
                    0 | 1 => String::new(),
                    queued => format!(" ({queued} waiting)"),
                };
                let hint = if still { " Time is paused." } else { "" };
                let at = readings_follow(tank);
                Ok(format!("{what}. Readings follow at {at}{queued}.{hint}"))
            }
            Ok((QuickResult::TakenBack, what)) if waiting => Ok(format!("{what}: undone.")),
            Ok((QuickResult::Queued, what)) => {
                Ok(format!("{what}: done at {}.", hour_text(self.hour)))
            }
            Err(error) if waiting => Err(error.clone()),
            Ok((QuickResult::TakenBack, _)) | Err(_) => return None,
        })
    }
}

/// When the hour under way ends and the engine runs it.
fn readings_follow(tank: &Tank) -> String {
    format!("{:02}:00", (tank.hour() + 1) % 24)
}

/// A care action as the form holds it. The engine owns validation.
#[derive(Deserialize)]
pub struct CareForm {
    kind: usize,
    value: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    enabled: bool,
    /// Which of [`GlassPane::ALL`].
    #[serde(default)]
    pane: usize,
    /// Which of [`GlassPart::NAMED`], or after them the cells of the rule under edit.
    #[serde(default)]
    part: usize,
}

impl CareForm {
    fn kind(&self) -> Result<ActionKind, String> {
        let kind = ActionKind::ALL.get(self.kind).copied();
        kind.ok_or_else(|| "No such care action.".into())
    }

    fn build(&self, edited: Option<&PlayerAction>) -> Result<PlayerAction, String> {
        let part = match edited {
            Some(PlayerAction::CleanGlass { part, .. }) if self.part == GlassPart::NAMED.len() => {
                *part
            }
            _ => part_at(self.part)?,
        };
        self.kind()?.build(
            &self.value,
            &self.source,
            self.enabled,
            (pane_at(self.pane)?, part),
        )
    }
}

fn pane_at(index: usize) -> Result<GlassPane, String> {
    let pane = GlassPane::ALL.get(index).copied();
    pane.ok_or_else(|| "No such pane.".into())
}

/// The part of a pane at `index` of [`GlassPart::NAMED`].
fn part_at(index: usize) -> Result<GlassPart, String> {
    let part = GlassPart::NAMED.get(index).copied();
    part.ok_or_else(|| "No such part of a pane.".into())
}

/// Everything the page can ask for.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    Scenario {
        id: String,
    },
    Shrimp {
        id: String,
    },
    /// Switch to the tank that suits the chosen shrimp.
    Fit,
    Pick {
        field: String,
        index: usize,
    },
    Seed {
        text: String,
    },
    Start {
        compare: bool,
    },
    NewTank,
    Back,
    /// Run on at the last speed.
    Play,
    Pause,
    /// Run at `rate` simulated seconds a second.
    Speed {
        rate: u32,
    },
    Step {
        hours: u32,
    },
    Source {
        side: usize,
        id: String,
    },
    Quick {
        side: usize,
        index: usize,
        /// Which of [`GlassPart::NAMED`] a tap on a pane cleans.
        #[serde(default)]
        part: usize,
    },
    /// Wipe the cells that the pointer passed on one of [`GlassPane::ALL`].
    Rub {
        side: usize,
        pane: usize,
        cells: GlassCells,
        /// Whether they go on with the rubbing before, which stays one care action.
        again: bool,
    },
    /// Take the last rubbing of a pane back, if the hour has not run it.
    Unrub {
        side: usize,
        pane: usize,
    },
    Care {
        side: usize,
        form: CareForm,
        /// The rule under edit, whose cells the form may name.
        #[serde(default)]
        index: Option<usize>,
    },
    Rule {
        side: usize,
        /// The rule to replace, or none to add one.
        index: Option<usize>,
        form: CareForm,
        every: String,
        at: String,
    },
    RemoveRule {
        side: usize,
        index: usize,
    },
    Rename {
        side: usize,
        name: String,
    },
    Compare,
    Keep {
        side: usize,
    },
    /// The browser has taken the file that [`App::file`] gave.
    Downloaded,
    Dismiss,
}

/// What the page has open, which decides what [`App::view`] adds.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Showing {
    panel: String,
    side: usize,
    low: bool,
    /// Which of [`GlassPart::NAMED`] the pane buttons clean.
    part: usize,
    chart: String,
    /// Most events to list.
    events: usize,
}

pub struct App {
    setup: Setup,
    /// The tank that the setup choices make, drawn behind the setup card.
    preview: Tank,
    show_setup: bool,
    session: Option<Session>,
    playback: Playback,
    notice: Option<Notice>,
    /// The water picked for changes, by side.
    source: [String; 2],
    message: Option<Result<String, String>>,
    /// The newest file load. Any later action or load makes an older one stale.
    load: u32,
    pending_load: Option<u32>,
}

impl App {
    pub fn new(seed: String) -> Result<Self, String> {
        let setup = Setup::new(seed)?;
        Ok(Self {
            preview: setup.preview()?,
            setup,
            show_setup: true,
            session: None,
            playback: Playback::new(),
            notice: None,
            source: Default::default(),
            message: None,
            load: 0,
            pending_load: None,
        })
    }

    pub fn run(&mut self, command: Command) {
        if !matches!(command, Command::Dismiss | Command::Downloaded) {
            self.pending_load = None;
        }
        match self.apply(command) {
            Ok(Some(text)) => self.message = Some(Ok(text)),
            Ok(None) => {}
            Err(error) => self.message = Some(Err(error)),
        }
    }

    /// Returns what to tell the user, if anything.
    fn apply(&mut self, command: Command) -> Result<Option<String>, String> {
        match command {
            Command::Scenario { id } => {
                self.setup.choose_scenario(&id)?;
                self.preview = self.setup.preview()?;
            }
            Command::Shrimp { id } => {
                self.setup.choose_shrimp(&id)?;
                self.preview = self.setup.preview()?;
            }
            Command::Fit => {
                self.setup.fit()?;
                self.preview = self.setup.preview()?;
            }
            Command::Pick { field, index } => {
                self.setup.choose(&field, index)?;
                self.preview = self.setup.preview()?;
            }
            Command::Seed { text } => {
                self.setup.seed = text;
                self.preview = self.setup.preview()?;
            }
            Command::Start { compare } => {
                let tank = self.setup.start()?;
                if compare {
                    self.open(Session::Compare(Comparison::fork(&tank)));
                } else {
                    self.open(Session::Tank(Box::new(tank)));
                    self.playback.play();
                }
            }
            Command::Downloaded => return Ok(Some("Download started.".into())),
            Command::Dismiss => self.message = None,
            command => return self.apply_to_session(command),
        }
        Ok(None)
    }

    fn apply_to_session(&mut self, command: Command) -> Result<Option<String>, String> {
        let clocks = [0, 1].map(|side| self.clock(side));
        let session = self.session.as_mut().ok_or("No tank is running.")?;
        let mut told = None;
        match command {
            Command::NewTank => {
                self.show_setup = true;
                self.playback.playing = false;
                session.cancel();
                self.playback.hold();
                self.message = None;
            }
            Command::Back => {
                self.show_setup = false;
                self.message = None;
            }
            Command::Play if self.playback.playing => {}
            // The rest of a manual step comes first.
            Command::Play => {
                session.check_clock()?;
                self.playback.play();
            }
            Command::Speed { rate } => {
                if !SPEEDS.iter().any(|(speed, ..)| *speed == rate) {
                    return Err("No such speed.".into());
                }
                session.check_clock()?;
                if !self.playback.playing {
                    self.playback.play();
                } else if rate != self.playback.speed {
                    // Hours of the old speed still to run would delay the new one.
                    session.cancel();
                    self.playback.hold();
                }
                self.playback.speed = rate;
            }
            Command::Pause => {
                self.playback.playing = false;
                session.cancel();
                self.playback.hold();
            }
            Command::Step { hours } if !(1..=STEPS[2].0).contains(&hours) => {
                return Err("A step must be 1 to 168 hours.".into());
            }
            Command::Step { .. } if self.playback.playing || session.remaining() > 0 => {}
            Command::Step { hours } => {
                self.message = None;
                session.schedule(hours)?;
            }
            Command::Source { side, id } => {
                session.check_side(side)?;
                if !session.tank(side).sources().any(|source| source == id) {
                    return Err(format!("Water source `{id}` is not in this tank."));
                }
                self.source[side] = id;
            }
            Command::Rub {
                side,
                pane,
                cells,
                again,
            } => {
                session.check_side(side)?;
                let pane = pane_at(pane)?;
                let hour = session.tank(side).hour();
                let tank = session.running(side);
                let result = tank.and_then(|tank| tank.rub(pane, cells, again));
                let what = format!("Rubbing {pane}");
                let result = result.and_then(|()| match session.waiting(side) {
                    Ok(_) => Ok((QuickResult::Queued, what)),
                    Err(why) => Err(format!("{what}: not given. {why}")),
                });
                self.notice = Some(Notice { side, result, hour });
            }
            Command::Unrub { side, pane } => {
                session.check_side(side)?;
                let pane = pane_at(pane)?;
                let hour = session.tank(side).hour();
                if session.running(side)?.take_back(QuickAction::Rub(pane))? {
                    let result = Ok((QuickResult::TakenBack, format!("Rubbing {pane}")));
                    self.notice = Some(Notice { side, result, hour });
                }
            }
            Command::Quick { side, index, part } => {
                session.check_side(side)?;
                let quick = QuickAction::ALL.get(index).ok_or("No such care action.")?;
                let quick = quick.with_part(part_at(part)?);
                let tank = session.tank(side);
                // The other side may have offered different water.
                let source = preferred_source(Some(&self.source[side]), tank.sources()).to_owned();
                let planned = session.shown_equipment(side);
                if !quick.available(&planned) {
                    return Err("This tank has no such equipment.".into());
                }
                let mut what = quick.label(&planned).to_string();
                if quick == QuickAction::WaterChange {
                    what += &format!(" ({})", plain(&source).to_lowercase());
                }
                let hour = tank.hour();
                let result = match session {
                    Session::Tank(tank) => tank.queue_quick(quick, &source),
                    Session::Compare(comparison) => {
                        comparison.side_mut(side)?.queue_quick(quick, &source)
                    }
                };
                let was_on = quick.is_on(&planned);
                let overruled = |planned: &Equipment| match quick {
                    QuickAction::Flow(flow) => planned.flow() != Some(flow),
                    _ => was_on.is_some() && was_on == quick.is_on(planned),
                };
                let planned = session.shown_equipment(side);
                if result == Ok(QuickResult::TakenBack) {
                    // Name the tap that no longer waits, which the button offers again.
                    what = quick.label(&planned).to_string();
                } else if quick == QuickAction::Light
                    && was_on == Some(false)
                    && !planned.lit_at(clocks[side])
                {
                    if let Some([from, _]) = planned.lit_hours() {
                        let minutes = (from * 60.0).round() as u32;
                        what += &format!(" (lamp from {:02}:{:02})", minutes / 60, minutes % 60);
                    }
                }
                let refused = session.waiting(side).err();
                let result = match (result, refused) {
                    (Ok(QuickResult::Queued), Some(why)) => {
                        Err(format!("{what}: not given. {why}"))
                    }
                    (Ok(QuickResult::Queued), None) if overruled(&planned) => {
                        Err(format!("{what}: overruled by a rule due this hour."))
                    }
                    (result, _) => result.map(|result| (result, what)),
                };
                self.notice = Some(Notice { side, result, hour });
            }
            Command::Care { side, form, index } => {
                session.check_side(side)?;
                let action = form.build(match session {
                    Session::Tank(_) => None,
                    Session::Compare(comparison) => index
                        .and_then(|index| comparison.sides()[side].rules.get(index))
                        .map(|rule| &rule.action),
                })?;
                let label = form.kind()?.label();
                let on = match session {
                    Session::Tank(tank) => {
                        tank.queue(action)?;
                        String::new()
                    }
                    Session::Compare(comparison) => {
                        let side = comparison.side_mut(side)?;
                        side.queue(action)?;
                        format!(" on {}", side.name)
                    }
                };
                session
                    .waiting(side)
                    .map_err(|why| format!("{label} queued{on}, but not given. {why}"))?;
                let at = readings_follow(session.tank(side));
                told = Some(format!("{label} queued{on}. Readings follow at {at}."));
            }
            Command::Compare => {
                let Session::Tank(tank) = session else {
                    return Err("A comparison is already running.".into());
                };
                self.playback.playing = false;
                self.playback.hold();
                self.notice = None;
                told = Some(format!(
                    "Comparison started at {}. Give each side its own care.",
                    hour_text(tank.hour())
                ));
                self.source[1] = self.source[0].clone();
                self.session = Some(Session::Compare(Comparison::fork(tank)));
            }
            command => {
                let Session::Compare(comparison) = session else {
                    return Err("No comparison is running.".into());
                };
                match command {
                    Command::Rule {
                        side,
                        index,
                        form,
                        every,
                        at,
                    } => {
                        let side = comparison.side_mut(side)?;
                        let edited = index.and_then(|index| side.rules.get(index));
                        let action = form.build(edited.map(|rule| &rule.action))?;
                        told = Some(if let Some(index) = index {
                            let from_day = side.rules.get(index).ok_or("No such rule.")?.from_day;
                            let rule = Rule::new(action, &every, &at, from_day)?;
                            side.replace_rule(index, rule)?;
                            format!("Rule {} updated on {}.", index + 1, side.name)
                        } else {
                            let day = side.tank().snapshot().day;
                            side.add_rule(Rule::new(action, &every, &at, day)?)?;
                            format!("Rule added to {}.", side.name)
                        });
                    }
                    Command::RemoveRule { side, index } => {
                        let side = comparison.side_mut(side)?;
                        if index >= side.rules.len() {
                            return Err("No such rule.".into());
                        }
                        side.rules.remove(index);
                        told = Some(format!("Rule {} removed from {}.", index + 1, side.name));
                    }
                    Command::Rename { side: index, name } => {
                        let side = comparison.side_mut(index)?;
                        let name: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
                        side.name = match name.trim_end() {
                            "" => LETTERS[index].into(),
                            name => name.into(),
                        };
                    }
                    Command::Keep { side } => {
                        told = Some(format!(
                            "Kept {}. Its care rules no longer run.",
                            comparison.side_mut(side)?.name
                        ));
                        self.playback.playing = false;
                        self.playback.into_s = [self.past_hour_s(side); 2];
                        self.notice = None;
                        let Some(Session::Compare(comparison)) = self.session.take() else {
                            unreachable!()
                        };
                        let kept = comparison.keep(side).ok_or("No such side.")?;
                        self.source.swap(0, side);
                        self.session = Some(Session::Tank(Box::new(kept)));
                    }
                    _ => return Err("No such command.".into()),
                }
            }
        }
        Ok(told)
    }

    /// Show `session` paused at its hour, to run in real time.
    fn open(&mut self, session: Session) {
        self.source = [0, 1].map(|side| session.tank(side).opening_source().to_owned());
        self.session = Some(session);
        self.show_setup = false;
        self.playback = Playback::new();
        self.notice = None;
        self.message = None;
    }

    /// Seconds since day 0, 00:00 on the clock of `side`, never earlier than before.
    pub fn clock(&self, side: usize) -> f64 {
        if side >= LETTERS.len() {
            return 0.0;
        }
        let hour = |session: &Session| session.tank(side).hour() as f64;
        self.session.as_ref().map_or(0.0, hour) * HOUR_S + self.past_hour_s(side)
    }

    /// Seconds past the hour of `side`.
    fn past_hour_s(&self, side: usize) -> f64 {
        match &self.session {
            None => 0.0,
            // Its clock stopped with it.
            Some(Session::Compare(comparison)) if comparison.sides()[side].stopped().is_some() => {
                self.playback.shown_s[side]
            }
            Some(session) => self.playback.into_s[usize::from(!session.is_behind(side))],
        }
    }

    /// No time passes until the next tick, such as while the tab is hidden.
    pub fn rest(&mut self) {
        self.playback.last_ms = None;
    }

    /// Run the hours that are due, for as long as a frame allows. Returns
    /// whether the page has something new to show.
    pub fn tick(&mut self, now: impl Fn() -> f64) -> bool {
        self.playback.shown_s = [0, 1].map(|side| self.past_hour_s(side));
        let Some(session) = self.session.as_mut().filter(|_| !self.show_setup) else {
            return false;
        };
        let before = (session.remaining(), self.playback.playing);
        let hours = session.hours();
        let result = (|| {
            if self.playback.playing && session.remaining() == 0 {
                let hours = self.playback.pass(now());
                if hours > 0 {
                    session.schedule(hours).map_err(|error| (error, true))?;
                }
            }
            let deadline = now() + FRAME_BUDGET_MS;
            session.advance_slice(|| now() < deadline)
        })();
        let failed = result.is_err();
        if let Err((error, pause)) = result {
            if pause {
                self.playback.playing = false;
                self.playback.hold();
            } else {
                // What a tap on the side that stopped waited for no longer runs.
                self.notice.take_if(|notice| {
                    matches!(session, Session::Compare(comparison)
                        if comparison.sides()[notice.side].stopped().is_some())
                });
            }
            self.message = Some(Err(error));
        }
        if session.remaining() == 0 {
            self.playback.settle();
        }
        if session.remaining() == 0 && session.available_hours() == 0 {
            self.playback.playing = false;
        }
        failed || before != (session.remaining(), self.playback.playing) || hours != session.hours()
    }

    /// Announce a file of `bytes`. Returns the token its contents come with, or
    /// none when it is too large to read.
    pub fn begin_load(&mut self, bytes: f64) -> Option<u32> {
        self.pending_load = None;
        if !bytes.is_finite() || bytes < 0.0 || bytes.fract() != 0.0 {
            self.message = Some(Err("Invalid save file size.".into()));
            return None;
        }
        if bytes > MAX_FILE_BYTES as f64 {
            self.message = Some(Err("Save file is larger than 1 MiB.".into()));
            return None;
        }
        self.load = self.load.wrapping_add(1);
        self.pending_load = Some(self.load);
        self.pending_load
    }

    /// Open a file's contents, unless something newer happened since it was picked.
    pub fn finish_load(&mut self, token: u32, contents: Result<Vec<u8>, String>) -> Option<bool> {
        if self.pending_load != Some(token) {
            return None;
        }
        self.pending_load = None;
        let loaded = contents
            .and_then(|bytes| {
                if bytes.len() > MAX_FILE_BYTES {
                    return Err("Save file is larger than 1 MiB.".into());
                }
                String::from_utf8(bytes).map_err(|_| "Save file must contain UTF-8 JSON.".into())
            })
            .and_then(|json| compare::load(&json));
        let (session, told) = match loaded {
            Ok(Loaded::Tank(tank)) => (Session::Tank(tank), "Save loaded."),
            Ok(Loaded::Comparison(comparison)) => {
                (Session::Compare(comparison), "Comparison loaded.")
            }
            Err(error) => {
                self.message = Some(Err(error));
                return Some(false);
            }
        };
        self.open(session);
        self.message = Some(Ok(told.into()));
        Some(true)
    }

    /// The tank's save, the comparison file, or with `csv` both histories.
    pub fn file(&mut self, csv: bool) -> Option<String> {
        let result = match &self.session {
            None => Err("No tank is running.".into()),
            Some(Session::Tank(_)) if csv => Err("No comparison is running.".into()),
            Some(Session::Tank(tank)) => tank.save().map_err(|error| error.to_string()),
            Some(Session::Compare(comparison)) if csv => comparison.csv_at_shared_hour(),
            Some(Session::Compare(comparison)) => comparison.save(),
        }
        .and_then(|text| {
            if text.len() > MAX_FILE_BYTES {
                Err("Download exceeds the browser's 1 MiB file limit.".into())
            } else {
                Ok(text)
            }
        });
        self.message = result.as_ref().err().cloned().map(Err);
        result.ok()
    }

    /// Fixed lists that the page builds its controls from.
    pub fn catalog() -> Value {
        json!({
            "speeds": SPEEDS.map(|(rate, label, name)| json!({
                "rate": rate, "label": label, "name": name,
            })),
            "steps": STEPS.map(|(hours, label, name)| json!({
                "hours": hours, "label": label, "name": name,
            })),
            "care": ActionKind::ALL.map(|kind| {
                let (field, _, range) = kind.field();
                json!({
                    "label": kind.label(),
                    "field": field,
                    "range": range,
                    "source": kind == ActionKind::WaterChange,
                    "switch": kind == ActionKind::Aeration,
                    "glass": kind == ActionKind::CleanGlass,
                })
            }),
            "panes": GlassPane::ALL.map(|pane| format!("{pane:?}")),
            "parts": GlassPart::NAMED.map(|part| plain(&part.to_string())),
            "flows": Flow::ALL.map(|flow| plain(flow.name())),
            "charts": readings::CHARTS.map(|(id, title, ..)| json!({ "id": id, "title": title })),
            "nameChars": MAX_NAME_CHARS,
            "maxRules": MAX_RULES,
        })
    }

    pub fn view(&self, showing: &Showing) -> Value {
        let message = self.message.as_ref().map(outcome);
        let sample_cap = if showing.low {
            BASE_DRAWN_SHRIMP
        } else {
            MAX_DRAWN_SHRIMP
        };
        let Some(session) = self.session.as_ref().filter(|_| !self.show_setup) else {
            let scene = Scene::preview(&self.preview, sample_cap);
            return json!({
                "stage": "setup",
                "setup": self.setup.view(&self.preview),
                "hasTank": self.session.is_some(),
                "message": message,
                "scene": scene,
                "describe": describe(&scene, self.preview.snapshot()),
                "running": false,
                "playing": false,
            });
        };
        let tanks = session.tanks();
        let side = showing.side.min(tanks.len() - 1);
        let tank = tanks[side].1;
        // The picture shows care at once; the readings follow with the hour. An
        // hour that will fail gives none.
        let waiting: Vec<_> = (0..tanks.len()).map(|side| session.waiting(side)).collect();
        let follow = waiting[side].is_ok().then(|| readings_follow(tank));
        let waiting: Vec<Vec<PlayerAction>> =
            waiting.into_iter().map(Result::unwrap_or_default).collect();
        let scenes: Vec<Scene> = tanks
            .iter()
            .zip(&waiting)
            .enumerate()
            .map(|(side, ((_, tank), care))| {
                Scene::with_sample(tank, care, self.clock(side), sample_cap)
            })
            .collect();
        let pairs: Vec<(&Tank, &Scene)> = tanks.iter().map(|t| t.1).zip(&scenes).collect();
        let comparison = match session {
            Session::Compare(comparison) => Some(comparison),
            Session::Tank(_) => None,
        };
        let remaining = session.remaining();
        let clock = tank.snapshot();
        let shown = tank.equipment_after(&waiting[side]);
        let sources: Vec<Value> = tank
            .sources()
            .map(|id| json!({ "id": id, "name": plain(id) }))
            .collect();
        // What waits on a stopped side never runs, and its lamp stays as it is.
        let stopped = |side: usize| comparison.is_some_and(|c| c.sides()[side].stopped().is_some());
        let next_switch = |side: usize| {
            let equipment = tanks[side].1.equipment_after(&waiting[side]);
            equipment
                .next_switch(self.clock(side))
                .filter(|_| !stopped(side))
        };
        let switches: Vec<Option<f64>> = (0..tanks.len()).map(next_switch).collect();
        let stopped = stopped(side);
        let part = part_at(showing.part).unwrap_or_default();
        let notice = self.notice.as_ref().filter(|notice| notice.side == side);
        let queued = if stopped {
            Vec::new()
        } else {
            tank.queued_actions()
        };
        // A rule of this hour runs after the taps. A tap waits for nothing when the rule sets the
        // same value, or keeps off by another value what the tap would switch on.
        let rules = waiting[side].get(queued.len()..).unwrap_or_default();
        let ruled = tank.equipment_after(rules);
        let following = queued.iter().filter(|action| {
            let same = |rule: &PlayerAction| discriminant(rule) == discriminant(*action);
            QuickAction::toggle_for(action).is_none_or(|switch| {
                let kept_off = rules
                    .iter()
                    .any(|rule| QuickAction::toggle_for(rule) == Some(switch))
                    && [&ruled, &shown].map(|e| switch.is_on(e)) == [Some(false); 2];
                !kept_off && !rules.iter().any(same)
            })
        });
        json!({
            "stage": if comparison.is_some() { "compare" } else { "tank" },
            "follow": follow,
            "hour": clock.hour,
            "day": clock.day,
            "playing": self.playback.playing,
            "speed": self.playback.speed,
            "running": self.playback.playing || remaining > 0,
            "stepping": !self.playback.playing && remaining > 0,
            "status": self.playback.status(remaining),
            "seed": tank.seed().0.to_string(),
            "message": message,
            "side": side,
            "sides": tanks
                .iter()
                .zip(&scenes)
                .enumerate()
                .map(|(index, ((name, tank), scene))| {
                    let stopped = comparison.and_then(|c| c.sides()[index].stopped());
                    let [title, detail] = readings::headline(tank, scene);
                    json!({
                        "name": name,
                        "title": title,
                        "detail": detail,
                        "shell": (!scene.shells.is_empty()).then_some(SHELL_SAID),
                        "vitals": readings::vitals(tank, scene),
                        "stopped": stopped,
                        "shrimp": readings::species(tank),
                        "hour": hour_text(tank.hour()),
                    })
                })
                .collect::<Vec<_>>(),
            "synchronized": comparison.is_none_or(Comparison::synchronized),
            "scene": scenes[side],
            "describe": describe(&scenes[side], &expected(tank, &waiting[side])),
            "rubbed": GlassPane::ALL.map(|pane| !stopped && tank.waits(QuickAction::Rub(pane))),
            "quick": QuickAction::ALL.map(|quick| quick.with_part(part)).map(|quick| json!({
                "label": quick.label(&shown),
                "available": quick.available(&shown),
                "on": match quick {
                    QuickAction::Glass(..) => Some(!stopped && tank.waits(quick)),
                    QuickAction::Flow(flow) => Some(shown.flow() == Some(flow)),
                    _ => quick.is_on(&shown),
                },
                "waits": !stopped && tank.waits(quick),
            })),
            // What the care form begins with.
            "opening": ActionKind::ALL.map(|kind| kind.opening(&shown)),
            "air": shown.air_on(),
            "lit": shown.lit_hours(),
            "turnovers": shown.turnovers_per_hour(),
            "switch": switches,
            "equipment": tank.equipment().status(&shown, self.clock(side)),
            "notice": notice
                .and_then(|notice| notice.text(tank, !self.playback.playing && remaining == 0))
                .as_ref()
                .map(outcome),
            "queued": queued.iter().map(ActionKind::describe).collect::<Vec<_>>(),
            "following": following.map(ActionKind::describe).collect::<Vec<_>>(),
            "source": preferred_source(Some(&self.source[side]), tank.sources()),
            "sources": sources,
            "panel": Self::panel(showing, side, &pairs, &tanks, comparison),
        })
    }

    /// What only the open panel shows.
    fn panel(
        showing: &Showing,
        side: usize,
        pairs: &[(&Tank, &Scene)],
        tanks: &[(&str, &Tank)],
        comparison: Option<&Comparison>,
    ) -> Value {
        let since = comparison.map(|comparison| hour_text(comparison.start_hour()));
        match (showing.panel.as_str(), comparison) {
            ("history", _) => {
                let mut panel = readings::chart(&showing.chart, tanks);
                let events = readings::events(tanks, comparison);
                panel["eventCount"] = events.len().into();
                panel["events"] = events.into_iter().take(showing.events).collect();
                panel["since"] = since.into();
                panel["care"] = comparison
                    .map(|comparison| comparison.sides().each_ref().map(readings::markers))
                    .into_iter()
                    .flatten()
                    .collect();
                panel
            }
            ("care", Some(comparison)) => comparison.sides()[side]
                .rules
                .iter()
                .map(|rule| {
                    let (kind, value) = ActionKind::split(&rule.action);
                    let (pane, part) = match rule.action {
                        PlayerAction::CleanGlass { pane, part, .. } => (pane, part),
                        _ => (GlassPane::Front, GlassPart::Whole),
                    };
                    // Only a file can hold a rule that rubs. Its cells come after the parts with a name.
                    let part = GlassPart::NAMED.iter().position(|named| *named == part);
                    let (source, enabled) = match &rule.action {
                        PlayerAction::WaterChangePercent {
                            source_profile_id, ..
                        } => (source_profile_id.as_str(), true),
                        PlayerAction::ChangeAeration { enabled, .. } => ("", *enabled),
                        _ => ("", true),
                    };
                    json!({
                        "text": rule.describe(),
                        "form": {
                            "kind": kind as usize,
                            "value": value,
                            "source": source,
                            "enabled": enabled,
                            "pane": pane as usize,
                            "part": part.unwrap_or(GlassPart::NAMED.len()),
                        },
                        "every": rule.every_days,
                        "at": rule.at_hour,
                    })
                })
                .collect(),
            ("compare", Some(comparison)) => json!({
                "since": since,
                "rows": readings::summary(comparison),
            }),
            (panel, _) => readings::rows_of(panel, pairs),
        }
    }
}

fn outcome(result: &Result<String, String>) -> Value {
    match result {
        Ok(text) => json!({ "ok": true, "text": text }),
        Err(text) => json!({ "ok": false, "text": text }),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn run(app: &mut App, command: Value) {
        app.run(serde_json::from_value(command).unwrap());
    }

    fn view(app: &App, panel: &str) -> Value {
        app.view(&Showing {
            panel: panel.into(),
            events: 50,
            ..Showing::default()
        })
    }

    fn started(scenario: &str) -> App {
        let mut app = App::new("7".into()).unwrap();
        run(&mut app, json!({ "do": "scenario", "id": scenario }));
        run(&mut app, json!({ "do": "start", "compare": false }));
        app
    }

    /// A clock that never uses up a frame, so one tick runs a whole batch.
    fn tick(app: &mut App, now: f64) {
        app.tick(|| now);
    }

    fn hour(app: &App) -> u64 {
        app.session.as_ref().unwrap().tank(0).hour()
    }

    /// What the clock of side A shows, in minutes since day 0, 00:00.
    fn minutes(app: &App) -> f64 {
        app.clock(0) / 60.0
    }

    fn speed(app: &mut App, rate: u32) {
        run(app, json!({ "do": "speed", "rate": rate }));
    }

    /// The column of cells at `column` of a pane.
    fn column(column: u32) -> Vec<u32> {
        vec![1 << column; tank_core::GLASS_ROWS]
    }

    #[test]
    fn one_rubbing_is_one_action_until_the_hour_turns_and_can_be_taken_back() {
        let mut app = started("nano_cycle");
        run(&mut app, json!({ "do": "pause" }));
        run(&mut app, json!({ "do": "compare" }));
        let rub = |app: &mut App, at, again| {
            let cells = column(at);
            let stroke =
                json!({ "do": "rub", "side": 1, "pane": 0, "cells": cells, "again": again });
            run(app, stroke);
        };
        let shown = |app: &App| {
            let view = app.view(&Showing {
                side: 1,
                ..Showing::default()
            });
            (view["queued"].clone(), view["scene"]["patches"][0].clone())
        };
        rub(&mut app, 3, false);
        run(&mut app, json!({ "do": "quick", "side": 1, "index": 0 }));
        rub(&mut app, 4, true);
        let one = json!(["Clean glass 1 · front pane, 6% of it rubbed", "Feed 0.02 g"]);
        let (queued, patches) = shown(&app);
        assert_eq!(queued, one);
        assert_eq!(patches[0]["cells"], json!(vec![0b11000; 20]));
        assert!(patches[0]["algae"] == 0.0 && patches[1]["algae"].as_f64() > Some(0.05));
        assert_eq!(view(&app, "")["scene"]["patches"][0], json!([]), "side A");
        // Another rubbing in the same hour is another entry, and the one that goes first.
        rub(&mut app, 9, false);
        assert_eq!(shown(&app).0.as_array().unwrap().len(), 3);
        run(&mut app, json!({ "do": "unrub", "side": 1, "pane": 0 }));
        assert_eq!(shown(&app).0, one);
        run(&mut app, json!({ "do": "step", "hours": 1 }));
        tick(&mut app, 0.0);
        let (queued, patches) = shown(&app);
        assert_eq!(
            (queued, patches[0]["cells"].clone()),
            (json!([]), json!(vec![0b11000; 20]))
        );
        assert!(patches[0]["food"].as_f64() < Some(0.2), "{patches}");
        rub(&mut app, 5, true);
        assert_eq!(shown(&app).0.as_array().unwrap().len(), 1);
        run(&mut app, json!({ "do": "unrub", "side": 1, "pane": 0 }));
        assert_eq!(shown(&app).0, json!([]));
        // The same with a part by name, which a screen reader hears.
        run(
            &mut app,
            json!({ "do": "quick", "side": 1, "index": 5, "part": 2 }),
        );
        let shown = app.view(&Showing {
            side: 1,
            ..Showing::default()
        });
        assert_eq!(
            shown["queued"],
            json!(["Clean glass 1 · front pane, upper half"])
        );
        let told = shown["describe"].as_str().unwrap();
        assert!(
            told.contains("Of the front pane ") && told.contains("% clean"),
            "{told}"
        );
    }

    #[test]
    fn a_tank_starts_in_real_time_and_the_clock_never_goes_back() {
        let mut app = App::new("7".into()).unwrap();
        tick(&mut app, 0.0);
        assert_eq!(view(&app, "")["stage"], "setup");
        run(&mut app, json!({ "do": "start", "compare": false }));
        let shown = view(&app, "");
        assert_eq!(
            (&shown["status"], &shown["speed"]),
            (&json!("Playing"), &json!(1))
        );
        let mut now = 5_000.0;
        let mut last = app.clock(0);
        let mut pass = |app: &mut App, seconds: u32| {
            for _ in 0..seconds * 4 {
                now += 250.0;
                tick(app, now);
                assert!(app.clock(0) >= last, "{} after {last}", app.clock(0));
                last = app.clock(0);
            }
        };
        tick(&mut app, 5_000.0);
        assert_eq!(minutes(&app), 7.0 * 60.0, "the first hour is not due yet");
        pass(&mut app, 1_800);
        assert_eq!((hour(&app), minutes(&app)), (7, 7.5 * 60.0));
        // Faster from where the clock is, and slower again.
        speed(&mut app, 3_600);
        pass(&mut app, 1);
        assert_eq!((hour(&app), minutes(&app)), (8, 8.5 * 60.0));
        speed(&mut app, 604_800);
        pass(&mut app, 1);
        assert_eq!((hour(&app), minutes(&app)), (176, 176.5 * 60.0));
        speed(&mut app, 1);
        pass(&mut app, 60);
        assert_eq!((hour(&app), minutes(&app)), (176, 176.5 * 60.0 + 1.0));
        // A pause and a step keep the minutes, and Play goes on at the last speed.
        run(&mut app, json!({ "do": "pause" }));
        pass(&mut app, 60);
        run(&mut app, json!({ "do": "step", "hours": 1 }));
        pass(&mut app, 1);
        assert_eq!((hour(&app), minutes(&app)), (177, 177.5 * 60.0 + 1.0));
        run(&mut app, json!({ "do": "play" }));
        pass(&mut app, 60);
        assert!((minutes(&app) - (177.5 * 60.0 + 2.0)).abs() < 0.01);
        assert_eq!(view(&app, "")["speed"], 1);
        // A hidden tab is not caught up with, and a slow frame only for a second.
        let shown = app.clock(0);
        app.rest();
        tick(&mut app, 1.0e9);
        assert_eq!(app.clock(0), shown);
        tick(&mut app, 2.0e9);
        assert_eq!(app.clock(0), shown + 1.0);
        speed(&mut app, 2);
        assert_eq!(view(&app, "")["message"]["text"], "No such speed.");
    }

    #[test]
    fn the_clock_never_goes_back_when_a_batch_is_cut_short() {
        for compare in [false, true] {
            let mut app = App::new("7".into()).unwrap();
            run(&mut app, json!({ "do": "start", "compare": compare }));
            let clocks = |app: &App| [0, usize::from(compare)].map(|side| app.clock(side));
            let mut last = clocks(&app);
            let (mut now, mut random, mut cut) = (0.0, 7u32, 0);
            for _ in 0..500 {
                random = random.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let (pick, more) = (random >> 16 & 7, random >> 19);
                let busy = app.session.as_ref().unwrap().remaining() > 0;
                cut += u32::from(busy && pick < 2);
                match pick {
                    0 => run(&mut app, json!({ "do": "pause" })),
                    1 => speed(&mut app, SPEEDS[more as usize % 4].0),
                    2 => run(&mut app, json!({ "do": "step", "hours": 24 })),
                    3 => speed(&mut app, 604_800),
                    _ => {
                        // Up to 40 ms later, with time for none to four hours.
                        now += f64::from(more % 40);
                        let looks = Cell::new(0);
                        app.tick(|| {
                            looks.set(looks.get() + 1);
                            now + if looks.get() > 2 + more % 4 {
                                10.0
                            } else {
                                0.0
                            }
                        });
                    }
                }
                let shown = clocks(&app);
                for (now, last) in shown.iter().zip(last) {
                    assert!(now + 1e-6 >= last, "{now} after {last}, {compare} {pick}");
                }
                last = shown;
            }
            assert!(cut > 20, "{cut} batches were cut short");
        }
    }

    /// A comparison whose side A cannot run its first hour.
    fn failing() -> App {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let form = json!({ "kind": ActionKind::RemoveShrimp as usize, "value": "500" });
        run(
            &mut app,
            json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "7" }),
        );
        app
    }

    #[test]
    fn a_side_that_stops_keeps_the_clock_it_showed() {
        let mut app = failing();
        speed(&mut app, 1);
        for second in 0..=3_600 {
            let before = app.clock(0);
            tick(&mut app, f64::from(second) * 1_000.0);
            assert!(app.clock(0) >= before, "{} after {before}", app.clock(0));
        }
        assert_ne!(view(&app, "")["sides"][0]["stopped"], Value::Null);
        assert_eq!([0, 1].map(|side| app.clock(side)), [28_799.0, 28_800.0]);
        run(&mut app, json!({ "do": "keep", "side": 0 }));
        assert_eq!(app.clock(0), 28_799.0);
    }

    /// Let time run for `seconds` as in life and look at `side` when the page does: at each hour, and
    /// when the lamp is due to change. Returns the minute of the day of each change, and what it did.
    fn lamp_changes(app: &mut App, side: usize, seconds: u32) -> Vec<(f64, bool)> {
        let look = |app: &App| {
            let showing = Showing {
                side,
                ..Showing::default()
            };
            let shown = app.view(&showing);
            let words = shown["describe"].as_str().unwrap().contains("lights on");
            let lit = shown["scene"]["lights_on"].as_bool().unwrap();
            assert_eq!(lit, words, "the description says what the picture shows");
            (lit, shown["switch"][side].as_f64().unwrap_or(f64::INFINITY))
        };
        speed(app, 1);
        let (mut lit, mut due) = look(app);
        let mut changes = vec![];
        for second in 0..=seconds {
            let hour = app.tick(|| f64::from(second) * 1_000.0);
            if hour || app.clock(side) >= due {
                let was = std::mem::replace(&mut lit, look(app).0);
                due = look(app).1;
                if lit != was {
                    changes.push((app.clock(side) / 60.0 % 1_440.0, lit));
                }
            }
        }
        changes
    }

    #[test]
    fn the_lamp_goes_on_and_off_at_the_minute_that_the_bar_shows() {
        let photoperiod = |app: &mut App, side: usize, hours: &str| {
            let form = json!({ "kind": ActionKind::Photoperiod as usize, "value": hours });
            run(app, json!({ "do": "care", "side": side, "form": form }));
        };
        let skip = |app: &mut App, hours: u32| {
            run(app, json!({ "do": "step", "hours": hours }));
            tick(app, 0.0);
        };
        // Half an hour of light lies in no hour's middle.
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "pause" }));
        photoperiod(&mut app, 0, "0.5");
        skip(&mut app, 4);
        let save = app.file(false).unwrap();
        let noon = [(705.0, true), (735.0, false)];
        assert_eq!(lamp_changes(&mut app, 0, 5_000), noon);
        let token = app.begin_load(1.0).unwrap();
        assert_eq!(app.finish_load(token, Ok(save.into_bytes())), Some(true));
        assert_eq!(lamp_changes(&mut app, 0, 5_000), noon, "after a load");

        // A rule changes the light at 12:00: from then on it lasts from 09:30 to 14:30.
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let form = json!({ "kind": ActionKind::Photoperiod as usize, "value": "5" });
        let rule = json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "12" });
        run(&mut app, rule);
        assert_eq!(
            lamp_changes(&mut app, 0, 30_000),
            [(870.0, false)],
            "by a rule"
        );

        // Both sides, one of which stops at 16:59:59: dark if its light ended at 16:45, else lit.
        for (hours, left) in [("9.5", vec![(1_005.0, false)]), ("10", vec![])] {
            for (side, all) in [(0, left.clone()), (1, vec![(1_020.0, false)])] {
                let mut app = started("medium_planted");
                run(&mut app, json!({ "do": "compare" }));
                photoperiod(&mut app, 0, hours);
                skip(&mut app, 9);
                let form = json!({ "kind": ActionKind::RemoveShrimp as usize, "value": "500" });
                let rule =
                    json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "16" });
                run(&mut app, rule);
                // Whichever side is shown, the page knows when either lamp changes.
                let ends = 720.0 + 30.0 * hours.parse::<f64>().unwrap();
                assert_eq!(
                    view(&app, "")["switch"],
                    json!([ends * 60.0, 61_200.0]),
                    "{hours}"
                );
                assert_eq!(lamp_changes(&mut app, side, 4_000), all, "{hours} {side}");
                assert_ne!(view(&app, "")["sides"][0]["stopped"], Value::Null);
                assert_eq!(view(&app, "")["switch"][0], Value::Null, "it stands still");
            }
        }
    }

    #[test]
    fn every_new_tank_opens_at_its_first_lit_hour_as_the_engine_alone_reaches_it() {
        use tank_core::{Engine, SaveFile, SimSeed, SimulationEngine};
        for (scenario, opens) in [
            ("medium_planted", 7),
            ("bee_tank", 7),
            ("sulawesi_tank", 9),
            ("nano_cycle", 9),
            ("warm_room", 8),
        ] {
            let mut app = App::new("7".into()).unwrap();
            run(&mut app, json!({ "do": "scenario", "id": scenario }));
            let preview = view(&app, "");
            assert_eq!(preview["scene"]["lights_on"], true, "{scenario}");
            run(&mut app, json!({ "do": "start", "compare": false }));
            assert_eq!(hour(&app), opens, "{scenario}");
            let shown = view(&app, "history");
            assert_eq!(shown["scene"], preview["scene"], "{scenario}");
            assert_eq!(shown["describe"], preview["describe"]);
            assert_eq!(
                shown["panel"]["sides"][0]["days"].as_array().unwrap().len(),
                1,
                "the graph starts here"
            );
            let options = tank_scenarios::startup_defaults_for_scenario(scenario).unwrap();
            let state = tank_scenarios::seeded_state_with_full_overrides(
                SimSeed(7),
                scenario,
                tank_scenarios::StartupOverrides {
                    shrimp_profile_id: Some("neocaridina_davidi".into()),
                    ..options
                },
            )
            .unwrap();
            let mut engine = Engine::from_parts(state, vec![]);
            engine.step_hours(opens as u32).unwrap();
            let alone = SaveFile::from_engine(&engine).unwrap().to_json().unwrap();
            assert_eq!(app.file(false).unwrap(), alone, "{scenario}");

            // A comparison started at once counts from the same hour.
            run(&mut app, json!({ "do": "start", "compare": true }));
            let file: Value = serde_json::from_str(&app.file(false).unwrap()).unwrap();
            assert_eq!(file["start_hour"], opens);
            assert_eq!(app.file(true).unwrap().lines().count(), 3);
        }
    }

    #[test]
    fn care_shows_at_once_in_real_time_and_counts_as_at_any_other_speed() {
        // The same taps, half an hour of the clock apart, at both speeds.
        let taps = [
            Some(0),
            Some(1),
            Some(2),
            Some(3),
            Some(4),
            Some(0),
            Some(2),
            None,
            Some(4),
        ];
        let [slow, fast] = [1, 3_600].map(|rate| {
            let mut app = App::new("7".into()).unwrap();
            run(&mut app, json!({ "do": "start", "compare": true }));
            speed(&mut app, rate);
            let half_hour = 1_800_000.0 / f64::from(rate);
            let mut now = 0.0;
            tick(&mut app, now);
            for index in taps {
                let before = view(&app, "")["scene"].clone();
                if let Some(index) = index {
                    run(
                        &mut app,
                        json!({ "do": "quick", "side": 0, "index": index }),
                    );
                    let shown = view(&app, "");
                    assert_ne!(shown["scene"], before, "tap {index} shows");
                    let text = shown["notice"]["text"].as_str().unwrap();
                    let follow = shown["follow"].as_str().unwrap();
                    assert!(
                        text.contains(&format!("Readings follow at {follow}")),
                        "{text}"
                    );
                }
                for _ in 0..(half_hour / 500.0) as u32 {
                    now += 500.0;
                    tick(&mut app, now);
                }
            }
            for _ in 0..(half_hour / 500.0) as u32 {
                now += 500.0;
                tick(&mut app, now);
            }
            assert_eq!(hour(&app), 12);
            app.file(false).unwrap()
        });
        assert_eq!(slow, fast);
        let file: Value = serde_json::from_str(&slow).unwrap();
        let totals = &file["sides"][0]["totals"];
        assert_eq!(
            (&totals["food_added_g"], &totals["shrimp_entrants"]),
            (&json!(0.04), &json!(15))
        );
    }

    #[test]
    fn a_slice_ends_with_the_frame_and_play_waits_for_the_step() {
        let mut app = started("nano_cycle");
        run(&mut app, json!({ "do": "pause" }));
        run(&mut app, json!({ "do": "step", "hours": 24 }));
        // Each look at the clock takes 2 ms, so three hours fit in 5 ms.
        let clock = Cell::new(0.0);
        app.tick(|| {
            clock.set(clock.get() + 2.0);
            clock.get()
        });
        let ran = hour(&app) - 9;
        assert!((1..=3).contains(&ran), "{ran}");
        assert_eq!(
            view(&app, "")["status"],
            format!("Running · {} h left", 24 - ran)
        );
        run(&mut app, json!({ "do": "step", "hours": 168 }));
        assert_eq!(view(&app, "")["playing"], false);
        run(&mut app, json!({ "do": "pause" }));
        assert_eq!(view(&app, "")["status"], "Paused");
        assert_eq!(hour(&app), 9 + ran, "a stopped step keeps the hours done");
        // Play and a speed first let the step end.
        run(&mut app, json!({ "do": "step", "hours": 24 }));
        speed(&mut app, 3_600);
        tick(&mut app, 0.0);
        assert_eq!(hour(&app), 33 + ran);
        assert_eq!(view(&app, "")["status"], "Playing");
    }

    #[test]
    fn quick_taps_report_what_waits_and_when_it_ran() {
        let mut app = started("nano_cycle");
        run(&mut app, json!({ "do": "pause" }));
        let tap = |app: &mut App, index: usize| {
            run(app, json!({ "do": "quick", "side": 0, "index": index }));
            view(app, "")["notice"]["text"].as_str().unwrap().to_owned()
        };
        assert_eq!(
            tap(&mut app, 0),
            "Feed 0.02 g. Readings follow at 10:00. Time is paused."
        );
        assert_eq!(
            tap(&mut app, 3),
            "25% water change (soft acidic). Readings follow at 10:00 (2 waiting). Time is paused."
        );
        speed(&mut app, 3_600);
        let off = "Light off. Readings follow at 10:00 (3 waiting).";
        assert_eq!(tap(&mut app, 2), off);
        let shown = view(&app, "");
        assert_eq!(shown["equipment"], "Light: off, readings follow · Air: off");
        assert_eq!(
            (&shown["scene"]["lights_on"], &shown["lit"]),
            (&json!(false), &Value::Null)
        );
        assert_eq!(tap(&mut app, 2), "Light off: undone.");
        assert_eq!(view(&app, "")["queued"].as_array().unwrap().len(), 2);
        assert_eq!(view(&app, "")["scene"]["lights_on"], true);
        assert_eq!(tap(&mut app, 2), off);
        tick(&mut app, 0.0);
        tick(&mut app, 1_000.0);
        let shown = view(&app, "");
        assert_eq!(shown["notice"]["text"], "Light off: done at Day 0 · 09:00.");
        assert_eq!(shown["quick"][2]["label"], "Light on");
        assert_eq!(shown["queued"], json!([]));
        // After dark a tap says when the lamp comes on.
        run(&mut app, json!({ "do": "pause" }));
        run(&mut app, json!({ "do": "step", "hours": 9 }));
        tick(&mut app, 0.0);
        assert_eq!(
            tap(&mut app, 2),
            "Light on (lamp from 09:00). Readings follow at 20:00. Time is paused."
        );
        // The hours of light are the engine's, to the minute.
        for (hours, lit) in [
            ("0.5", [11.75, 12.25]),
            ("8.5", [7.75, 16.25]),
            ("24", [0.0, 24.0]),
        ] {
            let form = json!({ "kind": ActionKind::Photoperiod as usize, "value": hours });
            run(&mut app, json!({ "do": "care", "side": 0, "form": form }));
            assert_eq!(view(&app, "")["lit"], json!(lit));
        }
    }

    #[test]
    fn care_that_will_not_run_is_neither_drawn_nor_announced() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let before = view(&app, "")["scene"].clone();
        let mut rule = |kind: ActionKind, value: &str| {
            let form = json!({ "kind": kind as usize, "value": value });
            run(
                &mut app,
                json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "7" }),
            );
            view(&app, "")["scene"].clone()
        };
        assert_eq!(rule(ActionKind::Feed, "0.1")["fed"], 1.0, "due this hour");
        let refused = rule(ActionKind::RemoveShrimp, "500");
        assert_eq!(refused, before, "the engine will refuse the whole hour");
        run(&mut app, json!({ "do": "quick", "side": 0, "index": 0 }));
        let shown = view(&app, "");
        let text = shown["notice"]["text"].as_str().unwrap();
        assert!(text.contains("Rule 2 (Remove shrimp) will stop"), "{text}");
        assert_eq!(
            (&shown["scene"], &shown["follow"]),
            (&before, &Value::Null),
            "food that the hour will not give is not promised"
        );
        let form = json!({ "kind": ActionKind::Feed as usize, "value": "0.1" });
        run(&mut app, json!({ "do": "care", "side": 0, "form": form }));
        let told = view(&app, "")["message"].clone();
        assert!(told["text"].as_str().unwrap().contains("but not given"));
        assert_eq!(told["ok"], false);
        let cells = column(3);
        run(
            &mut app,
            json!({ "do": "rub", "side": 0, "pane": 0, "cells": cells, "again": false }),
        );
        let told = view(&app, "")["notice"]["text"].clone();
        assert!(told.as_str().unwrap().contains("not given"), "{told}");
        run(&mut app, json!({ "do": "unrub", "side": 0, "pane": 0 }));
        const PANE: usize = 5;
        run(&mut app, json!({ "do": "quick", "side": 0, "index": PANE }));
        assert_eq!(view(&app, "")["quick"][PANE]["on"], true);
        speed(&mut app, 3_600);
        tick(&mut app, 0.0);
        tick(&mut app, 1_000.0);
        let shown = view(&app, "");
        assert_ne!(shown["sides"][0]["stopped"], Value::Null);
        assert_eq!(
            shown["quick"][PANE]["on"], false,
            "no more than in the list"
        );
        assert_eq!(shown["scene"], before, "a stopped side feeds no more");
        assert_eq!(
            (&shown["notice"], &shown["queued"]),
            (&Value::Null, &json!([]))
        );
        run(&mut app, json!({ "do": "quick", "side": 0, "index": 0 }));
        assert_eq!(view(&app, "")["notice"]["ok"], false);
    }

    #[test]
    fn a_switch_follows_a_rule_due_this_hour_and_a_tap_says_when_it_is_overruled() {
        for (kind, value, index, tap, queued) in [
            (
                ActionKind::Aeration,
                "0.4",
                4,
                "Air off",
                "Aeration 0.4 · off",
            ),
            (
                ActionKind::Photoperiod,
                "0",
                2,
                "Light on",
                "Photoperiod 10 h",
            ),
            (
                ActionKind::LightIntensity,
                "0",
                2,
                "Light on",
                "Light intensity 0.7",
            ),
            // Not lit yet at this hour, which only a tap on "Light on" would add.
            (
                ActionKind::Photoperiod,
                "1",
                2,
                "Light off",
                "Photoperiod 0 h",
            ),
        ] {
            let mut app = started("medium_planted");
            run(&mut app, json!({ "do": "compare" }));
            let form = json!({ "kind": kind as usize, "value": value, "enabled": true });
            let rule = json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "7" });
            run(&mut app, rule);
            let quick = json!({ "do": "quick", "side": 0, "index": index });
            let shown = view(&app, "");
            let on = shown["quick"][index]["on"].clone();
            assert_eq!(on, tap.ends_with("off"));
            assert_eq!(shown["quick"][index]["label"], tap);
            run(&mut app, quick.clone());
            let after = view(&app, "");
            assert_eq!(
                after["notice"],
                json!({ "ok": false, "text": format!("{tap}: overruled by a rule due this hour.") })
            );
            assert_eq!(
                (&after["quick"][index]["on"], &after["scene"]),
                (&on, &shown["scene"])
            );
            assert_eq!(after["queued"], json!([queued]));
            assert_eq!(
                after["following"],
                json!([]),
                "no promise once the notice goes"
            );
            run(&mut app, quick);
            let text = view(&app, "")["notice"]["text"].clone();
            assert_eq!(text, format!("{tap}: undone."));
        }
    }

    #[test]
    fn a_tap_that_a_rule_of_the_same_switch_leaves_in_effect_is_promised() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let form = json!({ "kind": ActionKind::LightIntensity as usize, "value": "0.5" });
        let rule = json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": "7" });
        run(&mut app, rule);
        run(&mut app, json!({ "do": "quick", "side": 0, "index": 2 }));
        let after = view(&app, "");
        assert_eq!(after["notice"]["ok"], true);
        assert_eq!(after["quick"][2]["on"], false);
        assert_eq!(after["following"], json!(["Photoperiod 0 h"]));
    }

    #[test]
    fn care_in_two_hours_running_is_told_apart() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        for (kind, at) in [
            (0, "7"),
            (0, "7"),
            (0, "8"),
            (0, "8"),
            (1, "8"),
            (1, "9"),
            (7, "9"),
        ] {
            let form = json!({ "kind": kind, "value": "1", "source": "moderate" });
            let rule = json!({ "do": "rule", "side": 0, "form": form, "every": "1", "at": at });
            run(&mut app, rule);
        }
        let mut given = vec![view(&app, "")["scene"]["given"].clone()];
        for _ in 0..3 {
            run(&mut app, json!({ "do": "step", "hours": 1 }));
            while app.session.as_ref().unwrap().remaining() > 0 {
                tick(&mut app, 0.0);
            }
            given.push(view(&app, "")["scene"]["given"].clone());
        }
        assert_eq!(
            json!(given),
            json!([
                [[8, 2], [null, 0], [null, 0]],
                [[9, 2], [9, 1], [null, 0]],
                [[9, 2], [10, 1], [10, 1]],
                [[9, 2], [10, 1], [10, 1]]
            ])
        );
    }

    #[test]
    fn the_words_about_shrimp_agree_with_the_picture() {
        let mut app = started("medium_planted");
        let mut care = |kind: ActionKind, count: &str| {
            let form = json!({ "kind": kind as usize, "value": count });
            run(&mut app, json!({ "do": "care", "side": 0, "form": form }));
            let shown = view(&app, "");
            ["detail", "describe"].map(|name| {
                let text = shown["sides"][0].get(name).unwrap_or(&shown[name]);
                text.as_str().unwrap().contains("No shrimp")
            })
        };
        assert_eq!(care(ActionKind::RemoveShrimp, "10"), [true; 2]);
        assert_eq!(care(ActionKind::AddShrimp, "5"), [false; 2]);
    }

    #[test]
    fn a_rejected_tap_shows_the_engine_error_until_the_clock_moves() {
        let mut app = started("nano_cycle");
        let form = json!({ "kind": ActionKind::AddShrimp as usize, "value": "10000" });
        run(&mut app, json!({ "do": "care", "side": 0, "form": form }));
        run(&mut app, json!({ "do": "quick", "side": 0, "index": 1 }));
        let shown = view(&app, "");
        assert_eq!(shown["notice"]["ok"], false);
        assert_eq!(shown["queued"].as_array().unwrap().len(), 1);
        run(&mut app, json!({ "do": "pause" }));
        run(&mut app, json!({ "do": "step", "hours": 1 }));
        tick(&mut app, 0.0);
        assert_eq!(view(&app, "")["notice"], Value::Null);
    }

    #[test]
    fn only_the_newest_file_opens_and_any_action_cancels_it() {
        let mut app = started("nano_cycle");
        let save = app.file(false).unwrap().into_bytes();
        assert_eq!(view(&app, "")["message"], Value::Null, "not asked for yet");
        let first = app.begin_load(10.0).unwrap();
        let second = app.begin_load(10.0).unwrap();
        run(&mut app, json!({ "do": "downloaded" }));
        assert_eq!(view(&app, "")["message"]["text"], "Download started.");
        assert_eq!(app.finish_load(first, Err("stale".into())), None);
        assert_eq!(app.finish_load(second, Ok(save.clone())), Some(true));
        assert_eq!(app.finish_load(second, Ok(save.clone())), None);
        assert_eq!(view(&app, "")["message"]["text"], "Save loaded.");
        assert_eq!(view(&app, "")["status"], "Paused");

        let pending = app.begin_load(10.0).unwrap();
        run(&mut app, json!({ "do": "dismiss" }));
        run(&mut app, json!({ "do": "play" }));
        assert_eq!(app.finish_load(pending, Ok(save)), None);
        assert_eq!(view(&app, "")["playing"], true);

        assert_eq!(app.begin_load(1024.0 * 1024.0 + 1.0), None);
        assert_eq!(view(&app, "")["message"]["ok"], false);
        let bad = app.begin_load(2.0).unwrap();
        assert_eq!(app.finish_load(bad, Ok(vec![0xff, 0xfe])), Some(false));
        assert_eq!(
            view(&app, "")["message"]["text"],
            "Save file must contain UTF-8 JSON."
        );
        assert_eq!(view(&app, "")["stage"], "tank", "a bad file keeps the tank");
        let oversized = app.begin_load(2.0).unwrap();
        assert_eq!(
            app.finish_load(oversized, Ok(vec![b' '; MAX_FILE_BYTES + 1])),
            Some(false)
        );
        assert!(view(&app, "")["message"]["text"]
            .as_str()
            .unwrap()
            .contains("1 MiB"));
    }

    #[test]
    fn a_rule_that_rubs_keeps_its_cells_in_the_form() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let form = json!({ "kind": 0, "value": "0.1" });
        run(
            &mut app,
            json!({ "do": "rule", "side": 0, "form": form, "every": "2", "at": "9" }),
        );
        let side = |app: &mut App, act: &dyn Fn(&mut compare::Side)| match &mut app.session {
            Some(Session::Compare(comparison)) => act(comparison.side_mut(0).unwrap()),
            _ => panic!("no comparison"),
        };
        // Only a file may hold one.
        let rubs = PlayerAction::CleanGlass {
            pane: GlassPane::Front,
            fraction: 1.0,
            part: GlassPart::Cells(GlassPart::Middle.cells()),
        };
        side(&mut app, &|side| side.rules[0].action = rubs.clone());
        let form = &view(&app, "care")["panel"][0]["form"];
        run(
            &mut app,
            json!({ "do": "care", "side": 0, "index": 0, "form": form }),
        );
        run(
            &mut app,
            json!({ "do": "rule", "side": 0, "index": 0, "form": form, "every": "3", "at": "9" }),
        );
        side(&mut app, &|side| {
            assert_eq!(side.tank().queued_actions(), std::slice::from_ref(&rubs));
            assert_eq!(
                (side.rules[0].every_days, &side.rules[0].action),
                (3, &rubs)
            );
        });
    }

    #[test]
    fn sides_take_their_own_care_and_one_is_kept() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        run(
            &mut app,
            json!({ "do": "rename", "side": 1, "name": "  Fed twice a day " }),
        );
        let form = json!({ "kind": 0, "value": "0.1" });
        let rule = json!({ "do": "rule", "side": 1, "form": form, "every": "2", "at": "9" });
        run(&mut app, rule.clone());
        run(&mut app, json!({ "do": "quick", "side": 1, "index": 0 }));
        assert_eq!(
            view(&app, "")["notice"],
            Value::Null,
            "side A was not tapped"
        );
        let side_b = |panel: &str| Showing {
            panel: panel.into(),
            side: 1,
            ..Showing::default()
        };
        let shown = app.view(&side_b("care"));
        assert_eq!(shown["sides"][1]["name"], "Fed twice a");
        assert_eq!(shown["notice"]["ok"], true);
        assert_eq!(
            shown["panel"][0]["text"],
            "Feed 0.1 g · every 2 days at 09:00 from day 0"
        );
        run(&mut app, json!({ "do": "quick", "side": 2, "index": 0 }));
        assert_eq!(app.view(&side_b(""))["message"]["text"], "No such side.");
        assert_eq!(app.clock(2), 0.0);
        assert_eq!(app.view(&side_b(""))["queued"], json!(["Feed 0.02 g"]));
        let mut edit = rule;
        edit["index"] = 0.into();
        edit["at"] = "24".into();
        run(&mut app, edit);
        assert_eq!(app.view(&side_b(""))["message"]["ok"], false);
        assert_eq!(app.view(&side_b("care"))["panel"][0]["at"], 9);
        for panel in ["water", "shrimp", "plants", "tank"] {
            let row = &app.view(&side_b(panel))["panel"][0];
            assert_eq!(row["cells"].as_array().unwrap().len(), 2, "{panel}");
            assert_eq!(row["difference"], "0", "{panel}");
        }
        run(&mut app, json!({ "do": "keep", "side": 1 }));
        let shown = view(&app, "care");
        assert_eq!(shown["stage"], "tank");
        assert_eq!(shown["queued"], json!(["Feed 0.02 g"]));
        assert_eq!(
            shown["message"]["text"],
            "Kept Fed twice a. Its care rules no longer run."
        );
        run(
            &mut app,
            json!({ "do": "remove_rule", "side": 1, "index": 0 }),
        );
        assert_eq!(view(&app, "")["message"]["ok"], false);
    }

    #[test]
    fn a_loaded_tank_offers_every_water_and_each_side_opens_with_its_own() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let mut file: Value = serde_json::from_str(&app.file(false).unwrap()).unwrap();
        let shrimp = [
            ("caridina_dennerli", "sulawesi_mineral"),
            ("caridina_logemanni", "bee_ro"),
        ];
        for (side, (id, _)) in shrimp.iter().enumerate() {
            let mut options =
                tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
            options.shrimp_profile_id = Some((*id).into());
            let tank = Tank::open("medium_planted", tank_core::SimSeed(42), options).unwrap();
            file["sides"][side]["save"] = serde_json::from_str(&tank.save().unwrap()).unwrap();
        }
        let bytes = serde_json::to_vec(&file).unwrap();
        let token = app.begin_load(bytes.len() as f64).unwrap();
        assert_eq!(app.finish_load(token, Ok(bytes)), Some(true));
        for (side, (_, water)) in shrimp.iter().enumerate() {
            let shown = app.view(&Showing {
                side,
                ..Showing::default()
            });
            assert_eq!(shown["source"], *water);
            let offered = shown["sources"].as_array().unwrap();
            assert!(offered.iter().any(|source| source["id"] == "bee_ro"));
        }
        // Picking water for one side leaves the other alone.
        run(
            &mut app,
            json!({ "do": "source", "side": 0, "id": "moderate" }),
        );
        let side_b = Showing {
            side: 1,
            ..Showing::default()
        };
        assert_eq!(app.view(&side_b)["source"], "bee_ro");
        run(&mut app, json!({ "do": "keep", "side": 1 }));
        assert_eq!(view(&app, "")["source"], "bee_ro");
    }

    #[test]
    fn a_loaded_side_uses_its_own_water_and_shows_its_first_care_hour() {
        let mut app = started("medium_planted");
        run(&mut app, json!({ "do": "compare" }));
        let mut file: Value = serde_json::from_str(&app.file(false).unwrap()).unwrap();
        let catalog = &mut file["sides"][1]["save"]["state"]["source_water_catalog"];
        catalog["b_only"] = catalog["moderate"].clone();
        let bytes = serde_json::to_vec(&file).unwrap();
        let token = app.begin_load(bytes.len() as f64).unwrap();
        assert_eq!(app.finish_load(token, Ok(bytes)), Some(true));
        let showing = Showing {
            side: 1,
            ..Showing::default()
        };
        run(
            &mut app,
            json!({ "do": "source", "side": 1, "id": "b_only" }),
        );
        run(&mut app, json!({ "do": "quick", "side": 1, "index": 3 }));
        assert_eq!(
            app.view(&showing)["queued"],
            json!(["Water change 25 % · b only"])
        );
        run(&mut app, json!({ "do": "step", "hours": 24 }));
        tick(&mut app, 0.0);
        let view = app.view(&showing);
        assert_eq!(view["hour"], 8);
        assert_eq!(view["synchronized"], true);
        assert_eq!(view["scene"]["water_changed"], 1.0);
        tick(&mut app, 0.0);
        assert_eq!(app.view(&showing)["hour"], 7);
        assert_eq!(app.view(&showing)["day"], 1);
    }
}
