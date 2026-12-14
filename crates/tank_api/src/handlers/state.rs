use axum::{extract::State, Json};
use serde_json::{json, Value};
use tank_core::SimulationEngine;

use crate::state::AppState;

pub async fn get_full_state(State(state): State<AppState>) -> Json<Value> {
    let tank = state.engine.lock().unwrap().full_state().clone();
    let mut response = serde_json::to_value(&tank).expect("TankState should serialize");
    response["detritus"]["fine_detritus_g_total"] = json!(tank.detritus.fine_detritus_g_total());
    response["detritus"]["particulate_organics_g_total"] =
        json!(tank.detritus.particulate_organics_g_total());
    response["animal"]["adult"]["reserve_g"] = json!(tank.animal.adult.reserve_g());
    response["animal"]["sub_adult"]["reserve_g"] = json!(tank.animal.sub_adult.reserve_g());
    response["animal"]["juvenile"]["reserve_g"] = json!(tank.animal.juvenile.reserve_g());
    response["microfauna"]["reserve_g"] = json!(tank.microfauna.reserve_g());
    Json(response)
}

#[cfg(test)]
mod tests {
    use tank_core::{Engine, OrganicMass, SimSeed, TankState};

    use super::*;

    #[tokio::test]
    async fn full_state_keeps_gram_fields_beside_organic_pools() {
        let mut tank = TankState::new(SimSeed(9001));
        for (pool, carbon) in [
            (&mut tank.detritus.fine_detritus, 900.0),
            (&mut tank.detritus.particulate_organics, 1900.0),
            (&mut tank.animal.adult.reserve, 2900.0),
            (&mut tank.animal.sub_adult.reserve, 3900.0),
            (&mut tank.animal.juvenile.reserve, 4900.0),
            (&mut tank.microfauna.reserve, 5900.0),
        ] {
            *pool = OrganicMass::from_nc(100.0, carbon);
        }
        let state = AppState::new(Engine::from_parts(tank, vec![]), String::new());
        let Json(response) = get_full_state(State(state)).await;
        for (pool, grams) in [
            ("/detritus/fine_detritus", 1.0),
            ("/detritus/particulate_organics", 2.0),
            ("/animal/adult/reserve", 3.0),
            ("/animal/sub_adult/reserve", 4.0),
            ("/animal/juvenile/reserve", 5.0),
            ("/microfauna/reserve", 6.0),
        ] {
            assert!(response.pointer(pool).is_some_and(Value::is_object));
            let suffix = if pool.starts_with("/detritus/") {
                "_g_total"
            } else {
                "_g"
            };
            let field = format!("{pool}{suffix}");
            assert_eq!(
                response.pointer(&field).and_then(Value::as_f64),
                Some(grams),
                "{field}"
            );
        }
    }
}
