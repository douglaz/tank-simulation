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
    async fn save_load_replays_after_removing_berried_shrimp() {
        let mut state = tank_scenarios::seeded_state(SimSeed(708), "medium_planted").unwrap();
        state.animal.adult.count = 2;
        state.animal.berried_females_count = 2;
        state.animal.egg_cohorts = vec![tank_core::EggCohort {
            count: 2,
            progress_days: 4.5,
        }];
        state.animal.sync_egg_progress_from_cohorts();
        let engine = Engine::from_parts(state, vec![]);
        let router = build_router(AppState::new(engine, "medium_planted".into()));
        request(
            &router,
            "/actions",
            Some(json!({"RemoveShrimp":{"count":2}})),
            StatusCode::OK,
        )
        .await;
        let step = || {
            request(
                &router,
                "/time/step",
                Some(json!({"hours":1})),
                StatusCode::OK,
            )
        };
        step().await;
        let checkpoint = request(&router, "/save", None, StatusCode::OK).await;
        assert_eq!(checkpoint["state"]["animal"]["egg_cohorts"], json!([]));
        let expected = step().await;
        request(&router, "/load", Some(checkpoint.clone()), StatusCode::OK).await;
        let loaded = request(&router, "/save", None, StatusCode::OK).await;
        assert_eq!(
            checkpoint["state"]["animal"]["egg_progress_days"],
            loaded["state"]["animal"]["egg_progress_days"]
        );
        assert_eq!(loaded.to_string(), checkpoint.to_string());
        assert_eq!(step().await.to_string(), expected.to_string());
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

    #[tokio::test]
    async fn feed_with_unrepresentable_mass_is_rejected_before_queueing() {
        let router = build_router(AppState::new(Engine::new(SimSeed(709)), String::new()));
        let checkpoint = request(&router, "/save", None, StatusCode::OK).await;
        let feed = json!({"Feed":{"grams":f64::MAX}});
        let mut invalid_save = checkpoint.clone();
        invalid_save["queued_actions"] = json!([feed]);
        for (route, payload) in [("/actions", feed), ("/load", invalid_save)] {
            let error = request(&router, route, Some(payload), StatusCode::BAD_REQUEST).await;
            assert!(error["error"].as_str().unwrap().contains("feed_mass_mg"));
        }
        assert_eq!(
            request(&router, "/save", None, StatusCode::OK).await,
            checkpoint
        );
        request(
            &router,
            "/time/step",
            Some(json!({"hours":1})),
            StatusCode::OK,
        )
        .await;
    }

    #[tokio::test]
    async fn budget_error_leaves_the_failed_hour_unapplied() {
        let mut state = tank_scenarios::seeded_state(SimSeed(710), "medium_planted").unwrap();
        // Exercise a real budget failure by making mineralization active
        // while decomposer biomass is too small to apportion its growth.
        state.process_params.decomposer_vmax_per_hour = 1e24;
        for biomass in state.microbe.decomposer_by_habitat.values_mut() {
            *biomass = 1e-15;
        }
        state.microbe.sync_decomposer_total();
        state.water.dissolved_oxygen_mg_total = 1e-5;
        state.water.dissolved_organic_carbon_mg_c_total = 100.0;
        state.water.dissolved_organic_nitrogen_mg_n_total = 10.0;
        let mut engine =
            Engine::from_parts(state, vec![tank_core::PlayerAction::Feed { grams: 0.1 }]);
        engine.enable_budget_tracking();
        let router = build_router(AppState::new(engine, "medium_planted".into()));
        let original = request(&router, "/save", None, StatusCode::OK).await;
        let error = request(
            &router,
            "/time/step",
            Some(json!({"hours":1})),
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .await;
        assert!(error["error"]
            .as_str()
            .unwrap()
            .contains("unexplained nitrogen drift"));
        let after = request(&router, "/save", None, StatusCode::OK).await;
        assert_eq!(
            after["state"]["environment"],
            original["state"]["environment"]
        );
        assert_eq!(after, original);
    }

    #[tokio::test]
    async fn seeded_http_save_load_replays_across_midnight() {
        let state = tank_scenarios::seeded_state(SimSeed(707), "medium_planted").unwrap();
        let app = AppState::new(Engine::from_parts(state, vec![]), "medium_planted".into());
        let router = build_router(app.clone());
        let step = |hours| {
            request(
                &router,
                "/time/step",
                Some(json!({"hours":hours})),
                StatusCode::OK,
            )
        };
        let save = || request(&router, "/save", None, StatusCode::OK);
        step(23).await;
        request(
            &router,
            "/actions",
            Some(json!({"Feed":{"grams":0.37}})),
            StatusCode::OK,
        )
        .await;
        let checkpoint = save().await;
        assert_eq!(checkpoint["schema_version"], 15);
        assert!(checkpoint.get("budget_ledger").is_none());
        assert_eq!(checkpoint["queued_actions"].as_array().unwrap().len(), 1);
        let expected = step(49).await;
        let continued = save().await;
        request(&router, "/load", Some(checkpoint.clone()), StatusCode::OK).await;
        assert_eq!(save().await.to_string(), checkpoint.to_string());
        assert_eq!(step(49).await.to_string(), expected.to_string());
        assert_eq!(save().await.to_string(), continued.to_string());
        if cfg!(debug_assertions) {
            assert_eq!(
                app.engine
                    .lock()
                    .unwrap()
                    .budget_ledger()
                    .unwrap()
                    .ticks
                    .len(),
                49
            );
        }
    }
}
