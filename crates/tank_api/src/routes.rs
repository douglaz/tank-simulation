use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

use crate::{handlers, state::AppState};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/snapshot", get(handlers::snapshot::get_snapshot))
        .route(
            "/snapshot/chemistry",
            get(handlers::snapshot::get_chemistry),
        )
        .route("/snapshot/biology", get(handlers::snapshot::get_biology))
        .route("/snapshot/hardware", get(handlers::snapshot::get_hardware))
        .route(
            "/snapshot/biofilter",
            get(handlers::snapshot::get_biofilter),
        )
        .route(
            "/snapshot/environment",
            get(handlers::snapshot::get_environment),
        )
        .route("/state", get(handlers::state::get_full_state))
        .route("/events", get(handlers::events::get_events))
        .route("/actions", post(handlers::actions::post_action))
        .route("/time/step", post(handlers::time::post_step))
        .route("/scenarios", get(handlers::scenarios::list_scenarios))
        .route("/scenarios/load", post(handlers::scenarios::load_scenario))
        .route("/source-water", get(handlers::scenarios::list_source_water))
        .route("/save", get(handlers::save::get_save))
        .route("/load", post(handlers::save::post_load))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tank_core::{Engine, SimSeed};
    use tower::ServiceExt;

    #[tokio::test]
    async fn invalid_control_requests_leave_the_tank_available() {
        let original = Engine::new(SimSeed(42));
        let state = AppState::new(original.clone(), "test".into());
        let router = build_router(state.clone());
        for (path, body) in [
            ("/actions", r#"{"Feed":{"grams":1e308}}"#),
            ("/actions", r#"{"ChangePhotoperiod":{"hours":25}}"#),
            ("/actions", r#"{"AddShrimp":{"count":4294967295}}"#),
            (
                "/actions",
                r#"{"WaterChangePercent":{"percent":100,"source_profile_id":"missing"}}"#,
            ),
            (
                "/actions",
                r#"{"ChangeAmbientTemperature":{"target_c":101}}"#,
            ),
            ("/time/step", r#"{"hours":8761}"#),
            ("/time/step", r#"{"hours":-1}"#),
            ("/scenarios/load", r#"{"scenario_id":"missing"}"#),
        ] {
            let request = Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap();
            let response = router.clone().oneshot(request).await.unwrap();
            assert!(
                response.status().is_client_error(),
                "{path} {body}: {}",
                response.status()
            );
        }
        let mut save = serde_json::to_value(tank_core::SaveFile::from_engine(&original)).unwrap();
        save["state"]["water"]["temperature_c"] = "warm".into();
        let response = router
            .oneshot(
                Request::post("/load")
                    .header("content-type", "application/json")
                    .body(Body::from(save.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY
        );
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&body).contains("state.water.temperature_c"));
        assert_eq!(*state.engine.lock().unwrap(), original);
    }
}
