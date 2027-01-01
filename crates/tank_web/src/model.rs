use std::{collections::VecDeque, ops::Range};

use tank_core::{
    systems::light::hourly_light_fraction, Engine, EventCause, EventKind, GlassCells, GlassPane,
    GlassPart, HabitatKind, PlayerAction, SaveFile, SimError, SimEvent, SimSeed, SimulationEngine,
    TankSnapshot, TankState, WaterState, MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, StartupOverrides};

use crate::{
    history::{History, Reading},
    quick::{preferred_source, Equipment, QuickAction, QuickResult},
    readings::HIDING,
    scene::{green, DEATH_CUE_HOURS},
};

/// Shrimp that died during the hour ending at `hour`, hours since day 0, 00:00.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deaths {
    pub hour: u64,
    pub count: u32,
    /// Hunger took some of them.
    pub starved: bool,
}

pub(crate) struct AdvancedHour {
    pub applied: Vec<PlayerAction>,
    pub reading: Reading,
    pub hatched: u32,
}

/// First reading that shows the most recent care of a kind, and how often that hour gave it.
pub(crate) type Cue = (Option<u64>, u32);

/// `cue` with the same care once more, for the reading of `hour`.
pub(crate) fn again(cue: Cue, hour: u64) -> Cue {
    (Some(hour), if cue.0 == Some(hour) { cue.1 + 1 } else { 1 })
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct CareCues {
    pub fed: Cue,
    pub water_changed: Cue,
    pub wiped: Cue,
}

impl CareCues {
    fn from_events(events: &[SimEvent], hour: u64) -> Self {
        let latest = |kind| {
            events
                .iter()
                .filter(|event| event.kind == kind)
                .map(|event| u64::from(event.day) * 24 + u64::from(event.hour) + 1)
                .filter(|&at| at <= hour)
                .fold(Cue::default(), |cue, at| {
                    if Some(at) < cue.0 {
                        cue
                    } else {
                        again(cue, at)
                    }
                })
        };
        Self {
            fed: latest(EventKind::Feeding),
            water_changed: latest(EventKind::WaterChanged),
            wiped: latest(EventKind::GlassCleaned),
        }
    }
}

/// Light, Air and glass taps still in the queue, which a second tap takes back, and rubbings.
#[derive(Clone)]
struct Toggles {
    /// The engine before the first of them, whose queue starts the current one.
    before: Engine,
    /// Each tap and where its actions sit in the queue, in queue order.
    queued: Vec<(QuickAction, Range<usize>)>,
}

/// The water at the end of an hour, and whether the lamp was on during any of it.
#[derive(Clone, Copy)]
pub(crate) struct PastHour {
    pub ph: f64,
    pub kh_d: f64,
    pub lit: bool,
}

pub struct Tank {
    engine: Engine,
    view: TankSnapshot,
    history: History,
    /// The last 24 hours that ran here at most, oldest first.
    last_day: VecDeque<PastHour>,
    /// The last hour at whose end algae on the front pane hid the tank, unless someone wiped it since.
    hid_at: Option<u64>,
    remaining: u32,
    deaths: Vec<Deaths>,
    /// Shrimp that a keeper added here, in this session.
    bought: u32,
    care_cues: CareCues,
    equipment: Equipment,
    toggles: Option<Toggles>,
    /// The source water picked at setup, which a save does not hold.
    setup_water: Option<String>,
}

/// `before` with `care` queued after its own.
fn with_queue(
    before: &Engine,
    care: impl IntoIterator<Item = PlayerAction>,
) -> Result<Engine, String> {
    let mut engine = before.clone();
    for action in care {
        engine
            .apply_action(action)
            .map_err(|error| error.to_string())?;
    }
    Ok(engine)
}

/// Whether hunger took some of those that died in the hour ending at `hour`. A molt or a clutch can fail for want of
/// stores while others die of something else.
pub(crate) fn hunger_killed(log: &[SimEvent], hour: u64) -> bool {
    (log.iter().rev())
        .take_while(|event| u64::from(event.day) * 24 + u64::from(event.hour) == hour)
        .any(|event| {
            event.kind == EventKind::ShrimpDied
                && event.cause_codes.contains(&EventCause::Starvation)
        })
}

impl Tank {
    pub fn start(scenario: &str, seed: SimSeed, options: StartupOverrides) -> Result<Self, String> {
        let setup_water = options.source_water_profile_id.clone();
        let state =
            seeded_state_with_full_overrides(seed, scenario, options).map_err(|e| e.to_string())?;
        Ok(Self {
            setup_water,
            ..Self::new(Engine::from_parts(state, vec![]))
        })
    }

    /// Start a tank at midnight and run it to its opening hour, where everything
    /// this page records about it begins.
    pub fn open(scenario: &str, seed: SimSeed, options: StartupOverrides) -> Result<Self, String> {
        let mut tank = Self::start(scenario, seed, options)?;
        for _ in 0..tank.equipment.opening_hour() {
            tank.advance_hour().map_err(|error| error.to_string())?;
        }
        Ok(Self {
            setup_water: tank.setup_water,
            last_day: tank.last_day,
            hid_at: tank.hid_at,
            ..Self::new(tank.engine)
        })
    }

    /// An independent copy with the same state, RNG position and queued
    /// actions. Its chart history starts at the current reading.
    pub fn fork(&self) -> Self {
        let mut fork = Self::new(self.engine.clone());
        fork.care_cues = self.care_cues;
        fork.equipment.clone_from(&self.equipment);
        fork.toggles = self.toggles.clone();
        fork.last_day.clone_from(&self.last_day);
        fork.hid_at = self.hid_at;
        fork.setup_water.clone_from(&self.setup_water);
        fork
    }

    fn new(engine: Engine) -> Self {
        let view = engine.snapshot();
        let reading = Reading::from(&view);
        let care_cues = CareCues::from_events(&engine.full_state().event_log, reading.hour);
        let history = History::new(reading);
        let equipment = Equipment::new(engine.full_state());
        let hides = green(engine.full_state(), HabitatKind::FrontGlass) >= HIDING;
        Self {
            hid_at: hides.then_some(reading.hour),
            engine,
            view,
            history,
            last_day: VecDeque::new(),
            remaining: 0,
            deaths: Vec::new(),
            bought: 0,
            care_cues,
            equipment,
            toggles: None,
            setup_water: None,
        }
    }

    /// Open a save. Care that waits in it and is what a tap does can be taken back like that tap.
    pub fn load(json: &str) -> Result<Self, String> {
        let mut save = SaveFile::from_json(json).map_err(|error| error.to_string())?;
        let care = std::mem::take(&mut save.queued_actions);
        let mut tank = Self::new(save.into_engine().map_err(|error| error.to_string())?);
        let mut planned = tank.equipment.clone();
        for action in care {
            let tap = QuickAction::that_queued(&action, &planned);
            planned.apply(&action);
            match tap {
                Some(quick) => tank.queue_undoable(quick, vec![action])?,
                None => tank.queue(action)?,
            }
        }
        Ok(tank)
    }

    pub fn save(&self) -> Result<String, SimError> {
        SaveFile::from_engine(&self.engine)?.to_json()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), String> {
        let set = QuickAction::toggle_for(&action);
        self.engine
            .apply_action(action)
            .map_err(|error| error.to_string())?;
        // The next tap answers this newer setting instead of taking a tap back.
        if let Some(toggles) = &mut self.toggles {
            (toggles.queued).retain(|(quick, _)| !set.is_some_and(|set| set.replaces(*quick)));
        }
        Ok(())
    }

    /// Queue what one tap of `quick` does, drawing any new water from `source`.
    /// A second tap of a toggle or a pane in the same hour takes the first back instead,
    /// so settings that only the first tap would replace stay as they were. Another flow of the filter takes the
    /// place of one that waits.
    pub fn queue_quick(&mut self, quick: QuickAction, source: &str) -> Result<QuickResult, String> {
        self.queue_quick_from(quick, source, &self.planned_equipment())
    }

    /// The same with the equipment as `planned`, which a toggle switches.
    pub(crate) fn queue_quick_from(
        &mut self,
        quick: QuickAction,
        source: &str,
        planned: &Equipment,
    ) -> Result<QuickResult, String> {
        let waiting = self.waiting().find(|tap| quick.replaces(*tap));
        if let Some(waiting) = waiting {
            self.take_back(waiting)?;
            if waiting == quick {
                return Ok(QuickResult::TakenBack);
            }
        }
        let actions = quick.actions(planned, source);
        if quick.undoable() {
            self.queue_undoable(quick, actions)?;
        } else {
            for action in actions {
                self.queue(action)?;
            }
        }
        Ok(QuickResult::Queued)
    }

    fn queue_undoable(
        &mut self,
        quick: QuickAction,
        actions: Vec<PlayerAction>,
    ) -> Result<(), String> {
        let before = self.toggles.is_none().then(|| self.engine.clone());
        let start = self.engine.queued_len();
        for action in actions {
            self.queue(action)?;
        }
        let end = self.engine.queued_len();
        self.toggles
            .get_or_insert_with(|| Toggles {
                before: before.expect("no tap waited"),
                queued: Vec::new(),
            })
            .queued
            .push((quick, start..end));
        Ok(())
    }

    /// Wipe `cells` of `pane`. With `again` they join the last rubbing of this pane that waits for the
    /// hour, so that one rubbing is one care action however many strokes it takes.
    pub fn rub(&mut self, pane: GlassPane, cells: GlassCells, again: bool) -> Result<(), String> {
        let quick = QuickAction::Rub(pane);
        let wipe = |cells| PlayerAction::CleanGlass {
            pane,
            fraction: 1.0,
            part: GlassPart::Cells(cells),
        };
        let last = self.toggles.iter().flat_map(|toggles| &toggles.queued);
        let last = last.rev().find(|(tap, _)| again && *tap == quick);
        let Some(place) = last.map(|(_, places)| places.start) else {
            return self.queue_undoable(quick, vec![wipe(cells)]);
        };
        let mut care = self.queued_actions();
        if let PlayerAction::CleanGlass { part, .. } = &mut care[place] {
            let all = part.cells().or(&cells);
            if all == part.cells() {
                return Ok(());
            }
            *part = GlassPart::Cells(all);
        }
        let before = &self.toggles.as_ref().expect("a rubbing waits").before;
        self.engine = with_queue(before, care.drain(before.queued_len()..))?;
        Ok(())
    }

    /// Whether a second tap of `quick` would take a first one back.
    pub(crate) fn waits(&self, quick: QuickAction) -> bool {
        self.waiting().any(|tap| tap == quick)
    }

    /// The taps that a second one would take back.
    fn waiting(&self) -> impl Iterator<Item = QuickAction> + '_ {
        let taps = self.toggles.iter().flat_map(|toggles| &toggles.queued);
        taps.map(|(tap, _)| *tap)
    }

    /// Remove the actions of an earlier tap of `quick` from the queue, keeping
    /// every other action in order. Returns whether there was such a tap.
    pub(crate) fn take_back(&mut self, quick: QuickAction) -> Result<bool, String> {
        let Some(toggles) = &mut self.toggles else {
            return Ok(false);
        };
        let Some(index) = toggles.queued.iter().rposition(|(tap, _)| *tap == quick) else {
            return Ok(false);
        };
        let taken = toggles.queued[index].1.clone();
        let kept = toggles.before.queued_len();
        let care = self.engine.queued_actions().into_iter().enumerate();
        let care = care.filter(|(place, _)| *place >= kept && !taken.contains(place));
        self.engine = with_queue(&toggles.before, care.map(|(_, action)| action))?;
        toggles.queued.remove(index);
        for (_, places) in &mut toggles.queued[index..] {
            *places = places.start - taken.len()..places.end - taken.len();
        }
        Ok(true)
    }

    /// Queue `actions` after those already queued and run one hour, returning
    /// every action the hour applied. On any failure the tank, queue included,
    /// is left as it was before `actions`; a rejected action's index comes back
    /// with the error.
    pub fn step_hour_with(
        &mut self,
        actions: &[PlayerAction],
    ) -> Result<Vec<PlayerAction>, (Option<usize>, String)> {
        let AdvancedHour { applied, .. } = self.advance_hour_with(actions)?;
        self.refresh_view();
        Ok(applied)
    }

    pub(crate) fn advance_hour_with(
        &mut self,
        actions: &[PlayerAction],
    ) -> Result<AdvancedHour, (Option<usize>, String)> {
        let before = (!actions.is_empty()).then(|| self.engine.clone());
        let result = actions
            .iter()
            .enumerate()
            .try_for_each(|(index, action)| {
                self.engine
                    .apply_action(action.clone())
                    .map_err(|error| (Some(index), error))
            })
            .and_then(|()| self.advance_hour().map_err(|error| (None, error)));
        if result.is_err() {
            if let Some(before) = before {
                self.engine = before;
            }
        }
        result.map_err(|(index, error)| (index, error.to_string()))
    }

    pub fn queued_actions(&self) -> Vec<PlayerAction> {
        self.engine.queued_actions()
    }

    /// Simulation hours since day 0, 00:00.
    pub fn hour(&self) -> u64 {
        let clock = &self.state().environment;
        u64::from(clock.day) * 24 + u64::from(clock.hour_of_day)
    }

    pub fn snapshot(&self) -> &TankSnapshot {
        &self.view
    }

    pub fn state(&self) -> &TankState {
        self.engine.full_state()
    }

    /// Deaths seen in this session within the last [`DEATH_CUE_HOURS`], oldest first.
    pub fn deaths(&self) -> &[Deaths] {
        &self.deaths
    }

    pub(crate) fn bought(&self) -> u32 {
        self.bought
    }

    pub(crate) fn care_cues(&self) -> CareCues {
        self.care_cues
    }

    pub fn equipment(&self) -> &Equipment {
        &self.equipment
    }

    /// The equipment once every queued action has run.
    pub fn planned_equipment(&self) -> Equipment {
        self.equipment_after(&self.queued_actions())
    }

    pub(crate) fn equipment_after(&self, care: &[PlayerAction]) -> Equipment {
        let mut planned = self.equipment.clone();
        for action in care {
            planned.apply(action);
        }
        planned
    }

    pub(crate) fn last_day(&self) -> &VecDeque<PastHour> {
        &self.last_day
    }

    /// Whether algae on the front pane hid the tank within the last day.
    pub(crate) fn hid_lately(&self) -> bool {
        self.hid_at.is_some_and(|at| self.hour() - at < 24)
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn events(&self) -> &[SimEvent] {
        &self.engine.full_state().event_log
    }

    pub fn sources(&self) -> impl Iterator<Item = &str> {
        self.engine
            .full_state()
            .source_water_catalog
            .keys()
            .map(String::as_str)
    }

    /// The source water to select when this tank opens: its setup water, or
    /// for a loaded one the usual default if it suits the shrimp, else one that does.
    pub fn opening_source(&self) -> &str {
        let usual = preferred_source(self.setup_water.as_deref(), self.sources());
        let state = self.state();
        // An edited save may hold no source water at all.
        let suits = |id: &&str| {
            state.source_water_catalog.get(*id).is_some_and(|profile| {
                let water = WaterState::from_source_profile_for_volume_l(profile, 1.0);
                let shrimp = &state.shrimp_params;
                let [gh, kh] = [water.gh_d(1.0), water.kh_d(1.0)];
                shrimp
                    .suitability(shrimp.optimal_temp_min_c, gh, kh, water.ph)
                    .is_empty()
            })
        };
        if self.setup_water.is_some() || suits(&usual) {
            return usual;
        }
        // RO with bee salts holds the GH that nearly pure water lacks.
        let sources: Vec<&str> = self.sources().filter(suits).collect();
        let best = ["bee_ro", "sulawesi_mineral"]
            .into_iter()
            .find(|id| sources.contains(id));
        best.or(sources.first().copied()).unwrap_or(usual)
    }

    pub fn seed(&self) -> SimSeed {
        self.engine.full_state().rng.seed()
    }

    pub fn remaining(&self) -> u32 {
        self.remaining
    }

    pub fn cancel(&mut self) {
        self.remaining = 0;
    }

    pub fn available_hours(&self) -> u32 {
        (MAX_SIMULATION_DAY - self.view.day) * 24 + u32::from(23 - self.view.hour)
    }

    pub fn schedule(&mut self, hours: u32) -> Result<(), SimError> {
        let available = self.available_hours();
        if hours > 0 && available == 0 {
            return Err(SimError::ClockExhausted);
        }
        self.remaining = hours.min(available);
        Ok(())
    }

    /// Check the frame deadline before starting each hour. Once started, an
    /// hour runs to completion even if it exceeds the slice. An hour that feeds,
    /// changes water or wipes glass ends the slice, so that its cue is drawn before the
    /// rest of the batch can outlast it.
    pub fn advance_slice(&mut self, mut has_time: impl FnMut() -> bool) -> Result<(), SimError> {
        let before = self.hour();
        let result = (|| {
            while self.remaining > 0 && has_time() {
                let cues = self.care_cues;
                if let Err(error) = self.advance_hour() {
                    self.cancel();
                    return Err(error);
                }
                self.remaining -= 1;
                if self.care_cues != cues {
                    break;
                }
            }
            Ok(())
        })();
        if self.hour() != before {
            self.refresh_view();
        }
        result
    }

    /// Run one hour and record its reading. A failed hour leaves the tank unchanged.
    pub fn step_hour(&mut self) -> Result<(), SimError> {
        self.advance_hour()?;
        self.refresh_view();
        Ok(())
    }

    pub(crate) fn refresh_view(&mut self) {
        self.view = self.engine.snapshot();
    }

    fn advance_hour(&mut self) -> Result<AdvancedHour, SimError> {
        let before = self.state().animal.total_count();
        let hour = self.hour() + 1;
        let (mut added, mut removed, mut wiped) = (0u32, 0u32, false);
        let mut care_cues = self.care_cues;
        let mut equipment = self.equipment.clone();
        let applied = self.queued_actions();
        for action in &applied {
            equipment.apply(action);
            match action {
                PlayerAction::AddShrimp { count } => added = added.saturating_add(*count),
                PlayerAction::RemoveShrimp { count } => removed = removed.saturating_add(*count),
                PlayerAction::Feed { grams } if *grams > 0.0 => {
                    care_cues.fed = again(care_cues.fed, hour);
                }
                PlayerAction::WaterChangePercent { percent, .. } if *percent > 0.0 => {
                    care_cues.water_changed = again(care_cues.water_changed, hour);
                }
                PlayerAction::CleanGlass { pane, fraction, .. } if *fraction > 0.0 => {
                    care_cues.wiped = again(care_cues.wiped, hour);
                    wiped |= pane.habitats().contains(&HabitatKind::FrontGlass);
                }
                _ => {}
            }
        }
        let hatched = self.engine.step_hour_with_hatches()?;
        self.bought = self.bought.saturating_add(added);
        self.care_cues = care_cues;
        self.equipment = equipment;
        self.toggles = None;
        let reading = Reading::from(self.state());
        self.history.record(reading);
        if self.last_day.len() == 24 {
            self.last_day.pop_front();
        }
        if green(self.state(), HabitatKind::FrontGlass) >= HIDING {
            self.hid_at = Some(reading.hour);
        } else if wiped {
            self.hid_at = None;
        }
        let light = &self.state().hardware.light;
        let past = PastHour {
            ph: self.state().water.ph,
            kh_d: self.state().concentrations().kh_d(),
            lit: light.enabled
                && light.intensity_index > 0.0
                && hourly_light_fraction(((hour - 1) % 24) as u8, light.photoperiod_hours) > 0.0,
        };
        self.last_day.push_back(past);
        self.record_deaths(reading.hour, before, added, removed, hatched);
        Ok(AdvancedHour {
            applied,
            reading,
            hatched,
        })
    }

    /// Account for all deaths in this completed hour, including molt injuries,
    /// by reconciling the living count with arrivals and live removals.
    fn record_deaths(&mut self, hour: u64, before: u32, added: u32, removed: u32, hatched: u32) {
        let count = before
            .saturating_add(added)
            .saturating_add(hatched)
            .saturating_sub(removed)
            .saturating_sub(self.state().animal.total_count());
        self.deaths
            .retain(|deaths| hour - deaths.hour < DEATH_CUE_HOURS);
        if count > 0 {
            let starved = hunger_killed(&self.state().event_log, hour);
            self.deaths.push(Deaths {
                hour,
                count,
                starved,
            });
        }
    }
}
