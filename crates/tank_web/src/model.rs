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

    pub fn load(json: &str) -> Result<Self, SimError> {
        SaveFile::from_json(json)?.into_engine().map(Self::new)
    }

    pub fn save(&self) -> Result<String, SimError> {
        SaveFile::from_engine(&self.engine).to_json_pretty()
    }

    pub fn queue(&mut self, action: PlayerAction) -> Result<(), SimError> {
        self.engine.apply_action(action)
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

    pub fn schedule(&mut self, hours: u32) -> Result<(), SimError> {
        let available = (MAX_SIMULATION_DAY - self.view.day) * 24 + u32::from(23 - self.view.hour);
        if hours > available {
            return Err(SimError::ClockExhausted);
        }
        self.remaining = hours;
        Ok(())
    }

    /// Each committed hour is an engine boundary. Check the caller's frame
    /// budget before starting the next one.
    pub fn advance_slice(&mut self, mut has_time: impl FnMut() -> bool) -> Result<(), SimError> {
        while self.remaining > 0 && has_time() {
            if let Err(error) = self.engine.step_hours(1) {
                self.cancel();
                return Err(error);
            }
            self.view = self.engine.snapshot();
            self.history.record(Reading::from(&self.view));
            self.remaining -= 1;
        }
        Ok(())
    }
}
