use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

use crate::{
    bounds::check_length,
    engine::{Engine, SimulationEngine},
    invariants::{validate_configuration, validate_stored_state, MAX_ORGANIC_GRAMS},
    types::{
        growing::MANY_MOLTS, AnimalState, EventCause, EventKind, HabitatMap, PlayerAction,
        ShrimpRuntimeParams, SimError, StageCohort, TankState, MAX_QUEUED_ACTIONS,
    },
};

/// Current save schema. When adding support for a previous schema after a
/// version bump, transform its JSON to the current shape before deserializing.
pub const SCHEMA_VERSION: u32 = 35;
/// Oldest save schema accepted and migrated to [`SCHEMA_VERSION`] on load.
pub const MIN_SUPPORTED_SCHEMA_VERSION: u32 = 19;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A save. [`Self::from_json`] and [`Self::from_value`] are the only ways to read one, so that each passes its checks.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveFile {
    pub schema_version: u32,
    pub app_version: String,
    pub state: TankState,
    pub queued_actions: Vec<PlayerAction>,
}

/// A save as a file holds it, before any check of its tank.
#[derive(Deserialize)]
struct RawSave {
    schema_version: u32,
    app_version: String,
    state: TankState,
    queued_actions: Vec<PlayerAction>,
}

#[derive(Serialize)]
#[serde(rename = "SaveFile")]
struct SaveFields<'a> {
    schema_version: u32,
    app_version: &'a str,
    state: &'a TankState,
    queued_actions: &'a [PlayerAction],
}

impl Serialize for SaveFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate_export().map_err(serde::ser::Error::custom)?;
        self.fields().serialize(serializer)
    }
}

impl SaveFile {
    /// Capture a supplied state after refreshing its derived habitat caches.
    pub fn new(mut state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        // Keep the supplied biomass totals and distribution for load admission.
        state.refresh_habitat_caches();
        Self::capture(state, queued_actions)
    }

