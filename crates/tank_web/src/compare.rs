//! Two tanks forked from one state and advanced in lockstep, each under its own care plan.
//!
//! Each hour a side queues its due rules in list order after any one-off
//! actions already queued, then runs the hour. The side that is behind runs
//! first, A before B on a tie, so the clocks never differ by more than one hour
//! and match once a batch ends.

use std::collections::VecDeque;

use serde::{de::IgnoredAny, Deserialize, Serialize};
use serde_json::value::RawValue;
use tank_core::{
    GlassCells, GlassPane, PlayerAction, SimError, SimEvent, TankSnapshot, MAX_SHRIMP,
    MAX_SIMULATION_DAY,
};

use crate::{
    action::ActionKind,
    history::Reading,
    model::{AdvancedHour, Tank},
    quick::{QuickAction, QuickResult},
};

pub const LETTERS: [&str; 2] = ["A", "B"];
pub const MAX_NAME_CHARS: usize = 12;
pub const MAX_RULES: usize = 12;
const FORMAT: &str = "tank-comparison";
const VERSION: u32 = 1;
const MAX_MARKERS: usize = 960;
/// Hours on the engine's clock.
const CLOCK_HOURS: u64 = (MAX_SIMULATION_DAY as u64 + 1) * 24;
/// Most shrimp that can enter, hatch or leave over the whole clock: a full tank every hour.
const MAX_SHRIMP_TOTAL: u64 = MAX_SHRIMP as u64 * CLOCK_HOURS;
/// The engine's largest water volume changed in full every hour.
const MAX_WATER_CHANGED_L: f64 = 1.0e9 * CLOCK_HOURS as f64;
/// The engine's particulate organics limit fed every hour.
const MAX_FOOD_ADDED_G: f64 = 1.0e6 * CLOCK_HOURS as f64;

/// Queue `action` before running from hour `at_hour` on day `from_day` and every `every_days` after.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub action: PlayerAction,
    pub every_days: u32,
    pub at_hour: u8,
    pub from_day: u32,
}

impl Rule {
    pub fn new(
        action: PlayerAction,
        every_days: &str,
        at_hour: &str,
        from_day: u32,
    ) -> Result<Self, String> {
        let rule = Self {
            action,
            every_days: every_days
                .trim()
                .parse()
                .map_err(|_| "Repeat interval must be a whole number of days.")?,
            at_hour: at_hour
                .trim()
                .parse()
                .map_err(|_| "Hour must be a whole number from 0 to 23.")?,
            from_day,
        };
        rule.check()?;
        Ok(rule)
    }

    fn check(&self) -> Result<(), String> {
        self.action.validate().map_err(|error| error.to_string())?;
        if !(1..=365).contains(&self.every_days) {
            return Err("Repeat interval must be 1 to 365 days.".into());
        }
        if self.at_hour > 23 {
            return Err("Hour must be a whole number from 0 to 23.".into());
        }
        Ok(())
    }

    pub fn due(&self, day: u32, hour: u8) -> bool {
        hour == self.at_hour
            && day >= self.from_day
            && (day - self.from_day).is_multiple_of(self.every_days)
    }

    pub fn describe(&self) -> String {
        let every = match self.every_days {
            1 => "daily".into(),
            7 => "weekly".into(),
            days => format!("every {days} days"),
        };
        format!(
            "{} · {every} at {:02}:00 from day {}",
            ActionKind::describe(&self.action),
            self.at_hour,
            self.from_day
        )
    }
}

/// Running totals since the comparison started, observed at every hourly boundary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Totals {
    pub peak_tan_mg_n_per_l: f64,
    pub peak_nitrite_mg_n_per_l: f64,
    pub min_do_mg_per_l: f64,
    pub min_ph: f64,
    pub max_ph: f64,
    /// Shrimp present at the start plus those added since.
    pub shrimp_entrants: u64,
    pub shrimp_hatched: u64,
    pub shrimp_removed: u64,
    pub water_changed_l: f64,
    pub food_added_g: f64,
}

