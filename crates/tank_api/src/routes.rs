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
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
        response::Response,
    };
    use tank_core::{Engine, PlayerAction, SaveFile, SimSeed, SimulationEngine};
    use tower::ServiceExt;

    fn post(path: &str, body: impl Into<Body>) -> Request<Body> {
        Request::post(path)
            .header("content-type", "application/json")
            .body(body.into())
            .unwrap()
    }

    async fn send(router: &Router, request: Request<Body>) -> Response {
        router.clone().oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn invalid_requests_report_the_error_and_preserve_the_tank() {
        let mut original = Engine::new(SimSeed(42));
        original
            .apply_action(PlayerAction::Feed { grams: 0.02 })
            .unwrap();
        let state = AppState::new(original.clone()).unwrap();
        let router = build_router(state.clone());
        let mut cases = vec![];
        for path in ["/actions", "/time/step", "/scenarios/load", "/load"] {
            cases.extend([
                (post(path, "{?"), Some(StatusCode::BAD_REQUEST), "JSON"),
                (post(path, "null"), None, "JSON"),
                (
                    post(path, vec![b' '; MAX_SAVE_BYTES + 1]),
                    Some(StatusCode::PAYLOAD_TOO_LARGE),
                    "limit",
                ),
            ]);
        }

        for query in [
            "limit=abc",
            "limit=-1",
            "limit=9999999999999999999999999",
            "limit=1000000",
            "limt=2",
        ] {
            let path = format!("/events?{query}");
            let request = Request::get(path).body(Body::empty()).unwrap();
            cases.push((
                request,
                Some(StatusCode::BAD_REQUEST),
                query.split_once('=').unwrap().0,
            ));
        }

        #[rustfmt::skip]
        let actions = [
            ("Feed", r#"{"grams":1e308}"#, "feed"),
            ("Feed", r#"{"grams":-1}"#, "grams"),
            ("Feed", r#"{"grams":"NaN"}"#, "grams"),
            ("Feed", r#"{"grams":NaN}"#, "JSON"),
            ("Feed", r#"{"grams":Infinity}"#, "JSON"),
            ("Feed", r#"{"grams":-Infinity}"#, "JSON"),
            ("Feed", r#"{"grams":1e400}"#, "number out of range"),
            ("Feed", r#"{"grams":1,"extra":0}"#, "extra"),
            ("Missing", "{}", "Missing"),
            ("WaterChangePercent", r#"{"percent":101,"source_profile_id":"ro_like"}"#, "percent"),
            ("WaterChangePercent", r#"{"percent":100,"source_profile_id":"missing"}"#, "missing"),
            ("TrimPlants", r#"{"fraction":-1}"#, "fraction"),
            ("SiphonDetritus", r#"{"fraction":2}"#, "fraction"),
            ("CleanFilter", r#"{"intensity":2}"#, "intensity"),
            ("AddShrimp", r#"{"count":4294967295}"#, "shrimp count"),
            ("RemoveShrimp", r#"{"count":4294967295}"#, "available"),
            ("ChangePhotoperiod", r#"{"hours":25}"#, "hours"),
            ("ChangeLightIntensity", r#"{"intensity_index":2}"#, "intensity_index"),
            ("ChangeHeaterSetpoint", r#"{"setpoint_c":0}"#, "setpoint_c"),
            ("ChangeAmbientTemperature", r#"{"target_c":101}"#, "target_c"),
            ("ChangeAeration", r#"{"enabled":true,"intensity":2}"#, "intensity"),
            ("ChangeAeration", r#"{"enabled":"true","intensity":1}"#, "enabled"),
        ];
        cases.extend(actions.map(|(variant, fields, expected)| {
            (
                post("/actions", format!(r#"{{"{variant}":{fields}}}"#)),
                None,
                expected,
            )
        }));
        for hours in ["0", "-1", r#""1""#, "4294967295", "4294967296"] {
            cases.push((
                post("/time/step", format!(r#"{{"hours":{hours}}}"#)),
                None,
                "hours",
            ));
        }
        #[rustfmt::skip]
        let scenario_loads = [
            (r#"{"scenario_id":"missing"}"#, "missing"),
            (r#"{"scenario_id":2}"#, "scenario_id"),
            (r#"{"scenario_id":"nano_cycle","seed":18446744073709551616}"#, "seed"),
        ];
        cases.extend(
            scenario_loads.map(|(body, expected)| (post("/scenarios/load", body), None, expected)),
        );

        let mut save = serde_json::to_value(SaveFile::from_engine(&original)).unwrap();
        save["state"]["water"]["temperature_c"] = "warm".into();
        cases.push((
            post("/load", save.to_string()),
            Some(StatusCode::UNPROCESSABLE_ENTITY),
            "state.water.temperature_c",
        ));
        for (request, status, expected) in cases {
            let path = request.uri().clone();
            let response = send(&router, request).await;
            let actual = response.status();
            assert!(
                actual.is_client_error() && status.is_none_or(|expected| expected == actual),
                "{path}: {actual}"
            );
            let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
            assert!(
                String::from_utf8_lossy(&bytes).contains(expected),
                "{path}: {bytes:?}"
            );
            assert_eq!(*state.lock().engine(), original);
        }
    }

    #[tokio::test]
    async fn largest_api_save_reloads_and_rejects_further_growth() {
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
        let response = send(&router, post("/load", serde_json::to_vec(&save).unwrap())).await;
        assert_eq!(response.status(), StatusCode::OK);
        let action_request = || post("/actions", serde_json::to_vec(&action).unwrap());
        assert_eq!(
            send(&router, action_request()).await.status(),
            StatusCode::OK
        );
        let before = state.lock().engine().clone();
        assert_eq!(
            send(&router, action_request()).await.status(),
            StatusCode::BAD_REQUEST
        );
        let step = post("/time/step", r#"{"hours":1}"#);
        assert_eq!(send(&router, step).await.status(), StatusCode::BAD_REQUEST);
        assert_eq!(*state.lock().engine(), before);

        let response = send(&router, Request::get("/save").body(Body::empty()).unwrap()).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), MAX_SAVE_BYTES)
            .await
            .unwrap();
        assert_eq!(body.len(), MAX_SAVE_BYTES);
        assert_eq!(
            send(&router, post("/load", body)).await.status(),
            StatusCode::OK
        );
        assert_eq!(*state.lock().engine(), before);
    }
}