    fn capture(state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            app_version: APP_VERSION.to_string(),
            state,
            queued_actions,
        }
    }

    /// Capture a save that can be loaded, including engines assembled from caller-supplied parts.
    pub fn from_engine(engine: &Engine) -> Result<Self, SimError> {
        engine.validate_save_inputs()?;
        let state = engine.full_state();
        check_species(state)?;
        validate_stored_state(state)?;
        check_event_names(state)?;
        Ok(Self::capture(state.clone(), engine.queued_actions()))
    }

    pub fn to_json(&self) -> Result<String, SimError> {
        self.validate_export()?;
        serde_json::to_string(&self.fields())
            .map_err(|error| SimError::Serialization(error.to_string()))
    }

    pub fn to_json_pretty(&self) -> Result<String, SimError> {
        self.validate_export()?;
        serde_json::to_string_pretty(&self.fields())
            .map_err(|error| SimError::Serialization(error.to_string()))
    }

    fn fields(&self) -> SaveFields<'_> {
        SaveFields {
            schema_version: self.schema_version,
            app_version: &self.app_version,
            state: &self.state,
            queued_actions: &self.queued_actions,
        }
    }

    fn validate_export(&self) -> Result<(), SimError> {
        if self.queued_actions.is_empty() {
            check_schema_version(self.schema_version)?;
            validate_loaded_state(&self.state)
        } else {
            self.clone().into_engine().map(drop)
        }
    }

    pub fn from_json(json: &str) -> Result<Self, SimError> {
        Self::from_value(parse_json(json)?)
    }

    /// Load a save directly into an engine, including queued-action checks.
    pub fn load_engine_json(json: &str) -> Result<Engine, SimError> {
        Self::load_engine_value(parse_json(json)?)
    }

    /// Load pre-parsed save JSON directly into an engine.
    pub fn load_engine_value(value: Value) -> Result<Engine, SimError> {
        Self::read(value)?.resume()
    }

    /// Load a save from pre-parsed JSON, such as an HTTP request body.
    pub fn from_value(value: Value) -> Result<Self, SimError> {
        let save = Self::read(value)?;
        if !save.queued_actions.is_empty() {
            save.clone().resume()?;
        }
        Ok(save)
    }

    /// All but whether the tank takes the queued actions, which `resume` finds out.
    fn read(value: Value) -> Result<Self, SimError> {
        let mut save = Self::decode(value)?;
        check_length(
            "queued_actions",
            save.queued_actions.len(),
            MAX_QUEUED_ACTIONS,
        )?;
        validate_loaded_state(&save.state)?;
        save.state
            .animal
            .egg_cohorts
            .retain(|cohort| cohort.count > 0);
        normalize_loaded_carbonate_state(&mut save.state);
        rebuild_loaded_habitats(&mut save.state);
        Ok(save)
    }

    fn decode(mut value: Value) -> Result<Self, SimError> {
        let version = value
            .get("schema_version")
            .ok_or_else(|| SimError::Deserialization("missing field `schema_version`".into()))?
            .as_u64()
            .ok_or_else(|| {
                SimError::Deserialization("`schema_version` must be an unsigned integer".into())
            })?;
        let version = u32::try_from(version).map_err(|_| {
            SimError::Deserialization(format!(
                "`schema_version` {version} is newer than supported version {SCHEMA_VERSION}"
            ))
        })?;
        check_schema_version(version)?;
        if !value
            .pointer("/state/process_params")
            .is_some_and(Value::is_object)
        {
            return Err(SimError::Deserialization(
                "expected object at /state/process_params".into(),
            ));
        }

        if version == 19 {
            migrate_schema_19_to_20(&mut value)?;
        }
        if version <= 20 {
            migrate_schema_20_to_21(&mut value);
        }
        if version <= 21 {
            migrate_schema_21_to_22(&mut value);
        }
        if version <= 22 {
            migrate_schema_22_to_23(&mut value)?;
        }
        if version <= 23 {
            migrate_schema_23_to_24(&mut value);
        }
        if version <= 24 {
            migrate_schema_24_to_25(&mut value);
        }
        if version <= 25 {
            migrate_schema_25_to_26(&mut value)?;
        }
        if version <= 26 {
            migrate_schema_26_to_27(&mut value);
        }
        if version <= 27 {
            migrate_schema_27_to_28(&mut value);
        }
        if version <= 28 {
            migrate_schema_28_to_29(&mut value);
        }
        if version <= 29 {
            migrate_schema_29_to_30(&mut value);
        }
        if version <= 30 {
            migrate_schema_30_to_31(&mut value);
        }
        if version <= 31 {
            migrate_schema_31_to_32(&mut value);
        }
        if version <= 32 {
            migrate_schema_32_to_33(&mut value);
        }
        if version <= 33 {
            migrate_schema_33_to_34(&mut value);
        }
        if version <= 34 {
            migrate_schema_34_to_35(&mut value);
        }

        let raw: RawSave = serde_path_to_error::deserialize(value)
            .map_err(|error| SimError::Deserialization(error.to_string()))?;
        Ok(Self {
            schema_version: raw.schema_version,
            app_version: raw.app_version,
            state: raw.state,
            queued_actions: raw.queued_actions,
        })
    }

    /// Resume an in-memory save, retaining its admitted carbonate state and stability baseline.
    pub fn into_engine(mut self) -> Result<Engine, SimError> {
        check_schema_version(self.schema_version)?;
        validate_loaded_state(&self.state)?;
        rebuild_loaded_habitats(&mut self.state);
        self.resume()
    }

    fn resume(self) -> Result<Engine, SimError> {
        let mut engine = Engine::from_validated_save(self.state);
        engine.enforce_boundary_invariants()?;
        for action in self.queued_actions {
            engine.apply_action(action)?;
        }
        Ok(engine)
    }
}

fn parse_json(json: &str) -> Result<Value, SimError> {
    serde_json::from_str(json).map_err(|error| SimError::Deserialization(error.to_string()))
}

fn validate_loaded_state(state: &TankState) -> Result<(), SimError> {
    check_species(state)?;
    validate_stored_state(state)?;
    check_event_names(state)?;
    validate_configuration(state)
}

fn check_event_names(state: &TankState) -> Result<(), SimError> {
    // With other names in it the next new event could make more of them than a save may hold.
    let unknown = |name: &&String| match name.split_once(' ') {
        Some(("MoltFailure", cause)) => EventCause::deserialize(Value::from(cause)).is_err(),
        _ => EventKind::deserialize(Value::from(name.as_str())).is_err(),
    };
    if let Some(name) = state.last_event_day.keys().find(unknown) {
        let error = format!("`state.last_event_day` has `{name}`, which is no event");
        return Err(SimError::Deserialization(error));
    }
    Ok(())
}

fn check_species(state: &TankState) -> Result<(), SimError> {
    let id = state.shrimp_params.species_id.as_str();
    if crate::SHRIMP_SPECIES_IDS.contains(&id) {
        return Ok(());
    }
    Err(SimError::Deserialization(if id.trim().is_empty() {
        "`state.shrimp_params.species_id` is blank".into()
    } else {
        format!("`state.shrimp_params.species_id` is `{id}`, which is not a known shrimp")
    }))
}