impl Totals {
    fn new(view: &TankSnapshot) -> Self {
        Self {
            peak_tan_mg_n_per_l: view.tan_mg_n_per_l,
            peak_nitrite_mg_n_per_l: view.nitrite_mg_n_per_l,
            min_do_mg_per_l: view.do_mg_l,
            min_ph: view.ph,
            max_ph: view.ph,
            shrimp_entrants: view.total_shrimp_count.into(),
            shrimp_hatched: 0,
            shrimp_removed: 0,
            water_changed_l: 0.0,
            food_added_g: 0.0,
        }
    }

    fn observe(&mut self, reading: Reading) {
        self.peak_tan_mg_n_per_l = self.peak_tan_mg_n_per_l.max(reading.nitrogen[0]);
        self.peak_nitrite_mg_n_per_l = self.peak_nitrite_mg_n_per_l.max(reading.nitrogen[1]);
        self.min_do_mg_per_l = self.min_do_mg_per_l.min(reading.do_mg_l);
        self.min_ph = self.min_ph.min(reading.ph);
        self.max_ph = self.max_ph.max(reading.ph);
    }

    /// Counters stop at the bounds a comparison file may hold, so every save reopens.
    fn apply(&mut self, action: &PlayerAction, volume_l: f64) {
        match action {
            PlayerAction::Feed { grams } => {
                self.food_added_g = (self.food_added_g + grams).min(MAX_FOOD_ADDED_G);
            }
            PlayerAction::WaterChangePercent { percent, .. } => {
                self.water_changed_l =
                    (self.water_changed_l + percent / 100.0 * volume_l).min(MAX_WATER_CHANGED_L);
            }
            PlayerAction::AddShrimp { count } => add_shrimp(&mut self.shrimp_entrants, *count),
            PlayerAction::RemoveShrimp { count } => add_shrimp(&mut self.shrimp_removed, *count),
            _ => {}
        }
    }

    fn check(&self) -> Result<(), String> {
        let values = [
            self.peak_tan_mg_n_per_l,
            self.peak_nitrite_mg_n_per_l,
            self.min_do_mg_per_l,
            self.min_ph,
            self.max_ph,
            self.water_changed_l,
            self.food_added_g,
        ];
        if !values
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0)
            || self.min_ph > self.max_ph
        {
            return Err("Comparison totals must be finite, nonnegative and ordered.".into());
        }
        let counts = [
            self.shrimp_entrants,
            self.shrimp_hatched,
            self.shrimp_removed,
        ];
        if counts.iter().any(|&count| count > MAX_SHRIMP_TOTAL) {
            return Err(format!(
                "Comparison shrimp counts must be at most {MAX_SHRIMP_TOTAL}."
            ));
        }
        if self.water_changed_l > MAX_WATER_CHANGED_L || self.food_added_g > MAX_FOOD_ADDED_G {
            return Err(
                "Comparison water and food totals exceed the simulation clock's limits.".into(),
            );
        }
        Ok(())
    }
}

/// Summary metrics. IDs match the experiment runner's where one exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    PeakTan,
    PeakNitrite,
    FinalNitrate,
    MinDo,
    PhRange,
    Adults,
    SubAdults,
    Juveniles,
    Survival,
    Plants,
    Algae,
    WaterChanged,
    FoodAdded,
}

impl Metric {
    pub const ALL: [Self; 13] = [
        Self::PeakTan,
        Self::PeakNitrite,
        Self::FinalNitrate,
        Self::MinDo,
        Self::PhRange,
        Self::Adults,
        Self::SubAdults,
        Self::Juveniles,
        Self::Survival,
        Self::Plants,
        Self::Algae,
        Self::WaterChanged,
        Self::FoodAdded,
    ];

