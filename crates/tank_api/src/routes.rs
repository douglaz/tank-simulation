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
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
    };
    use serde_json::{json, Value};
    use tank_core::{Engine, SimError, SimSeed};
    use tower::ServiceExt;

    async fn request(
        router: &Router,
        path: &str,
        payload: Option<Value>,
        status: StatusCode,
    ) -> Value {
        let req = if let Some(body) = payload {
            Request::post(path)
                .header("Content-Type", "application/json")
                .body(Body::from(body.to_string()))
        } else {
            Request::get(path).body(Body::empty())
        };
        let response = router.clone().oneshot(req.unwrap()).await.unwrap();
        assert_eq!(response.status(), status);
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
    }

    #[tokio::test]
    async fn rejected_load_preserves_state_and_queued_actions() {
        let router = build_router(AppState::new(Engine::new(SimSeed(705)), String::new()));
        request(
            &router,
            "/actions",
            Some(json!({"Feed":{"grams":0.15}})),
            StatusCode::OK,
        )
        .await;
        let original = request(&router, "/save", None, StatusCode::OK).await;
        for path in [
            "/state/water/phosphate_mg_p_total",
            "/state/detritus/fine_detritus/n_mg",
            "/queued_actions/0/Feed/grams",
        ] {
            let mut invalid = original.clone();
            *invalid.pointer_mut(path).unwrap() = json!(-1.0);
            let body = request(&router, "/load", Some(invalid), StatusCode::BAD_REQUEST).await;
            assert!(body["error"].is_string());
            assert_eq!(
                request(&router, "/save", None, StatusCode::OK).await,
                original
            );
        }
        assert_eq!(
            crate::error::ApiError::from(SimError::BudgetImbalance {
                element: "oxygen",
                delta_mg: 0.1,
                tick_index: 1,
                day: 0,
                hour: 1
            })
            .status,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
