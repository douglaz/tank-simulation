use crate::types::{SimError, TankState};

pub const MAX_EVENT_LOG_ENTRIES: usize = 200;

/// Admits a state and keeps only the 200 most recent events.
pub fn enforce_invariants(state: &mut TankState) -> Result<(), SimError> {
    state.validate_input()?;
    if state.event_log.len() > MAX_EVENT_LOG_ENTRIES {
        let keep_from = state.event_log.len() - MAX_EVENT_LOG_ENTRIES;
        state.event_log.drain(0..keep_from);
    }
    Ok(())
}
