use axum::{
    extract::{rejection::QueryRejection, Query, State},
    Json,
};
use serde::Deserialize;
use tank_core::{invariants::MAX_EVENT_LOG_ENTRIES, SimEvent, SimulationEngine};

use crate::{error::ApiError, state::AppState};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsQuery {
    pub limit: Option<usize>,
}

pub async fn get_events(
    State(state): State<AppState>,
    query: Result<Query<EventsQuery>, QueryRejection>,
) -> Result<Json<Vec<SimEvent>>, ApiError> {
    let Query(query) = query.map_err(|error| {
        ApiError::bad_request(format!(
            "invalid events query, expected optional integer limit: {}",
            error.body_text()
        ))
    })?;
    let limit = query.limit.unwrap_or(20);
    if limit > MAX_EVENT_LOG_ENTRIES {
        return Err(ApiError::bad_request(format!(
            "limit must be at most {MAX_EVENT_LOG_ENTRIES}, got {limit}"
        )));
    }
    let tank = state.lock();
    let engine = tank.engine();
    let log = &engine.full_state().event_log;
    let skip = log.len().saturating_sub(limit);
    let events: Vec<_> = log.iter().skip(skip).cloned().collect();
    Ok(Json(events))
}