fn rebuild_loaded_habitats(state: &mut TankState) {
    state.refresh_habitat_registry();
    if state
        .substrate_layers
        .iter()
        .any(|layer| !layer.has_computed_o2_penetration_depth())
    {
        crate::systems::substrate::step_substrate_zones(state);
        state.refresh_habitat_registry();
    }
    // The stored totals passed admission. Redistribution can round them above
    // the storage ceiling, so correct the reconstructed pools before resuming.
    correct_biomass_rounding(
        &mut state.algae.periphyton_biomass_g,
        &mut state.algae.periphyton_by_habitat,
    );
    correct_biomass_rounding(
        &mut state.microbe.decomposer_biomass_g,
        &mut state.microbe.decomposer_by_habitat,
    );
}

fn correct_biomass_rounding(total: &mut f64, pools: &mut HabitatMap) {
    while *total > MAX_ORGANIC_GRAMS {
        let largest = pools
            .values_mut()
            .max_by(|a, b| a.total_cmp(b))
            .expect("a positive biomass sum requires a pool");
        let excess = *total - MAX_ORGANIC_GRAMS;
        *largest = (*largest - excess).min(largest.next_down());
        *total = pools.values().sum();
    }
}

fn migrate_schema_19_to_20(value: &mut Value) -> Result<(), SimError> {
    // The decoder has already checked that process_params is an object.
    let process_params = value["state"]["process_params"].as_object_mut().unwrap();
    let defaults = crate::ProcessParams::default();
    for (field, default) in [
        (
            "plant_bicarbonate_efficiency_fast_stem",
            defaults.plant_bicarbonate_efficiency_fast_stem,
        ),
        (
            "plant_bicarbonate_efficiency_root_rosette",
            defaults.plant_bicarbonate_efficiency_root_rosette,
        ),
        (
            "substrate_cec_exchange_rate_per_hour",
            defaults.substrate_cec_exchange_rate_per_hour,
        ),
        (
            "substrate_cec_nh4_partition_l_per_l",
            defaults.substrate_cec_nh4_partition_l_per_l,
        ),
        (
            "substrate_cec_max_mg_n_per_l",
            defaults.substrate_cec_max_mg_n_per_l,
        ),
    ] {
        process_params
            .entry(field)
            .or_insert_with(|| Value::from(default));
    }

    // Migrated schema 19 substrate layers default to zero exchangeable NH4+
    // so existing established tanks do not incur a surprise fresh-soil spike.
    if let Some(layers) = value
        .pointer_mut("/state/substrate_layers")
        .and_then(Value::as_array_mut)
    {
        for layer in layers {
            if let Some(obj) = layer.as_object_mut() {
                obj.entry("exchangeable_ammonia_mg_n_total")
                    .or_insert_with(|| Value::from(0.0));
            }
        }
    }

    let default_shrimp = crate::ShrimpRuntimeParams::default();
    if let Some(shrimp_params) = value
        .pointer_mut("/state/shrimp_params")
        .and_then(Value::as_object_mut)
    {
        for (key, val) in [
            (
                "osmotic_acclimation_tau_days",
                default_shrimp.osmotic_acclimation_tau_days,
            ),
            (
                "osmotic_shock_gh_scale_d",
                default_shrimp.osmotic_shock_gh_scale_d,
            ),
            (
                "osmotic_shock_kh_scale_d",
                default_shrimp.osmotic_shock_kh_scale_d,
            ),
            (
                "osmotic_shock_tds_scale_mg_per_l",
                default_shrimp.osmotic_shock_tds_scale_mg_per_l,
            ),
            (
                "osmotic_shock_deadband",
                default_shrimp.osmotic_shock_deadband,
            ),
            (
                "osmotic_stress_response_scale",
                default_shrimp.osmotic_stress_response_scale,
            ),
            (
                "osmotic_molt_risk_weight",
                default_shrimp.osmotic_molt_risk_weight,
            ),
        ] {
            shrimp_params.entry(key).or_insert_with(|| Value::from(val));
        }
    }

    // Initialize shrimp ionic acclimation baselines from the loaded tank's
    // current water so migrated schema 19 saves suffer no spurious osmotic
    // shock on load.
    let (acclimated_gh_d, acclimated_kh_d, acclimated_tds_mg_per_l) =
        compute_water_ionic_baselines_from_json(value);
    if let Some(animal) = value
        .pointer_mut("/state/animal")
        .and_then(Value::as_object_mut)
    {
        for (key, baseline) in [
            ("hourly_osmotic_stress_accum", 0.0),
            ("osmotic_stress_index", 0.0),
            ("acclimated_gh_d", acclimated_gh_d),
            ("acclimated_kh_d", acclimated_kh_d),
            ("acclimated_tds_mg_per_l", acclimated_tds_mg_per_l),
        ] {
            animal.entry(key).or_insert_with(|| Value::from(baseline));
        }
    }

    if let Some(root) = value.as_object_mut() {
        root.insert("schema_version".into(), Value::from(20));
    }
    Ok(())
}

