use tank_core::{
    Engine, PlayerAction, SaveFile, SimError, SimEvent, SimSeed, SimulationEngine, TankSnapshot,
    MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, StartupOverrides};

use crate::history::{History, Reading};

pub struct Tank {
    engine: Engine,
    view: TankSnapshot,
    history: History,
    remaining: u32,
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
        Self::new(self.engine.clone())
    }

    fn new(engine: Engine) -> Self {
        let view = engine.snapshot();
        let history = History::new(Reading::from(&view));
        Self {
            engine,
            view,
            history,
            remaining: 0,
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

    /// Queue `actions` in order, or none of them: on a rejection the queue is
    /// left as it was and the rejected action's index is returned with the error.
    pub fn queue_all(&mut self, actions: &[PlayerAction]) -> Result<(), (usize, String)> {
        let before = self.engine.clone();
        for (index, action) in actions.iter().enumerate() {
            if let Err(error) = self.engine.apply_action(action.clone()) {
                self.engine = before;
                return Err((index, error.to_string()));
            }
        }
        Ok(())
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
        self.engine.step_hours(1)?;
        self.view = self.engine.snapshot();
        self.history.record(Reading::from(&self.view));
        Ok(())
    }
}
