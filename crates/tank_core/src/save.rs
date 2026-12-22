use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    engine::{Engine, SimulationEngine},
    invariants::{
        enforce_mutable_invariants, validate_invariants, validate_mutable_state,
        validate_storage_ranges,
    },
    types::{PlayerAction, SimError, TankState},
};

/// Current save schema. When adding support for a previous schema after a
/// version bump, transform its JSON to the current shape before deserializing.
pub const SCHEMA_VERSION: u32 = 19;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveFile {
    pub schema_version: u32,
    pub app_version: String,
    pub state: TankState,
    pub queued_actions: Vec<PlayerAction>,
}

impl SaveFile {
    pub fn new(mut state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        state.refresh_habitat_registry();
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
        validate_mutable_state(engine.full_state())?;
        let save = Self::new(engine.full_state().clone(), engine.queued_actions());
        validate_mutable_state(&save.state)?;
        validate_storage_ranges(&save.state)?;

        // In-range inputs can still produce an out-of-range derived pool on load.
        let mut restored = save.state.clone();
        rebuild_loaded_state(&mut restored);
        enforce_mutable_invariants(&mut restored)?;
        Ok(save)
    }

    pub fn to_json(&self) -> Result<String, SimError> {
        serde_json::to_string(self).map_err(|error| SimError::Serialization(error.to_string()))
    }

    pub fn to_json_pretty(&self) -> Result<String, SimError> {
        serde_json::to_string_pretty(self)
            .map_err(|error| SimError::Serialization(error.to_string()))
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
        let save = Self::from_value(value)?;
        let engine = Engine::from_validated_save(save.state);
        resume_engine(engine, save.queued_actions)
    }

    /// Load a save from pre-parsed JSON, such as an HTTP request body.
    pub fn from_value(value: Value) -> Result<Self, SimError> {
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

        let mut save: Self = serde_path_to_error::deserialize(value)
            .map_err(|error| SimError::Deserialization(error.to_string()))?;
        validate_invariants(&save.state)?;
        validate_storage_ranges(&save.state)?;
        rebuild_loaded_state(&mut save.state);
        Ok(save)
    }

    pub fn into_engine(self) -> Result<Engine, SimError> {
        check_schema_version(self.schema_version)?;
        // In-memory saves can be constructed or edited by callers.
        let engine = Engine::from_initialized_state(self.state, vec![]);
        resume_engine(engine, self.queued_actions)
    }
}

fn parse_json(json: &str) -> Result<Value, SimError> {
    serde_json::from_str(json).map_err(|error| SimError::Deserialization(error.to_string()))
}

fn rebuild_loaded_state(state: &mut TankState) {
    state.animal.egg_cohorts.retain(|cohort| cohort.count > 0);
    normalize_loaded_carbonate_state(state);
    state.refresh_habitat_registry();
    if state
        .substrate_layers
        .iter()
        .any(|layer| !layer.has_computed_o2_penetration_depth())
    {
        crate::systems::substrate::step_substrate_zones(state);
        state.refresh_habitat_registry();
    }
}

fn resume_engine(
    mut engine: Engine,
    queued_actions: Vec<PlayerAction>,
) -> Result<Engine, SimError> {
    engine.enforce_boundary_invariants()?;
    for action in queued_actions {
        engine.apply_action(action)?;
    }
    Ok(engine)
}

fn check_schema_version(version: u32) -> Result<(), SimError> {
    match version.cmp(&SCHEMA_VERSION) {
        std::cmp::Ordering::Less => Err(SimError::SchemaVersionTooOld {
            actual: version,
            min_supported: SCHEMA_VERSION,
        }),
        std::cmp::Ordering::Equal => Ok(()),
        std::cmp::Ordering::Greater => Err(SimError::SchemaVersionTooNew {
            actual: version,
            max_supported: SCHEMA_VERSION,
        }),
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
