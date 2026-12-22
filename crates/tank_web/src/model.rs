use tank_core::{
    Engine, EventKind, PlayerAction, SaveFile, SimError, SimEvent, SimSeed, SimulationEngine,
    TankSnapshot, TankState, MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, StartupOverrides};

use crate::{
    compare::hatched,
    history::{History, Reading},
    scene::DEATH_CUE_HOURS,
};

/// Shrimp that died during the hour ending at `hour`, hours since day 0, 00:00.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deaths {
    pub hour: u64,
    pub count: u32,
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
        fork
    }

    fn new(engine: Engine) -> Self {
        let view = engine.snapshot();
        let reading = Reading::from(&view);
        let care_cues = CareCues::from_events(&engine.full_state().event_log, reading.hour);
        let history = History::new(reading);
        Self {
            engine,
            view,
            history,
            remaining: 0,
            deaths: Vec::new(),
            care_cues,
        }
    }

    pub fn load(json: &str) -> Result<Self, String> {
        let save = SaveFile::from_json(json).map_err(|error| error.to_string())?;
        let engine = save.into_engine().map_err(|error| error.to_string())?;
        Ok(Self::new(engine))
    }

    pub fn save(&self) -> Result<String, SimError> {
        SaveFile::from_engine(&self.engine).to_json()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), String> {
        self.engine
            .apply_action(action)
            .map_err(|error| error.to_string())
    }

    /// Queue `actions` after those already queued and run one hour, returning
    /// every action the hour applied. On any failure the tank, queue included,
    /// is left as it was before `actions`; a rejected action's index comes back
    /// with the error.
    pub fn step_hour_with(
        &mut self,
        actions: &[PlayerAction],
    ) -> Result<Vec<PlayerAction>, (Option<usize>, String)> {
        let before = (!actions.is_empty()).then(|| self.engine.clone());
        let result = actions
            .iter()
            .enumerate()
            .try_for_each(|(index, action)| {
                self.engine
                    .apply_action(action.clone())
                    .map_err(|error| (Some(index), error))
            })
            .and_then(|()| {
                let applied = self.queued_actions();
                self.step_hour()
                    .map(|()| applied)
                    .map_err(|error| (None, error))
            });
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
        u64::from(self.view.day) * 24 + u64::from(self.view.hour)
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
        while self.remaining > 0 && has_time() {
            if let Err(error) = self.step_hour() {
                self.cancel();
                return Err(error);
            }
            self.remaining -= 1;
        }
        Ok(())
    }

    /// Run one hour and record its reading. A failed hour leaves the tank unchanged.
    pub fn step_hour(&mut self) -> Result<(), SimError> {
        let before = self.view.total_shrimp_count;
        let hour = self.hour() + 1;
        let (mut added, mut removed) = (0u32, 0u32);
        let mut care_cues = self.care_cues;
        for action in self.engine.queued_actions() {
            match action {
                PlayerAction::AddShrimp { count } => added = added.saturating_add(count),
                PlayerAction::RemoveShrimp { count } => removed = removed.saturating_add(count),
                PlayerAction::Feed { grams } if grams > 0.0 => care_cues.fed = Some(hour),
                PlayerAction::WaterChangePercent { percent, .. } if percent > 0.0 => {
                    care_cues.water_changed = Some(hour);
                }
                _ => {}
            }
        }
        let earlier = self.hatched_since(hour);
        self.engine.step_hours(1)?;
        self.care_cues = care_cues;
        self.view = self.engine.snapshot();
        self.history.record(Reading::from(&self.view));
        let hatched = self.hatched_since(hour).saturating_sub(earlier);
        self.record_deaths(hour, before, added, removed, hatched);
        Ok(())
    }

    /// Juveniles in the newest hatch events stamped at or after `hour`. Events
    /// the hour adds are stamped with its end and appended, so subtracting the
    /// count from before the hour leaves only the hour's own hatches, even when
    /// a loaded save holds events stamped later than its clock.
    fn hatched_since(&self, hour: u64) -> u32 {
        self.events()
            .iter()
            .rev()
            .take_while(|event| u64::from(event.day) * 24 + u64::from(event.hour) >= hour)
            .filter(|event| event.kind == EventKind::ShrimpHatched)
            .map(|event| hatched(&event.summary).unwrap_or(0))
            .fold(0u32, u32::saturating_add)
    }

    /// The engine logs no routine deaths, so infer them from the living count:
    /// what was there, plus shrimp added and hatched, minus those removed alive.
    fn record_deaths(&mut self, hour: u64, before: u32, added: u32, removed: u32, hatched: u32) {
        let count = before
            .saturating_add(added)
            .saturating_add(hatched)
            .saturating_sub(removed)
            .saturating_sub(self.view.total_shrimp_count);
        self.deaths
            .retain(|deaths| hour - deaths.hour < DEATH_CUE_HOURS);
        if count > 0 {
            self.deaths.push(Deaths { hour, count });
        }
    }
}