    /// ID, label, unit and decimals shown.
    pub fn info(self) -> (&'static str, &'static str, &'static str, usize) {
        match self {
            Self::PeakTan => ("peak_tan_mg_n_per_l", "Peak TAN", "mg N/L", 3),
            Self::PeakNitrite => ("peak_nitrite_mg_n_per_l", "Peak nitrite", "mg N/L", 3),
            Self::FinalNitrate => ("final_nitrate_mg_n_per_l", "Final nitrate", "mg N/L", 3),
            Self::MinDo => ("min_do_mg_per_l", "Min dissolved oxygen", "mg/L", 2),
            Self::PhRange => ("ph_range", "pH range", "", 2),
            Self::Adults => ("final_adult_shrimp_count", "Adults", "", 0),
            Self::SubAdults => ("final_sub_adult_shrimp_count", "Sub-adults", "", 0),
            Self::Juveniles => ("final_juvenile_shrimp_count", "Juveniles", "", 0),
            Self::Survival => ("shrimp_survival_fraction", "Shrimp survival", "%", 1),
            Self::Plants => ("final_plant_biomass_g", "Plant biomass", "g", 2),
            Self::Algae => ("final_algae_biomass_g", "Algae biomass", "g", 2),
            Self::WaterChanged => ("water_changed_l", "Water changed", "L", 2),
            Self::FoodAdded => ("food_added_g", "Food added", "g", 2),
        }
    }