fn migrate_schema_20_to_21(value: &mut Value) {
    let params = value["state"]["process_params"].as_object_mut().unwrap();
    params.remove("plant_health_decline_per_day");
    if let Some(rate) = params.remove("plant_health_recovery_per_day") {
        params.insert("plant_health_response_per_day".into(), rate);
    }
    value["schema_version"] = Value::from(21);
}

fn migrate_schema_21_to_22(value: &mut Value) {
    let defaults = serde_json::to_value(crate::ShrimpRuntimeParams::default())
        .expect("default shrimp parameters serialize");
    if let Some(params) = value
        .pointer_mut("/state/shrimp_params")
        .and_then(Value::as_object_mut)
    {
        for field in [
            "species_id",
            "species_name",
            "adult_mass_g",
            "sub_adult_mass_g",
            "juvenile_mass_g",
            "ph_min",
            "ph_max",
            "kh_min_d",
            "kh_max_d",
            "saltwater_development",
            "base_mortality_factor",
        ] {
            params.insert(field.into(), defaults[field].clone());
        }
        // What a sub-adult weighed until schema 26.
        params.insert("sub_adult_mass_g".into(), 0.08.into());
    }
    if let Some(animal) = value
        .pointer_mut("/state/animal")
        .and_then(Value::as_object_mut)
    {
        animal.insert("daily_water_mismatch".into(), Value::from(0.0));
        animal.insert("saltwater_larvae".into(), serde_json::json!([0, 0]));
    }
    if let Some(layers) = value
        .pointer_mut("/state/substrate_layers")
        .and_then(Value::as_array_mut)
    {
        let spent =
            serde_json::to_value(crate::SoilAcidity::default()).expect("spent soil serializes");
        for layer in layers.iter_mut().filter_map(Value::as_object_mut) {
            layer.insert("acidity".into(), spent.clone());
        }
    }
    value["schema_version"] = Value::from(22);
}

/// Until schema 22 glass and hardscape were one habitat. Its stock moves to one pane as it is, for
/// the usual checks, and the loader spreads it by area because the registry has no other pane.
/// A file that holds both names is refused, for one stock would hide the other from the checks.
fn migrate_schema_22_to_23(value: &mut Value) -> Result<(), SimError> {
    const OLD: &str = "GlassHardscape";
    const PANE: &str = "BackGlass";
    for pools in [
        "/state/algae/periphyton_by_habitat",
        "/state/microbe/decomposer_by_habitat",
    ] {
        if let Some(stocks) = value.pointer_mut(pools).and_then(Value::as_object_mut) {
            if let Some(stock) = stocks.remove(OLD) {
                if stocks.insert(PANE.into(), stock).is_some() {
                    return Err(SimError::Deserialization(format!(
                        "{pools} holds both {OLD} and {PANE}"
                    )));
                }
            }
        }
    }
    if let Some(registry) = value
        .pointer_mut("/state/habitat_registry")
        .and_then(Value::as_array_mut)
    {
        for entry in registry {
            if entry["kind"] == OLD {
                entry["kind"] = PANE.into();
            }
        }
    }
    value["schema_version"] = Value::from(23);
    Ok(())
}

/// Until schema 23 a pane was always even.
fn migrate_schema_23_to_24(value: &mut Value) {
    value["state"]["glass_patches"] = serde_json::json!({});
    value["schema_version"] = Value::from(24);
}

/// Until schema 24 a day's food was breathed out in the hour of midnight in which it was eaten, so
/// there is nothing left to digest before the next one.
fn migrate_schema_24_to_25(value: &mut Value) {
    let nothing = serde_json::json!({"n_mg": 0.0, "c_mg": 0.0, "p_mg": 0.0});
    for eater in ["animal", "microfauna"] {
        if let Some(eater) = value["state"].get_mut(eater).and_then(Value::as_object_mut) {
            eater.insert("digesting".into(), nothing.clone());
        }
    }
    value["schema_version"] = Value::from(25);
}

