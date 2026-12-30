use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};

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
        .route(
            "/scenarios/suitability",
            post(handlers::scenarios::suitability),
        )
        .route("/shrimp", get(handlers::scenarios::list_shrimp))
        .route("/source-water", get(handlers::scenarios::list_source_water))
        .route("/save", get(handlers::save::get_save))
        .route("/load", post(handlers::save::post_load))
        .layer(DefaultBodyLimit::max(MAX_SAVE_BYTES))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Request, StatusCode},
    };
    use serde_json::{json, Value};
    use tank_core::{Engine, SimError, SimSeed, SimulationEngine};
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
    async fn a_page_of_another_origin_gets_no_permission() {
        let router = build_router(AppState::new(Engine::new(SimSeed(42))).unwrap());
        // Reading a tank, and the question of a browser before it sends JSON to change one.
        for (method, path) in [("GET", "/save"), ("OPTIONS", "/load")] {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header("Origin", "https://example.com")
                .header("Access-Control-Request-Method", "POST")
                .header("Access-Control-Request-Headers", "content-type")
                .body(Body::empty());
            let response = router.clone().oneshot(request.unwrap()).await.unwrap();
            let allowed = |name: &header::HeaderName| name.as_str().starts_with("access-control-");
            assert!(!response.headers().keys().any(allowed), "{method} {path}");
        }
    }

    #[tokio::test]
    async fn shrimp_catalog_suitability_and_species_selection_share_presets() {
        let router = build_router(AppState::new(Engine::new(SimSeed(42))).unwrap());
        let catalog = request(&router, "/shrimp", None, StatusCode::OK).await;
        let rows = catalog.as_array().unwrap();
        assert_eq!(rows.len(), tank_data::shrimp_ids().len());
        assert!(rows.iter().any(
            |row| row["id"] == "caridina_multidentata" && row["saltwater_development"] == true
        ));

        let setup = json!({
            "scenario_id": "sulawesi_tank", "shrimp_profile_id": "caridina_logemanni", "seed": 42
        });
        let advice = request(
            &router,
            "/scenarios/suitability",
            Some(setup.clone()),
            StatusCode::OK,
        )
        .await;
        assert_eq!(advice["suitable"], false);
        assert!(advice["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| { reason.as_str().unwrap().contains("that suits Bee shrimp") }));
        request(&router, "/scenarios/load", Some(setup), StatusCode::OK).await;
        let biology = request(&router, "/snapshot/biology", None, StatusCode::OK).await;
        assert_eq!(biology["shrimp_species_name"], "Bee shrimp");
    }

    #[tokio::test]
    async fn save_load_replays_after_removing_berried_shrimp() {
        let mut state = tank_scenarios::seeded_state(SimSeed(708), "medium_planted").unwrap();
        state.animal.adult.count = 2;
        state.animal.berried_females_count = 2;
        state.animal.egg_cohorts = vec![tank_core::EggCohort {
            count: 2,
            progress_days: 4.5,
            eggs: 25,
            ripened_c: None,
        }];
        state.animal.sync_egg_progress_from_cohorts();
        let engine = Engine::from_parts(state, vec![]);
        let router = build_router(AppState::new(engine).unwrap());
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
    async fn a_long_step_or_a_fault_keeps_nobody_from_the_tank() {
        let app = AppState::new(Engine::new(SimSeed(717))).unwrap();
        let router = build_router(app.clone());
        let before = request(&router, "/snapshot", None, StatusCode::OK).await;
        let (run, runs) = tokio::sync::oneshot::channel();
        let (end, ends) = std::sync::mpsc::channel();
        let steps = app.change(move |tank| {
            tank.step_hours(2)?;
            run.send(()).unwrap();
            ends.recv().unwrap();
            Ok(())
        });
        let feed = Some(json!({"Feed": {"grams": 0.1}}));
        let feeds = request(&router, "/actions", feed, StatusCode::OK);
        let reads = async {
            runs.await.unwrap();
            // Whoever reads gets the tank from before, at once. The feed waits for the step.
            let read = request(&router, "/snapshot", None, StatusCode::OK).await;
            assert_eq!((read, app.lock().engine().queued_len()), (before, 0));
            end.send(()).unwrap();
        };
        let (steps, _, ()) = tokio::join!(steps, feeds, reads);
        assert!(steps.is_ok());
        assert_eq!(app.lock().engine().snapshot().hour, 2);
        assert_eq!(app.lock().engine().queued_len(), 1);

        let fault = app.change(|_| -> Result<(), _> { panic!("in a change") });
        assert_eq!(
            fault.await.unwrap_err().status,
            StatusCode::INTERNAL_SERVER_ERROR
        );
        let locked = app.clone();
        let fault = std::thread::spawn(move || {
            let _tank = locked.lock();
            panic!("in a reader");
        });
        fault.join().unwrap_err();
        let step = Some(json!({"hours": 1}));
        let after = request(&router, "/time/step", step, StatusCode::OK).await;
        assert_eq!(after["hour"], 3);
    }

    #[tokio::test]
    async fn rejected_load_preserves_state_and_queued_actions() {
        let router = build_router(AppState::new(Engine::new(SimSeed(705))).unwrap());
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
        let router = build_router(AppState::new(Engine::new(SimSeed(709))).unwrap());
        let checkpoint = request(&router, "/save", None, StatusCode::OK).await;
        let feed = json!({"Feed":{"grams":f64::MAX}});
        let mut invalid_save = checkpoint.clone();
        invalid_save["queued_actions"] = json!([feed]);
        for (route, payload) in [("/actions", feed), ("/load", invalid_save)] {
            let error = request(&router, route, Some(payload), StatusCode::BAD_REQUEST).await;
            assert!(error["error"].as_str().unwrap().contains("100 g"));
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
    async fn seeded_http_save_load_replays_across_midnight() {
        let state = tank_scenarios::seeded_state(SimSeed(707), "medium_planted").unwrap();
        let app = AppState::new(Engine::from_parts(state, vec![])).unwrap();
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
        assert_eq!(
            checkpoint["schema_version"],
            tank_core::save::SCHEMA_VERSION
        );
        assert!(checkpoint.get("budget_ledger").is_none());
        assert_eq!(checkpoint["queued_actions"].as_array().unwrap().len(), 1);
        let expected = step(49).await;
        let continued = save().await;
        request(&router, "/load", Some(checkpoint.clone()), StatusCode::OK).await;
        assert_eq!(save().await.to_string(), checkpoint.to_string());
        assert_eq!(step(49).await.to_string(), expected.to_string());
        assert_eq!(save().await.to_string(), continued.to_string());
        assert!(app.lock().engine().budget_ledger().is_none());
    }

    #[tokio::test]
    async fn json_routes_check_the_entire_body() {
        let router = build_router(AppState::new(Engine::new(SimSeed(715))).unwrap());
        let saved = request(&router, "/save", None, StatusCode::OK).await;
        for (path, valid) in [
            ("/time/step", json!({"hours": 1})),
            ("/actions", json!({"Feed": {"grams": 0.01}})),
            ("/scenarios/load", json!({"scenario_id": "medium_planted"})),
            ("/load", saved.clone()),
        ] {
            let send = |body: String| {
                router.clone().oneshot(
                    Request::post(path)
                        .header("Content-Type", "application/json")
                        .body(Body::from(body))
                        .unwrap(),
                )
            };
            for trailing in [" null", " garbage"] {
                assert_eq!(
                    send(format!("{valid}{trailing}")).await.unwrap().status(),
                    StatusCode::BAD_REQUEST,
                    "{path}"
                );
            }
            if path != "/load" {
                assert_eq!(
                    send("null".into()).await.unwrap().status(),
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "{path}"
                );
            }
            assert_eq!(
                request(&router, "/save", None, StatusCode::OK).await,
                saved,
                "{path}"
            );
        }
        let response = router
            .oneshot(
                Request::post("/time/step")
                    .header("Content-Type", "application/json")
                    .body(Body::from("{\"hours\":1} \n"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn load_input_errors_are_client_errors_and_keep_the_tank() {
        let router = build_router(AppState::new(Engine::new(SimSeed(715))).unwrap());
        let saved = request(&router, "/save", None, StatusCode::OK).await;
        for (key, value, diagnostic) in [
            (
                "/state/animal/egg_cohorts",
                json!([{"count":1,"progress_days":1.0,"eggs":25}]),
                "egg_cohort_count_total",
            ),
            ("/schema_version", json!(1), "too old"),
            ("/schema_version", json!(u64::MAX), "newer"),
            (
                "/state/process_params",
                json!(null),
                "/state/process_params",
            ),
            (
                "/state/water/temperature_c",
                json!("hot"),
                "state.water.temperature_c",
            ),
            ("/state/environment/hour_of_day", json!(24), "hour_of_day"),
            (
                "/queued_actions",
                json!([{"Feed":{"grams":101.0}}]),
                "100 g",
            ),
        ] {
            let mut invalid = saved.clone();
            *invalid.pointer_mut(key).unwrap() = value;
            let response = request(&router, "/load", Some(invalid), StatusCode::BAD_REQUEST).await;
            assert!(
                response["error"].as_str().unwrap().contains(diagnostic),
                "{response}"
            );
            assert_eq!(request(&router, "/save", None, StatusCode::OK).await, saved);
        }
    }

    #[tokio::test]
    async fn out_of_range_json_numbers_are_bad_requests() {
        let router = build_router(AppState::new(Engine::new(SimSeed(715))).unwrap());
        let saved = request(&router, "/save", None, StatusCode::OK).await;
        let mut invalid = saved.clone();
        invalid["state"]["water"]["temperature_c"] = json!("out-of-range number");
        let invalid = invalid
            .to_string()
            .replace("\"out-of-range number\"", "1e400");
        for (path, body) in [
            ("/load", invalid.as_str()),
            ("/time/step", r#"{"hours":1e400}"#),
            ("/actions", r#"{"Feed":{"grams":1e400}}"#),
            ("/scenarios/load", r#"{"scenario_id":1e400}"#),
        ] {
            let response = router
                .clone()
                .oneshot(
                    Request::post(path)
                        .header("Content-Type", "application/json")
                        .body(Body::from(body.to_owned()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        }
        assert_eq!(request(&router, "/save", None, StatusCode::OK).await, saved);
    }

    #[tokio::test]
    async fn invalid_http_inputs_preserve_the_save() {
        let router = build_router(AppState::new(Engine::new(SimSeed(715))).unwrap());
        let saved = request(&router, "/save", None, StatusCode::OK).await;
        for payload in [json!({"hours":0}), json!({"hours":8761})] {
            assert!(request(
                &router,
                "/time/step",
                Some(payload),
                StatusCode::BAD_REQUEST
            )
            .await["error"]
                .as_str()
                .unwrap()
                .contains("hours"));
        }
        for body in [r#"{"hours":-1}"#, r#"{"hours":4294967296}"#] {
            let response = router
                .clone()
                .oneshot(
                    Request::post("/time/step")
                        .header("Content-Type", "application/json")
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{body}"
            );
        }
        for query in ["limit=-1", "limit=201", "limit=all", "other=1"] {
            assert!(request(
                &router,
                &format!("/events?{query}"),
                None,
                StatusCode::BAD_REQUEST
            )
            .await["error"]
                .as_str()
                .unwrap()
                .contains("limit"));
        }
        let mut invalid = saved.clone();
        invalid["state"]["hardware"]["light"]["photoperiod_hours"] = json!(25.0);
        let result = request(&router, "/load", Some(invalid), StatusCode::BAD_REQUEST).await;
        assert!(result["error"]
            .as_str()
            .unwrap()
            .contains("photoperiod_hours"));
        assert_eq!(request(&router, "/save", None, StatusCode::OK).await, saved);
    }

    #[tokio::test]
    async fn near_limit_save_remains_reloadable_after_rejected_growth() {
        let router = build_router(AppState::new(Engine::new(SimSeed(716))).unwrap());
        let mut save = request(&router, "/save", None, StatusCode::OK).await;
        save["state"]["meta"]["notes"] = json!("");
        save["queued_actions"] = json!([{"Feed":{"grams":1.0}}]);
        let padding = MAX_SAVE_BYTES - save.to_string().len();
        save["state"]["meta"]["notes"] = json!("x".repeat(padding));
        assert_eq!(save.to_string().len(), MAX_SAVE_BYTES);
        request(&router, "/load", Some(save), StatusCode::OK).await;

        let read = || request(&router, "/save", None, StatusCode::OK);
        let saved = read().await;
        assert_eq!(saved.to_string().len(), MAX_SAVE_BYTES);
        request(
            &router,
            "/actions",
            Some(json!({"Feed":{"grams":1.0}})),
            StatusCode::BAD_REQUEST,
        )
        .await;
        let result = request(
            &router,
            "/time/step",
            Some(json!({"hours":1})),
            StatusCode::BAD_REQUEST,
        )
        .await;
        assert!(result["error"].as_str().unwrap().contains("load limit"));
        assert_eq!(read().await, saved);
        request(&router, "/load", Some(saved.clone()), StatusCode::OK).await;

        let mut recovered = saved;
        recovered["state"]["meta"]["notes"] = Value::Null;
        request(&router, "/load", Some(recovered), StatusCode::OK).await;
        request(
            &router,
            "/time/step",
            Some(json!({"hours":1})),
            StatusCode::OK,
        )
        .await;
        let continued = read().await;
        assert_eq!(continued["state"]["environment"]["hour_of_day"], 1);
        request(&router, "/load", Some(continued), StatusCode::OK).await;
    }
}
