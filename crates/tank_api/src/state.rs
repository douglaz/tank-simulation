use std::sync::{Arc, Mutex, MutexGuard};

use tank_core::{Engine, PlayerAction, SaveFile, SimError, SimulationEngine};

use crate::error::ApiError;

pub const MAX_SAVE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone)]
pub struct AppState(Arc<Mutex<Tank>>);

impl AppState {
    pub fn new(engine: Engine) -> Result<Self, ApiError> {
        Ok(Self(Arc::new(Mutex::new(Tank::new(engine)?))))
    }

    pub fn lock(&self) -> MutexGuard<'_, Tank> {
        self.0.lock().unwrap()
    }
}

pub struct Tank {
    engine: Engine,
    save_bytes: usize,
    has_pending_actions: bool,
}

impl Tank {
    pub fn new(engine: Engine) -> Result<Self, ApiError> {
        let save = SaveFile::from_engine(&engine);
        let save_bytes = encode(&save)?.len();
        check_save_size(save_bytes)?;
        Ok(Self {
            engine,
            save_bytes,
            has_pending_actions: !save.queued_actions.is_empty(),
        })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn save_json(&self) -> Result<Vec<u8>, ApiError> {
        encode(&SaveFile::from_engine(&self.engine))
    }

    pub fn apply_action(&mut self, action: PlayerAction) -> Result<(), ApiError> {
        // The compact JSON grows by exactly this item and, for a nonempty queue, its comma.
        let save_bytes =
            self.save_bytes + encode(&action)?.len() + usize::from(self.has_pending_actions);
        check_save_size(save_bytes)?;
        self.engine.apply_action(action)?;
        self.save_bytes = save_bytes;
        self.has_pending_actions = true;
        Ok(())
    }

    pub fn step_hours(&mut self, hours: u32) -> Result<(), ApiError> {
        // Events and the other saved fields can grow during a step.
        let mut candidate = self.engine.clone();
        candidate.step_hours(hours)?;
        *self = Self::new(candidate)?;
        Ok(())
    }
}

fn encode(value: &impl serde::Serialize) -> Result<Vec<u8>, ApiError> {
    serde_json::to_vec(value).map_err(|error| SimError::Serialization(error.to_string()).into())
}

fn check_save_size(bytes: usize) -> Result<(), ApiError> {
    if bytes > MAX_SAVE_BYTES {
        return Err(ApiError::bad_request(format!(
            "save would exceed the {MAX_SAVE_BYTES}-byte load limit"
        )));
    }
    Ok(())
}
