use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use tank_core::{Engine, SaveFile, SimulationEngine, TankSnapshot};

use crate::{error::ApiError, state::AppState};

pub async fn get_save(State(state): State<AppState>) -> Json<SaveFile> {
    let engine = state.engine.lock().unwrap();
    Json(SaveFile::from_engine(&engine))
}

#[derive(Serialize)]
pub struct LoadResponse {
    pub status: &'static str,
    pub snapshot: TankSnapshot,
}

pub async fn post_load(
    State(state): State<AppState>,
    Json(save): Json<SaveFile>,
) -> Result<impl IntoResponse, ApiError> {
    let engine: Engine = save
        .into_engine()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let snapshot: TankSnapshot = engine.snapshot();
    *state.engine.lock().unwrap() = engine;

    Ok((
        StatusCode::OK,
        Json(LoadResponse {
            status: "loaded",
            snapshot,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{PlayerAction, SimSeed, SourceWaterProfile};

    #[tokio::test]
    async fn invalid_saved_state_returns_bad_request_and_keeps_active_tank() {
        let original = Engine::new(SimSeed(42));
        let mut invalid = SaveFile::from_engine(&original);
        invalid.state.water.calcium_mg_total = -1.0;
        let app = AppState::new(original.clone(), "test".into());
        let result = post_load(State(app.clone()), Json(invalid)).await;
        assert_eq!(result.err().unwrap().status, StatusCode::BAD_REQUEST);
        assert_eq!(*app.engine.lock().unwrap(), original);
    }

    #[tokio::test]
    async fn overflowing_thermal_geometry_cannot_replace_active_tank() {
        let original = Engine::new(SimSeed(42));
        let mut save = SaveFile::from_engine(&original);
        let geometry = &mut save.state.geometry;
        geometry.length_cm = 1e154;
        geometry.width_cm = 1e154;
        geometry.height_cm = 1.0;
        geometry.fill_height_cm = 1.0;
        assert!(geometry.surface_area_cm2().is_finite());
        assert!(geometry.wall_area_cm2().is_finite());
        assert!(geometry.water_volume_l().is_finite());
        assert!(!(geometry.water_volume_l() * 4186.0).is_finite());
        assert!(!(geometry.surface_area_cm2() / 10_000.0 * 10.0 * 3600.0).is_finite());

        let app = AppState::new(original.clone(), "test".into());
        let result = post_load(State(app.clone()), Json(save)).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        assert_eq!(*app.engine.lock().unwrap(), original);
    }

    #[tokio::test]
    async fn overflowing_water_change_cannot_replace_active_tank() {
        let mut original = Engine::new(SimSeed(42));
        original
            .apply_action(PlayerAction::Feed { grams: 0.1 })
            .unwrap();
        let mut save = SaveFile::from_engine(&original);
        let geometry = &mut save.state.geometry;
        geometry.length_cm = 1e102;
        geometry.width_cm = 1e102;
        geometry.height_cm = 3e103;
        geometry.fill_height_cm = 3e103;
        let mut water = SourceWaterProfile::zero();
        water.calcium_mg_per_l = 10_000.0;
        water.validate("custom").unwrap();
        assert!((geometry.water_volume_l() * 4186.0).is_finite());
        assert!(!(geometry.water_volume_l() * water.calcium_mg_per_l).is_finite());
        save.state
            .source_water_catalog
            .insert("custom".into(), water);

        let app = AppState::new(original.clone(), "test".into());
        let result = post_load(State(app.clone()), Json(save.clone())).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        save.queued_actions.push(PlayerAction::WaterChangePercent {
            percent: 100.0,
            source_profile_id: "custom".into(),
        });
        let result = post_load(State(app.clone()), Json(save)).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        assert_eq!(*app.engine.lock().unwrap(), original);
    }
}
