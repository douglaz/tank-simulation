use tank_core::{
    Engine, EventKind, PlayerAction, SaveFile, SimError, SimEvent, SimSeed, SimulationEngine,
    TankSnapshot, TankState, MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, StartupOverrides};

use crate::{
    history::{History, Reading},
    quick::{Equipment, QuickAction},
    scene::DEATH_CUE_HOURS,
};

/// Shrimp that died during the hour ending at `hour`, hours since day 0, 00:00.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deaths {
    pub hour: u64,
    pub count: u32,
}

pub(crate) struct AdvancedHour {
    pub applied: Vec<PlayerAction>,
    pub reading: Reading,
    pub hatched: u32,
}

/// First reading that shows the most recent feed and water change.
#[derive(Clone, Copy, Default)]
pub(crate) struct CareCues {
    pub fed: Option<u64>,
    pub water_changed: Option<u64>,
}

impl CareCues {
    fn from_events(events: &[SimEvent], hour: u64) -> Self {
        let latest = |kind| {
            events
                .iter()
                .filter(|event| event.kind == kind)
                .map(|event| u64::from(event.day) * 24 + u64::from(event.hour) + 1)
                .filter(|&at| at <= hour)
                .max()
        };
        Self {
            fed: latest(EventKind::Feeding),
            water_changed: latest(EventKind::WaterChanged),
        }
    }
}

pub struct Tank {
    engine: Engine,
    view: TankSnapshot,
    history: History,
    remaining: u32,
    deaths: Vec<Deaths>,
    care_cues: CareCues,
    equipment: Equipment,
}

impl Tank {
    pub fn start(scenario: &str, seed: SimSeed, options: StartupOverrides) -> Result<Self, String> {
        let state =
            seeded_state_with_full_overrides(seed, scenario, options).map_err(|e| e.to_string())?;
        Ok(Self::new(Engine::from_parts(state, vec![])))
    }

    /// An independent copy with the same state, RNG position and queued
    /// actions. Its chart history starts at the current reading.
    pub fn fork(&self) -> Self {
        let mut fork = Self::new(self.engine.clone());
        fork.care_cues = self.care_cues;
        fork.equipment = self.equipment;
        fork
    }

    fn new(engine: Engine) -> Self {
        let view = engine.snapshot();
        let reading = Reading::from(&view);
        let care_cues = CareCues::from_events(&engine.full_state().event_log, reading.hour);
        let history = History::new(reading);
        let equipment = Equipment::new(engine.full_state());
        Self {
            engine,
            view,
            history,
            remaining: 0,
            deaths: Vec::new(),
            care_cues,
            equipment,
        }
    }

    pub fn load(json: &str) -> Result<Self, String> {
        let engine = SaveFile::load_engine_json(json).map_err(|error| error.to_string())?;
        Ok(Self::new(engine))
    }

    pub fn save(&self) -> Result<String, SimError> {
        SaveFile::from_engine(&self.engine)?.to_json()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), String> {
        self.engine
            .apply_action(action)
            .map_err(|error| error.to_string())
    }

    /// Queue what one tap of `quick` does, drawing any new water from `source`.
    pub fn queue_quick(&mut self, quick: QuickAction, source: &str) -> Result<(), String> {
        quick
            .actions(&self.planned_equipment(), source)
            .into_iter()
            .try_for_each(|action| self.queue(action))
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

    pub(crate) fn care_cues(&self) -> CareCues {
        self.care_cues
    }

    pub fn equipment(&self) -> &Equipment {
        &self.equipment
    }

    /// The equipment once every queued action has run.
    pub fn planned_equipment(&self) -> Equipment {
        let mut planned = self.equipment;
        for action in &self.queued_actions() {
            planned.apply(action);
        }
        planned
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
    /// hour runs to completion even if it exceeds the slice.
    pub fn advance_slice(&mut self, mut has_time: impl FnMut() -> bool) -> Result<(), SimError> {
        let before = self.hour();
        let result = (|| {
            while self.remaining > 0 && has_time() {
                if let Err(error) = self.advance_hour() {
                    self.cancel();
                    return Err(error);
                }
                self.remaining -= 1;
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
        let (mut added, mut removed) = (0u32, 0u32);
        let mut care_cues = self.care_cues;
        let mut equipment = self.equipment;
        let applied = self.queued_actions();
        for action in &applied {
            equipment.apply(action);
            match action {
                PlayerAction::AddShrimp { count } => added = added.saturating_add(*count),
                PlayerAction::RemoveShrimp { count } => removed = removed.saturating_add(*count),
                PlayerAction::Feed { grams } if *grams > 0.0 => care_cues.fed = Some(hour),
                PlayerAction::WaterChangePercent { percent, .. } if *percent > 0.0 => {
                    care_cues.water_changed = Some(hour);
                }
                _ => {}
            }
        }
        let hatched = self.engine.step_hour_with_hatches()?;
        self.care_cues = care_cues;
        self.equipment = equipment;
        let reading = Reading::from(self.state());
        self.history.record(reading);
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
            self.deaths.push(Deaths { hour, count });
        }
    }
}