/// Until schema 25 a stage held one sum of how far its shrimp had come, in whole lives of the stage. They
/// are taken to be of all ages around the mean, so that they do not grow up in one night. Neocaridina
/// had 18 and 12 days to grow up, which were too few; a tank that was given others keeps them.
fn migrate_schema_25_to_26(value: &mut Value) -> Result<(), SimError> {
    let mut full = [1.0; 2];
    if let Some(params) = value
        .pointer_mut("/state/shrimp_params")
        .and_then(Value::as_object_mut)
    {
        let own = params
            .get("species_id")
            .is_some_and(|id| id == "neocaridina_davidi");
        for (full, (field, old, new)) in full.iter_mut().zip([
            ("juvenile_to_subadult_days", 18.0, 36.0),
            ("subadult_to_adult_days", 12.0, 24.0),
        ]) {
            let Some(days) = params.get_mut(field) else {
                continue;
            };
            if own && *days == old {
                *days = new.into();
            }
            *full = days.as_f64().unwrap_or(1.0).max(1.0);
        }
    }
    let state = &mut value["state"];
    for (stage, full) in [
        ("juvenile", full[0]),
        ("sub_adult", full[1]),
        ("adult", 1.0),
    ] {
        let Some(stage_value) = state["animal"]
            .get_mut(stage)
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        let sum = stage_value
            .remove("maturation_accum")
            .and_then(|sum| sum.as_f64());
        let count = stage_value
            .get("count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        // Schema 25 held the sum to the count in each hour and in each file, so rounding never left it beyond.
        let Some(sum) = sum.filter(|sum| (0.0..=count as f64).contains(sum)) else {
            return Err(SimError::Deserialization(format!(
                "`state.animal.{stage}.maturation_accum` must be a number from 0 to the count of the stage"
            )));
        };
        // More than a tank may hold are refused once the file is read.
        let ages = if stage == "adult" || count > crate::MAX_SHRIMP.into() {
            vec![]
        } else {
            ages_around(count, sum / count.max(1) as f64, full)
        };
        stage_value.insert("ages".into(), ages.into());
    }
    if let Some(animal) = state["animal"].as_object_mut() {
        animal.insert(
            "fed".into(),
            serde_json::json!({"given": 0.0, "found": 1.0}),
        );
    }
    value["schema_version"] = Value::from(26);
    Ok(())
}

/// Until schema 26 a shrimp was grown up at its full body, and what it kept from then on lay in a store without a
/// limit. Now it matures at less and grows on, so the same mass is another share of body and store. Nobody weighs more
/// or less than before.
fn migrate_schema_26_to_27(value: &mut Value) {
    let state = &mut value["state"];
    let number = |value: &Value, field: &str| value.get(field).and_then(Value::as_f64);
    let params = &state["shrimp_params"];
    let masses = ["juvenile_mass_g", "sub_adult_mass_g", "adult_mass_g"].map(|m| number(params, m));
    // Files that lack any of these are refused once they are read.
    if let [Some(juvenile_g), Some(sub_adult_g), Some(adult_g)] = masses {
        let (mature_g, new_sub_adult_g) = if juvenile_g < adult_g / 5.0 {
            (adult_g / 0.12 * 0.05, sub_adult_g.min(adult_g / 5.0))
        } else {
            // A hatchling that is nearly grown, as only a made-up file has.
            ((sub_adult_g + adult_g) / 2.0, sub_adult_g)
        };
        let elements = [
            ("n_mg", "body_nitrogen_mg_per_g_wet_mass"),
            ("c_mg", "body_carbon_mg_per_g_wet_mass"),
            ("p_mg", "body_phosphorus_mg_per_g_wet_mass"),
        ]
        .map(|(element, body)| (element, number(params, body).unwrap_or(0.0)));
        for (name, each_g) in [
            ("adult", adult_g - mature_g),
            ("sub_adult", sub_adult_g - new_sub_adult_g),
        ] {
            let stage = state["animal"].get_mut(name);
            let Some(stage) = stage.filter(|stage| stage.is_object()) else {
                continue;
            };
            let count = number(stage, "count").unwrap_or(0.0);
            for (element, per_g) in elements {
                // Less than nothing stays so, and is refused once the file is read.
                if let Some(held) = number(&stage["reserve"], element).filter(|held| *held >= 0.0) {
                    stage["reserve"][element] = (held + count * each_g * per_g).into();
                }
            }
            // Nobody knew how old adults were. They are taken to be of all ages up to a year.
            if name == "adult" && count <= crate::MAX_SHRIMP.into() {
                stage["ages"] = ages_around(count as u64, 0.5, 365.0).into();
            }
            for group in stage["ages"].as_array_mut().into_iter().flatten() {
                if let Some(stored_g) = number(group, "stored_g") {
                    group["stored_g"] = (stored_g + each_g).into();
                }
            }
        }
        let params = &mut state["shrimp_params"];
        params["mature_mass_g"] = mature_g.into();
        params["sub_adult_mass_g"] = new_sub_adult_g.into();
    }
    value["schema_version"] = Value::from(27);
}

/// Nobody knew how many eggs a clutch had been laid with. It gets as many as the adults would lay now, which is what
/// would have hatched. No film lies on the water yet.
fn migrate_schema_27_to_28(value: &mut Value) {
    let state = &mut value["state"];
    if let Some(microbe) = state.get_mut("microbe").and_then(Value::as_object_mut) {
        microbe.insert("surface_film_biomass_g".into(), 0.0.into());
    }
    let lay = |state: &mut Value, eggs: u32| {
        let cohorts = state.pointer_mut("/animal/egg_cohorts");
        for cohort in cohorts.and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(cohort) = cohort.as_object_mut() {
                cohort.insert("eggs".into(), eggs.into());
            }
        }
    };
    lay(state, 0);
    spread_molts(&mut state["animal"]);
    // Files that lack any of these are refused once they are read. The rest of the animals has yet to get later fields.
    let adult = StageCohort::deserialize(&state["animal"]["adult"]);
    let mut params = state["shrimp_params"].clone();
    lose_hatchlings(&mut params);
    let params = ShrimpRuntimeParams::deserialize(&params);
    if let (Ok(adult), Ok(params)) = (adult, params) {
        let animal = AnimalState {
            adult,
            ..AnimalState::default()
        };
        lay(state, animal.clutch(&params));
    }
    value["schema_version"] = Value::from(28);
}

