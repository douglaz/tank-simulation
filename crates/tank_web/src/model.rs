use tank_core::{
    Engine, PlayerAction, SaveFile, SimError, SimEvent, SimSeed, SimulationEngine, TankSnapshot,
    MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, StartupOverrides};

use crate::history::{History, Reading};

const MAX_QUEUED_ACTIONS: usize = 64;

pub struct Tank {
    engine: Engine,
    view: TankSnapshot,
    history: History,
    remaining: u32,
    queued_actions: usize,
}

impl Tank {
    pub fn start(scenario: &str, seed: SimSeed, options: StartupOverrides) -> Result<Self, String> {
        let state =
            seeded_state_with_full_overrides(seed, scenario, options).map_err(|e| e.to_string())?;
        Ok(Self::new(Engine::from_parts(state, vec![]), 0))
    }

    fn new(engine: Engine, queued_actions: usize) -> Self {
        let view = engine.snapshot();
        let history = History::new(Reading::from(&view));
        Self {
            engine,
            view,
            history,
            remaining: 0,
            queued_actions,
        }
    }

    pub fn load(json: &str) -> Result<Self, String> {
        let save = SaveFile::from_json(json).map_err(|error| error.to_string())?;
        let queued_actions = save.queued_actions.len();
        if queued_actions > MAX_QUEUED_ACTIONS {
            return Err(format!(
                "Save contains {queued_actions} queued actions. The browser supports up to {MAX_QUEUED_ACTIONS}."
            ));
        }
        let engine = save.into_engine().map_err(|error| error.to_string())?;
        Ok(Self::new(engine, queued_actions))
    }

    pub fn save(&self) -> Result<String, SimError> {
        SaveFile::from_engine(&self.engine).to_json_pretty()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), String> {
        if self.queued_actions == MAX_QUEUED_ACTIONS {
            return Err(format!(
                "The queue is full ({MAX_QUEUED_ACTIONS} actions). Advance one hour before adding more."
            ));
        }
        self.engine
            .apply_action(action)
            .map_err(|error| error.to_string())?;
        self.queued_actions += 1;
        Ok(())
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
            if let Err(error) = self.engine.step_hours(1) {
                self.cancel();
                return Err(error);
            }
            self.queued_actions = 0;
            self.view = self.engine.snapshot();
            self.history.record(Reading::from(&self.view));
            self.remaining -= 1;
        }
        Ok(())
    }
}
