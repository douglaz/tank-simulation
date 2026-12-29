use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tank_core::{Engine, PlayerAction, SaveFile, SimError, SimulationEngine};

use crate::error::ApiError;

pub const MAX_SAVE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone)]
pub struct AppState {
    tank: Arc<Mutex<Tank>>,
    /// Held by the request that changes the tank. The others that would change it wait in line.
    turn: Arc<tokio::sync::Mutex<()>>,
}

impl AppState {
    pub fn new(engine: Engine) -> Result<Self, ApiError> {
        Ok(Self {
            tank: Arc::new(Mutex::new(Tank::new(engine)?)),
            turn: Arc::default(),
        })
    }

    /// The tank as the last change left it. Take it for a moment only: a long change runs on a copy.
    pub fn lock(&self) -> MutexGuard<'_, Tank> {
        // Changes are put in whole, so what a panic leaves behind is a tank like any other.
        self.tank.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Run `work` on a copy of the tank, on a thread that answers nobody else, and keep the copy if it succeeds.
    /// Until then readers see the tank as it was.
    pub async fn change<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Tank) -> Result<T, ApiError> + Send + 'static,
    ) -> Result<T, ApiError> {
        let turn = self.turn.clone().lock_owned().await;
        let state = self.clone();
        tokio::task::spawn_blocking(move || {
            let _turn = turn;
            let mut tank = state.lock().clone();
            let answer = work(&mut tank)?;
            *state.lock() = tank;
            Ok(answer)
        })
        .await
        .unwrap_or_else(|_| Err(ApiError::failed()))
    }
}

#[derive(Clone)]
pub struct Tank {
    engine: Engine,
    save_bytes: usize,
    has_pending_actions: bool,
}

impl Tank {
    pub fn new(engine: Engine) -> Result<Self, ApiError> {
        let save = SaveFile::from_engine(&engine)?;
        let save_bytes = check_save_size(encode(&save)?.len())?;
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
        encode(&SaveFile::from_engine(&self.engine)?)
    }

    pub fn apply_action(&mut self, action: PlayerAction) -> Result<(), ApiError> {
        action.validate()?;
        // A compact JSON array grows by the new item and its optional comma.
        let save_bytes = check_save_size(
            self.save_bytes + encode(&action)?.len() + usize::from(self.has_pending_actions),
        )?;
        self.engine.apply_action(action)?;
        self.save_bytes = save_bytes;
        self.has_pending_actions = true;
        Ok(())
    }

    pub fn step_hours(&mut self, hours: u32) -> Result<(), ApiError> {
        self.save_bytes = self.engine.step_hours_checked(hours, |engine| {
            check_save_size(encode(&SaveFile::from_engine(engine)?)?.len())
        })?;
        self.has_pending_actions = false;
        Ok(())
    }
}

fn encode(value: &impl serde::Serialize) -> Result<Vec<u8>, ApiError> {
    serde_json::to_vec(value).map_err(|error| SimError::Serialization(error.to_string()).into())
}

fn check_save_size(bytes: usize) -> Result<usize, ApiError> {
    if bytes > MAX_SAVE_BYTES {
        return Err(ApiError::bad_request(format!(
            "save would exceed the {MAX_SAVE_BYTES}-byte load limit"
        )));
    }
    Ok(bytes)
}