fn migrate_schema_28_to_29(value: &mut Value) {
    spread_molts(&mut value["state"]["animal"]);
    value["schema_version"] = Value::from(29);
}

/// Until schema 30 all plant tissue held the same nitrogen and phosphorus.
fn migrate_schema_29_to_30(value: &mut Value) {
    let plants = value.pointer_mut("/state/plant_guilds");
    for plant in plants.and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(plant) = plant.as_object_mut() {
            plant.insert(
                "tissue_mg_per_g".into(),
                serde_json::json!(crate::FULL_PLANT_TISSUE),
            );
        }
    }
    value["schema_version"] = Value::from(30);
}

/// Until schema 31 the food given by hand was digested with the meal of midnight, where what is left of it stays.
fn migrate_schema_30_to_31(value: &mut Value) {
    if let Some(animal) = value["state"]["animal"].as_object_mut() {
        let nothing = serde_json::json!({"n_mg": 0.0, "c_mg": 0.0, "p_mg": 0.0});
        animal.insert("digesting_given".into(), nothing);
    }
    value["schema_version"] = Value::from(31);
}

/// Until schema 32 only the sum of the food eaten since midnight was known. It counts as eaten in the first hour of
/// its day, so that the next day begins without it, as it did then.
fn migrate_schema_31_to_32(value: &mut Value) {
    if let Some(animal) = value["state"]["animal"].as_object_mut() {
        // A file without it is refused once it is read.
        if let Some(eaten_g) = animal.remove("daily_food_consumed_g") {
            let mut hours = vec![Value::from(0.0); 24];
            hours[0] = eaten_g;
            animal.insert("given_by_hour".into(), hours.into());
        }
    }
    value["schema_version"] = Value::from(32);
}

/// Until schema 33 no moss grew on stones and wood. A tank without it stays as it was.
fn migrate_schema_32_to_33(value: &mut Value) {
    value["schema_version"] = Value::from(33);
}

/// Until schema 34 nobody kept the organic matter of a soil. It was there all along, so a tank gets what its kind and
/// depth of soil has left at its age, at 25 °C.
fn migrate_schema_33_to_34(value: &mut Value) {
    let state = &value["state"];
    let day = state["environment"]["day"].as_f64().unwrap_or(0.0);
    let left = (-crate::systems::substrate::SOIL_ROT_PER_DAY * day).exp();
    // Files that lack any of these are refused once they are read.
    let geometry = crate::TankGeometry::deserialize(&state["geometry"]);
    let footprint_cm2 = geometry.map_or(0.0, |tank| tank.footprint_area_cm2());
    let layers = value.pointer_mut("/state/substrate_layers");
    for layer in layers.and_then(Value::as_array_mut).into_iter().flatten() {
        let depth_cm = layer["depth_cm"].as_f64().unwrap_or(0.0).max(0.0);
        let matter = crate::SubstrateKind::deserialize(&layer["kind"])
            .map(|kind| kind.fresh_organic_matter(footprint_cm2 * depth_cm / 1000.0 * left))
            .unwrap_or_default();
        if let Some(layer) = layer.as_object_mut() {
            layer.insert("organic_matter".into(), serde_json::json!(matter));
        }
    }
    value["schema_version"] = Value::from(34);
}

