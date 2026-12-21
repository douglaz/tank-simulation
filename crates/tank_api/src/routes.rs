use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

use crate::{
    handlers,
    state::{AppState, MAX_SAVE_BYTES},
};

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
        .layer(DefaultBodyLimit::max(MAX_SAVE_BYTES))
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
        let state = AppState::new(original.clone()).unwrap();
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
        assert_eq!(*state.lock().engine(), original);
    }
    #[tokio::test]
    async fn largest_api_save_reloads_and_rejects_further_growth() {
        use axum::{body::to_bytes, http::StatusCode};
        use tank_core::{PlayerAction, SaveFile};

        let original = Engine::new(SimSeed(42));
        let state = AppState::new(original.clone()).unwrap();
        let router = build_router(state.clone());
        let mut save = SaveFile::from_engine(&original);
        let action = PlayerAction::Feed { grams: 1.0 };
        save.state.meta.notes = Some(String::new());
        save.queued_actions.push(action.clone());
        let padding = MAX_SAVE_BYTES - serde_json::to_vec(&save).unwrap().len();
        save.state.meta.notes = Some("x".repeat(padding));
        save.queued_actions.clear();
        let post = |path, body| {
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap()
        };
        let response = router
            .clone()
            .oneshot(post("/load", serde_json::to_vec(&save).unwrap()))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let action_request = || post("/actions", serde_json::to_vec(&action).unwrap());
        assert_eq!(
            router
                .clone()
                .oneshot(action_request())
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        let before = state.lock().engine().clone();
        assert_eq!(
            router
                .clone()
                .oneshot(action_request())
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        let step = post("/time/step", br#"{"hours":1}"#.to_vec());
        assert_eq!(
            router.clone().oneshot(step).await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(*state.lock().engine(), before);

        let response = router
            .clone()
            .oneshot(Request::get("/save").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), MAX_SAVE_BYTES)
            .await
            .unwrap();
        assert_eq!(body.len(), MAX_SAVE_BYTES);
        assert_eq!(
            router
                .oneshot(post("/load", body.to_vec()))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(*state.lock().engine(), before);
    }
}
