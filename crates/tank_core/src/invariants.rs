use crate::types::{SimError, TankState};

/// Admits a state and keeps only the 200 most recent events.
pub fn enforce_invariants(state: &mut TankState) -> Result<(), SimError> {
    state.validate_input()?;
    if state.event_log.len() > 200 {
        let keep_from = state.event_log.len() - 200;
        state.event_log.drain(0..keep_from);
    }
    Ok(())
}