/// Until schema 35 all crumbs rotted alike and were worth as much as the food given. Nobody kept what they came from, so those
/// that lie there are litter, and the shrimp have their fill of the last days as they had it.
fn migrate_schema_34_to_35(value: &mut Value) {
    let defaults = serde_json::to_value(crate::ProcessParams::default())
        .expect("default process parameters serialize");
    let state = &mut value["state"];
    for field in [
        "litter_dissolution_rate_per_hour",
        "body_dissolution_rate_per_hour",
        "drifting_crumb_share",
        "litter_worth",
        "feces_worth",
        "shrimp_most_food_mg_per_day",
        "shrimp_scarce_nutrient_kept",
    ] {
        state["process_params"][field] = defaults[field].clone();
    }
    // Files that lack any of these are refused once they are read.
    lose_hatchlings(&mut state["shrimp_params"]);
    if let Some(detritus) = state.get_mut("detritus").and_then(Value::as_object_mut) {
        let nothing = serde_json::json!(crate::CrumbOrigins::default());
        detritus.insert("origins".into(), nothing);
    }
    if let Some(fed) = (state.pointer_mut("/animal/fed")).and_then(Value::as_object_mut) {
        fed.insert("worth".into(), 1.0.into());
        fed.insert("most".into(), 0.0.into());
    }
    value["schema_version"] = Value::from(35);
}

/// Until schema 35 no hatchling was lost in a crowd.
fn lose_hatchlings(shrimp_params: &mut Value) {
    if let Some(params) = shrimp_params.as_object_mut() {
        let cleared_cm2 = ShrimpRuntimeParams::default().hatchling_loss_cm2_per_day;
        params.insert("hatchling_loss_cm2_per_day".into(), cleared_cm2.into());
    }
}

/// Until schema 29 all of a stage shed at once. Nobody knew when each had shed last, so they are taken to stand anywhere
/// between two molts, and broods of one shrimp stand as evenly as those of many. No shell lies in the tank yet.
fn spread_molts(animal: &mut Value) {
    // Each step of this part of the way falls into the widest gap that is left.
    const GOLDEN: f64 = 0.618_033_988_749_894_9;
    if let Some(animal) = animal.as_object_mut() {
        animal.insert("shed_last_night".into(), serde_json::json!([0, 0, 0]));
    }
    let mut place = 0.5;
    for stage in ["adult", "sub_adult", "juvenile"] {
        let Some(stage) = animal.get_mut(stage).and_then(Value::as_object_mut) else {
            continue;
        };
        stage.insert("shells".into(), Value::Array(vec![]));
        let count = stage.get("count").and_then(Value::as_u64).unwrap_or(0);
        let mut ages = stage.get_mut("ages").and_then(Value::as_array_mut);
        if let Some(ages) = &mut ages {
            // Shrimp in no brood are one that begins its stage. More than a tank may hold are refused once the file is read.
            let held = ages.iter().filter_map(|group| group["count"].as_u64());
            let left = count.saturating_sub(held.fold(0, u64::saturating_add));
            if left > 0 {
                ages.push(serde_json::json!({"count": left, "days": 0.0, "stored_g": 0.0}));
            }
        }
        for group in ages.into_iter().flatten().filter_map(Value::as_object_mut) {
            group.insert("molts".into(), (MANY_MOLTS + place).into());
            place = (place + GOLDEN).fract();
        }
    }
}

/// `count` shrimp spread evenly over as many ages as lie around the mean, a day apart.
fn ages_around(count: u64, come: f64, full: f64) -> Vec<Value> {
    let half = come.min(1.0 - come) * full;
    let groups = ((2.0 * half).ceil() as u64)
        .saturating_add(1)
        .min(count.max(1));
    (0..groups)
        .map(|group| {
            let older = 1.0 - (2 * group + 1) as f64 / groups as f64;
            let share = count * (group + 1) / groups - count * group / groups;
            serde_json::json!({"count": share, "days": come * full + half * older, "stored_g": 0.0})
        })
        .filter(|group| group["count"] != 0)
        .collect()
}