    /// Survival is a percentage here and has no value before any shrimp entered.
    pub fn value(self, totals: &Totals, view: &TankSnapshot) -> Option<f64> {
        Some(match self {
            Self::PeakTan => totals.peak_tan_mg_n_per_l,
            Self::PeakNitrite => totals.peak_nitrite_mg_n_per_l,
            Self::FinalNitrate => view.nitrate_mg_n_per_l,
            Self::MinDo => totals.min_do_mg_per_l,
            Self::PhRange => totals.max_ph - totals.min_ph,
            Self::Adults => view.adult_shrimp_count.into(),
            Self::SubAdults => view.sub_adult_count.into(),
            Self::Juveniles => view.juveniles_count.into(),
            Self::Survival => {
                let entrants = totals.shrimp_entrants.saturating_add(totals.shrimp_hatched);
                if entrants == 0 {
                    return None;
                }
                u64::from(view.total_shrimp_count).saturating_add(totals.shrimp_removed) as f64
                    * 100.0
                    / entrants as f64
            }
            Self::Plants => view.total_plant_biomass_g,
            Self::Algae => view.suspended_algae_biomass_g + view.periphyton_biomass_g,
            Self::WaterChanged => totals.water_changed_l,
            Self::FoodAdded => totals.food_added_g,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub hour: u64,
    pub kind: ActionKind,
}

pub struct Side {
    pub name: String,
    pub rules: Vec<Rule>,
    tank: Tank,
    totals: Totals,
    markers: VecDeque<Marker>,
    stopped: Option<String>,
}

impl Side {
    fn new(name: &str, tank: Tank, totals: Totals, stopped: Option<String>) -> Self {
        Self {
            name: name.into(),
            rules: Vec::new(),
            tank,
            totals,
            markers: VecDeque::new(),
            stopped,
        }
    }

    pub fn tank(&self) -> &Tank {
        &self.tank
    }

    pub fn totals(&self) -> &Totals {
        &self.totals
    }

    pub fn metric(&self, metric: Metric) -> Option<f64> {
        metric.value(&self.totals, self.tank.snapshot())
    }

    /// Care actions applied since the comparison started or was loaded, oldest first.
    pub fn markers(&self) -> &VecDeque<Marker> {
        &self.markers
    }

    /// The error that stopped this side.
    pub fn stopped(&self) -> Option<&str> {
        self.stopped.as_deref()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), String> {
        if let Some(error) = &self.stopped {
            return Err(format!("{} has stopped: {error}", self.name));
        }
        self.tank.queue(action)
    }

    /// One tap of `quick`, as on a single tank. A toggle switches what a rule due
    /// this hour sets.
    pub fn queue_quick(&mut self, quick: QuickAction, source: &str) -> Result<QuickResult, String> {
        if let Some(error) = &self.stopped {
            return Err(format!("{} has stopped: {error}", self.name));
        }
        let care = self.waiting().unwrap_or_default();
        let planned = self.tank.equipment_after(&care);
        self.tank.queue_quick_from(quick, source, &planned)
    }

    /// Rub a pane, as on a single tank.
    pub fn rub(&mut self, pane: GlassPane, cells: GlassCells, again: bool) -> Result<(), String> {
        if let Some(error) = &self.stopped {
            return Err(format!("{} has stopped: {error}", self.name));
        }
        self.tank.rub(pane, cells, again)
    }

    /// Take the last rubbing of `pane` back, if it still waits.
    pub(crate) fn unrub(&mut self, pane: GlassPane) -> Result<bool, String> {
        self.tank.take_back(QuickAction::Rub(pane))
    }

    /// Add a rule at the end of the list, as the care form or a file supplies it.
    pub fn add_rule(&mut self, rule: Rule) -> Result<(), String> {
        if self.rules.len() >= MAX_RULES {
            return Err(format!("Each side holds at most {MAX_RULES} rules."));
        }
        self.check_source(&rule)?;
        self.rules.push(rule);
        Ok(())
    }

    pub fn replace_rule(&mut self, index: usize, rule: Rule) -> Result<(), String> {
        self.check_source(&rule)?;
        self.rules[index] = rule;
        Ok(())
    }

    /// The engine checks a water change's source only when the action is queued,
    /// so a rule naming a source this tank lacks would stop the side later.
    fn check_source(&self, rule: &Rule) -> Result<(), String> {
        match &rule.action {
            PlayerAction::WaterChangePercent {
                source_profile_id, ..
            } if !self.tank.sources().any(|id| id == source_profile_id) => Err(format!(
                "Water source `{source_profile_id}` is not in this tank."
            )),
            _ => Ok(()),
        }
    }

    /// Events stamped at or after `hour`, oldest first.
    pub fn events_since(&self, hour: u64) -> impl Iterator<Item = &SimEvent> {
        self.tank
            .events()
            .iter()
            .filter(move |event| u64::from(event.day) * 24 + u64::from(event.hour) >= hour)
    }

    /// Rules due at the tank's hour, each with its number in the list.
    fn due(&self) -> (Vec<usize>, Vec<PlayerAction>) {
        let clock = &self.tank.state().environment;
        (self.rules.iter().enumerate())
            .filter(|(_, rule)| rule.due(clock.day, clock.hour_of_day))
            .map(|(index, rule)| (index + 1, rule.action.clone()))
            .unzip()
    }

    /// Everything the hour under way applies, in order, or which rule the engine
    /// will refuse. Nothing when this side has stopped.
    pub fn waiting(&self) -> Result<Vec<PlayerAction>, String> {
        if self.stopped.is_some() {
            return Ok(Vec::new());
        }
        let (numbers, due) = self.due();
        if due.is_empty() {
            return Ok(self.tank.queued_actions());
        }
        let mut trial = self.tank.fork();
        for (number, action) in numbers.into_iter().zip(due) {
            let label = ActionKind::split(&action).0.label();
            trial.queue(action).map_err(|error| {
                let (name, at) = (&self.name, (self.tank.hour() + 1) % 24);
                format!("Rule {number} ({label}) will stop {name} at {at:02}:00: {error}.")
            })?;
        }
        Ok(trial.queued_actions())
    }

    fn step_hour(&mut self) -> Result<(), String> {
        let state = self.tank.state();
        let day = state.environment.day;
        let hour = state.environment.hour_of_day;
        let volume_l = state.water_volume_l();
        let (numbers, due) = self.due();
        // A failed hour leaves only the one-off actions queued before it.
        let outcome = self
            .tank
            .advance_hour_with(&due)
            .map_err(|(index, error)| match index {
                Some(index) => format!(
                    "rule {} ({}) failed on day {day} at {hour:02}:00: {error}",
                    numbers[index],
                    ActionKind::split(&due[index]).0.label()
                ),
                None => error,
            })?;
        self.record_hour(outcome, volume_l);
        Ok(())
    }

    fn record_hour(&mut self, outcome: AdvancedHour, volume_l: f64) {
        let AdvancedHour {
            applied,
            reading,
            hatched,
        } = outcome;
        for action in &applied {
            self.totals.apply(action, volume_l);
            if self.markers.len() == MAX_MARKERS {
                self.markers.pop_front();
            }
            self.markers.push_back(Marker {
                hour: reading.hour - 1,
                kind: ActionKind::split(action).0,
            });
        }
        self.totals.observe(reading);
        add_shrimp(&mut self.totals.shrimp_hatched, hatched);
    }
}

fn add_shrimp(total: &mut u64, count: u32) {
    *total = total.saturating_add(count.into()).min(MAX_SHRIMP_TOTAL);
}

pub struct Comparison {
    sides: Box<[Side; 2]>,
    start_hour: u64,
    target: u64,
}

impl Comparison {
    /// Two copies of `tank` with the same state, RNG position and queued actions.
    pub fn fork(tank: &Tank) -> Self {
        let totals = Totals::new(tank.snapshot());
        let side = |name: &str| Side::new(name, tank.fork(), totals.clone(), None);
        Self {
            sides: Box::new([side(LETTERS[0]), side(LETTERS[1])]),
            start_hour: tank.hour(),
            target: tank.hour(),
        }
    }

    pub fn sides(&self) -> &[Side; 2] {
        &self.sides
    }

    pub fn side_mut(&mut self, index: usize) -> &mut Side {
        &mut self.sides[index]
    }

    pub fn start_hour(&self) -> u64 {
        self.start_hour
    }

    fn active(&self) -> impl Iterator<Item = &Side> {
        self.sides.iter().filter(|side| side.stopped.is_none())
    }

    /// The furthest running side, or the furthest side once both stop.
    pub fn snapshot(&self) -> &TankSnapshot {
        let lead = self.active().max_by_key(|side| side.tank.hour());
        let side = lead.or_else(|| self.sides.iter().max_by_key(|side| side.tank.hour()));
        side.unwrap().tank.snapshot()
    }

    pub fn remaining(&self) -> u32 {
        self.active()
            .map(|side| self.target.saturating_sub(side.tank.hour()) as u32)
            .max()
            .unwrap_or(0)
    }

    /// Whether this side still has hours of the batch to run.
    pub fn is_behind(&self, index: usize) -> bool {
        let side = &self.sides[index];
        side.stopped.is_none() && side.tank.hour() < self.target
    }

    pub fn available_hours(&self) -> u32 {
        self.active()
            .map(|side| side.tank.available_hours())
            .min()
            .unwrap_or(0)
    }

    pub fn schedule(&mut self, hours: u32) -> Result<(), String> {
        let Some(now) = self.active().map(|side| side.tank.hour()).max() else {
            return Err("Both tanks have stopped.".into());
        };
        let available = self.available_hours();
        if hours > 0 && available == 0 {
            return Err(SimError::ClockExhausted.to_string());
        }
        self.target = now + u64::from(hours.min(available));
        Ok(())
    }

    /// Stop after the side that is behind catches up.
    pub fn cancel(&mut self) {
        self.target = self
            .active()
            .map(|side| side.tank.hour())
            .max()
            .unwrap_or(0);
    }

    /// Check the frame deadline before each side's hour. Returns messages for sides that stopped.
    pub fn advance_slice(&mut self, has_time: impl FnMut() -> bool) -> Vec<String> {
        self.advance(has_time, false)
    }

    pub(crate) fn advance_frame(&mut self, has_time: impl FnMut() -> bool) -> Vec<String> {
        self.advance(has_time, true)
    }

    fn advance(&mut self, mut has_time: impl FnMut() -> bool, show_care: bool) -> Vec<String> {
        let before = [self.sides[0].tank.hour(), self.sides[1].tank.hour()];
        let mut stopped = Vec::new();
        loop {
            let next = (0..2)
                .filter(|&index| self.is_behind(index))
                .min_by_key(|&index| self.sides[index].tank.hour());
            let Some(index) = next else { break };
            if !has_time() {
                break;
            }
            let side = &mut self.sides[index];
            let cues = side.tank.care_cues();
            if let Err(error) = side.step_hour() {
                stopped.push(format!("{} stopped: {error}", side.name));
                side.stopped = Some(error);
            } else if show_care && side.tank.care_cues() != cues {
                break;
            }
        }
        for (side, hour) in self.sides.iter_mut().zip(before) {
            if side.tank.hour() != hour {
                side.tank.refresh_view();
            }
        }
        stopped
    }

    /// End the comparison and continue with one side as a normal tank.
    pub fn keep(self, index: usize) -> Tank {
        self.sides.into_iter().nth(index).unwrap().tank
    }

    /// Whether the running sides share one hour, as a comparison file requires.
    /// Mid-batch the side that is behind is one hour short.
    pub fn synchronized(&self) -> bool {
        let mut clocks = self.active().map(|side| side.tank.hour());
        clocks
            .next()
            .is_none_or(|first| clocks.all(|hour| hour == first))
    }

    pub fn save(&self) -> Result<String, String> {
        if !self.synchronized() {
            return Err(UNSYNCHRONIZED.into());
        }
        let sides = self
            .sides
            .iter()
            .zip(LETTERS)
            .map(|(side, letter)| {
                let save = side.tank.save().map_err(|error| error.to_string())?;
                let name = side.name.trim();
                Ok(SideFile {
                    name: if name.is_empty() { letter } else { name }.into(),
                    rules: side.rules.clone(),
                    totals: side.totals.clone(),
                    stopped: side.stopped.clone(),
                    save: RawValue::from_string(save).map_err(|error| error.to_string())?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        serde_json::to_string(&ComparisonFile {
            format: FORMAT.into(),
            version: VERSION,
            start_hour: self.start_hour,
            sides,
        })
        .map_err(|error| error.to_string())
    }

    pub fn csv_at_shared_hour(&self) -> Result<String, String> {
        if !self.synchronized() {
            return Err(UNSYNCHRONIZED.into());
        }
        Ok(self.csv())
    }

    fn load(json: &str) -> Result<Self, String> {
        let file: ComparisonFile = serde_json::from_str(json).map_err(|error| error.to_string())?;
        if file.format != FORMAT || file.version != VERSION {
            return Err(format!(
                "Comparison files must be {FORMAT} version {VERSION}."
            ));
        }
        let [a, b]: [SideFile; 2] = file
            .sides
            .try_into()
            .map_err(|_| "A comparison holds exactly two sides.")?;
        let start_hour = file.start_hour;
        let side = |letter: &str, file: SideFile| -> Result<Side, String> {
            let context = |error: String| format!("Side {letter}: {error}");
            let name = file.name.trim();
            if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
                return Err(context(format!(
                    "names have 1 to {MAX_NAME_CHARS} characters."
                )));
            }
            file.totals.check().map_err(context)?;
            let tank = Tank::load(file.save.get()).map_err(context)?;
            if tank.hour() < start_hour {
                return Err(context(
                    "the tank is older than the comparison start.".into(),
                ));
            }
            let mut side = Side::new(name, tank, file.totals, file.stopped);
            for (index, rule) in file.rules.into_iter().enumerate() {
                rule.check()
                    .and_then(|()| side.add_rule(rule))
                    .map_err(|error| context(format!("rule {}: {error}", index + 1)))?;
            }
            Ok(side)
        };
        let sides = Box::new([side(LETTERS[0], a)?, side(LETTERS[1], b)?]);
        let mut comparison = Self {
            sides,
            start_hour,
            target: 0,
        };
        if !comparison.synchronized() {
            return Err(UNSYNCHRONIZED.into());
        }
        comparison.cancel();
        Ok(comparison)
    }

    /// Both histories, ordered by hour and then side.
    pub fn csv(&self) -> String {
        let mut rows: Vec<(u64, usize, &Reading)> = self
            .sides
            .iter()
            .enumerate()
            .flat_map(|(index, side)| {
                side.tank
                    .history()
                    .points()
                    .map(move |point| (point.hour, index, point))
            })
            .collect();
        rows.sort_by_key(|&(hour, index, _)| (hour, index));
        let mut csv = String::from(CSV_HEADER);
        for (hour, index, r) in rows {
            let [tan, nitrite, nitrate] = r.nitrogen;
            let [adults, sub_adults, juveniles] = r.stages;
            csv += &format!(
                "{hour},{},{},{tan},{nitrite},{nitrate},{},{},{},{},{adults},{sub_adults},{juveniles},{},{}\n",
                hour as f64 / 24.0,
                LETTERS[index],
                r.do_mg_l,
                r.ph,
                r.temperature,
                r.shrimp,
                r.plants_g,
                r.algae_g,
            );
        }
        csv
    }
}

const UNSYNCHRONIZED: &str = "Running sides must be at the same hour.";

pub const CSV_HEADER: &str = "hour,day,side,tan_mg_n_per_l,nitrite_mg_n_per_l,nitrate_mg_n_per_l,do_mg_per_l,ph,water_temperature_c,total_shrimp_count,adults_count,sub_adults_count,juveniles_count,plants_g,algae_g\n";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ComparisonFile {
    format: String,
    version: u32,
    start_hour: u64,
    sides: Vec<SideFile>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SideFile {
    name: String,
    rules: Vec<Rule>,
    totals: Totals,
    stopped: Option<String>,
    save: Box<RawValue>,
}

pub enum Loaded {
    Tank(Box<Tank>),
    Comparison(Comparison),
}

/// Open a comparison file, marked by its exact `format` value and the
/// wrapper's own fields, or a standard save.
pub fn load(json: &str) -> Result<Loaded, String> {
    #[derive(Deserialize)]
    struct Probe {
        format: Option<serde_json::Value>,
        version: Option<IgnoredAny>,
        start_hour: Option<IgnoredAny>,
        sides: Option<IgnoredAny>,
    }
    match serde_json::from_str::<Probe>(json) {
        Ok(Probe {
            format: Some(format),
            version: Some(_),
            start_hour: Some(_),
            sides: Some(_),
        }) if format == FORMAT => Comparison::load(json).map(Loaded::Comparison),
        _ => Tank::load(json).map(|tank| Loaded::Tank(Box::new(tank))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{EventKind, SaveFile, SimSeed};
    use tank_scenarios::startup_defaults_for_scenario;

    #[test]
    fn records_committed_hatches_with_an_unparseable_summary() {
        let mut options = startup_defaults_for_scenario("medium_planted").unwrap();
        options.initial_adult_shrimp_count = Some(20);
        let tank = Tank::start("medium_planted", SimSeed(42), options).unwrap();
        let mut comparison = Comparison::fork(&tank);
        let side = comparison.side_mut(0);
        let volume_l = tank.snapshot().water_volume_l;
        let outcome = (0..30 * 24)
            .map(|_| side.tank.advance_hour_with(&[]).unwrap())
            .find(|outcome| outcome.hatched > 0)
            .expect("stocked tank should hatch a clutch");
        let expected = u64::from(outcome.hatched);

        let mut save = SaveFile::from_json(&side.tank.save().unwrap()).unwrap();
        let hatch = save
            .state
            .event_log
            .iter_mut()
            .rev()
            .find(|event| event.kind == EventKind::ShrimpHatched)
            .unwrap();
        hatch.summary = "A clutch hatched.".into();
        side.tank = Tank::load(&save.to_json().unwrap()).unwrap();

        side.record_hour(outcome, volume_l);
        assert_eq!(side.totals().shrimp_hatched, expected);
    }
}