fn compute_water_ionic_baselines_from_json(value: &Value) -> (f64, f64, f64) {
    let Some(geometry) = value
        .pointer("/state/geometry")
        .and_then(|v| serde_json::from_value::<crate::TankGeometry>(v.clone()).ok())
    else {
        return (0.0, 0.0, 0.0);
    };
    let Some(water) = value
        .pointer("/state/water")
        .and_then(|v| serde_json::from_value::<crate::WaterState>(v.clone()).ok())
    else {
        return (0.0, 0.0, 0.0);
    };
    let substrate_depth_cm: f64 = value
        .pointer("/state/substrate_layers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|layer| layer.get("depth_cm").and_then(Value::as_f64))
        .map(|depth| depth.max(0.0))
        .sum();
    let volume_l = geometry
        .water_volume_l_with_substrate_depth(substrate_depth_cm)
        .max(0.0);
    if !volume_l.is_finite() || volume_l <= f64::EPSILON {
        return (0.0, 0.0, 0.0);
    }
    water.osmotic_ionic_baselines(volume_l)
}

fn check_schema_version(version: u32) -> Result<(), SimError> {
    if version < MIN_SUPPORTED_SCHEMA_VERSION {
        Err(SimError::SchemaVersionTooOld {
            actual: version,
            min_supported: MIN_SUPPORTED_SCHEMA_VERSION,
        })
    } else if version > SCHEMA_VERSION {
        Err(SimError::SchemaVersionTooNew {
            actual: version,
            max_supported: SCHEMA_VERSION,
        })
    } else {
        Ok(())
    }
}

fn normalize_loaded_carbonate_state(state: &mut TankState) {
    let original_ph = state.water.ph;
    let original_bicarbonate_mg_total = state.water.bicarbonate_mg_total;
    let volume_l = state.water_volume_l();

    crate::systems::chemistry::resolve_carbonate_state(&mut state.water, volume_l);

    if (state.water.ph - original_ph).abs() > 1e-9
        || (state.water.bicarbonate_mg_total - original_bicarbonate_mg_total).abs() > 1e-6
    {
        state.stability_tracker.prev_ph = state.water.ph;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HabitatKind, SimSeed};

    fn decomposer_at_storage_limit() -> TankState {
        let mut state = TankState::new(SimSeed(42));
        state.filter_state.clogging_index = 0.0;
        state.hardware.filter.flow_lph = 0.0;
        state.hardware.filter.media_area_cm2 = 3e-16;
        state.microbe.decomposer_biomass_g = 1e6;
        state.microbe.decomposer_by_habitat = HabitatMap::from([
            (HabitatKind::FilterMedia, 999_993.0),
            (HabitatKind::BackGlass, 7.0),
        ]);
        state
    }

    #[test]
    fn engine_construction_preserves_decomposer_redistribution_rounding() {
        let engine = Engine::from_parts(decomposer_at_storage_limit(), vec![]);
        assert_eq!(
            engine.full_state().microbe.decomposer_biomass_g,
            1e6_f64.next_up()
        );
    }

    #[test]
    fn in_memory_save_rejects_invalid_clogging_before_redistributing_biomass() {
        let mut state = decomposer_at_storage_limit();
        state.filter_state.clogging_index = -2.0;
        let save = SaveFile::new(state, vec![]);
        let json = serde_json::to_string(&save.fields()).unwrap();
        let error = SaveFile::load_engine_json(&json).err().unwrap();
        assert!(matches!(
            error,
            SimError::InvariantViolation {
                field: "filter_state.clogging_index",
                value: -2.0,
            }
        ));
        assert_eq!(save.into_engine().err().unwrap(), error);
    }

    #[test]
    fn engine_export_at_decomposer_limit_loads_after_redistribution() -> Result<(), SimError> {
        // Capture the stored distribution before either loader rebuilds it.
        let engine = Engine::from_initialized_state(decomposer_at_storage_limit(), vec![]);
        let save = SaveFile::from_engine(&engine)?;
        assert_eq!(
            save.state.microbe.decomposer_by_habitat[&HabitatKind::FilterMedia],
            999_993.0
        );

        let json = save.to_json()?;
        for loaded in [SaveFile::load_engine_json(&json)?, save.into_engine()?] {
            let microbe = &loaded.full_state().microbe;
            assert_eq!(microbe.decomposer_biomass_g, MAX_ORGANIC_GRAMS);
            assert!(!microbe
                .decomposer_by_habitat
                .contains_key(&HabitatKind::FilterMedia));
            SaveFile::from_engine(&loaded)?;
        }
        Ok(())
    }
}
