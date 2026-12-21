use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    engine::{Engine, SimulationEngine},
    types::{PlayerAction, ProcessParams, SimError, TankState},
};

const COHORT_LEGACY_SCHEMA_VERSION: u32 = 2;
const PRE_CALIBRATION_SCHEMA_VERSION: u32 = 3;
pub const SCHEMA_VERSION: u32 = 4;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
// The calibrated Vmax values are 200× the old AOB/comammox values and 400×
// the old NOB value. Convert the reciprocal pool units on older saves.
pub(crate) const LEGACY_AOB_BIOMASS_SCALE: f64 = 200.0;
pub(crate) const LEGACY_NOB_BIOMASS_SCALE: f64 = 400.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(try_from = "SavedJson")]
pub struct SaveFile {
    pub schema_version: u32,
    pub app_version: String,
    pub state: TankState,
    pub queued_actions: Vec<PlayerAction>,
}

#[derive(Deserialize)]
struct SavedJson {
    schema_version: u32,
    app_version: String,
    // Keep the recorded fields available for schema-specific defaults.
    state: Box<RawValue>,
    queued_actions: Vec<PlayerAction>,
}

impl TryFrom<SavedJson> for SaveFile {
    type Error = String;

    fn try_from(saved: SavedJson) -> Result<Self, Self::Error> {
        let mut decoder = serde_json::Deserializer::from_str(saved.state.get());
        let mut state: TankState = serde_path_to_error::deserialize(&mut decoder)
            .map_err(|error| format!("state.{error}"))?;
        if matches!(
            saved.schema_version,
            COHORT_LEGACY_SCHEMA_VERSION | PRE_CALIBRATION_SCHEMA_VERSION
        ) {
            state.process_params = legacy_process_params(saved.schema_version, saved.state.get())
                .map_err(|error| error.to_string())?;
        }
        Ok(Self {
            schema_version: saved.schema_version,
            app_version: saved.app_version,
            state,
            queued_actions: saved.queued_actions,
        })
    }
}

impl SaveFile {
    pub fn new(state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            app_version: APP_VERSION.to_string(),
            state,
            queued_actions,
        }
    }

    pub fn from_engine(engine: &Engine) -> Self {
        Self::new(engine.full_state().clone(), engine.queued_actions())
    }

    pub fn to_json_pretty(&self) -> Result<String, SimError> {
        serde_json::to_string_pretty(self)
            .map_err(|error| SimError::Serialization(error.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, SimError> {
        let save: Self = serde_json::from_str(json)
            .map_err(|error| SimError::Deserialization(error.to_string()))?;
        save.validate_schema()?;
        Ok(save)
    }

    fn validate_schema(&self) -> Result<(), SimError> {
        if !(COHORT_LEGACY_SCHEMA_VERSION..=SCHEMA_VERSION).contains(&self.schema_version) {
            return Err(SimError::SchemaVersionMismatch {
                expected: SCHEMA_VERSION,
                actual: self.schema_version,
            });
        }
        Ok(())
    }

    pub fn into_engine(self) -> Result<Engine, SimError> {
        self.validate_schema()?;
        let mut state = self.state;
        state.animal.egg_cohorts.retain(|cohort| cohort.count > 0);
        if self.schema_version == COHORT_LEGACY_SCHEMA_VERSION {
            state.animal.restore_legacy_egg_cohort();
        }
        if self.schema_version < SCHEMA_VERSION {
            migrate_nitrifiers(&mut state);
        }
        crate::invariants::enforce_invariants(&mut state)?;
        Engine::from_validated_state(state, self.queued_actions)
    }
}

fn legacy_process_params(version: u32, state_json: &str) -> serde_json::Result<ProcessParams> {
    #[derive(Deserialize)]
    struct SavedParams {
        process_params: BTreeMap<String, serde_json::Value>,
    }

    // The typed state decoder has already checked the recorded fields.
    // Overlay them on the defaults from the schema that wrote the save.
    let mut defaults = ProcessParams::schema_three_defaults();
    if version == COHORT_LEGACY_SCHEMA_VERSION {
        defaults.aob_growth_yield = 0.05;
        defaults.nob_growth_yield = 0.04;
        defaults.comammox_growth_yield = 0.03;
    }
    let mut params = serde_json::to_value(defaults)?;
    params
        .as_object_mut()
        .expect("process parameters serialize as an object")
        .extend(serde_json::from_str::<SavedParams>(state_json)?.process_params);
    serde_json::from_value(params)
}

fn migrate_nitrifiers(state: &mut TankState) {
    let microbes = &mut state.microbe;
    let params = &mut state.process_params;
    let defaults = ProcessParams::default();
    let legacy = ProcessParams::schema_three_defaults();
    microbes.ammonia_oxidizer_biomass_g /= LEGACY_AOB_BIOMASS_SCALE;
    microbes.nitrite_oxidizer_biomass_g /= LEGACY_NOB_BIOMASS_SCALE;
    microbes.comammox_biomass_g /= LEGACY_AOB_BIOMASS_SCALE;
    params.aob_vmax_mg_n_per_g_per_hour *= LEGACY_AOB_BIOMASS_SCALE;
    params.nob_vmax_mg_n_per_g_per_hour *= LEGACY_NOB_BIOMASS_SCALE;

    // The earlier physical yield defaults are already in the new units.
    // Other admitted yields were expressed in the saved pool's units.
    for (yield_g, physical_default, scale) in [
        (
            &mut params.aob_growth_yield,
            legacy.aob_growth_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
        (
            &mut params.nob_growth_yield,
            legacy.nob_growth_yield,
            LEGACY_NOB_BIOMASS_SCALE,
        ),
        (
            &mut params.comammox_growth_yield,
            legacy.comammox_growth_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
    ] {
        if (0.0..=0.1).contains(yield_g) && *yield_g != physical_default {
            *yield_g /= scale;
        }
    }

    if params.nob_decay_rate_per_hour == legacy.nob_decay_rate_per_hour {
        params.nob_decay_rate_per_hour = defaults.nob_decay_rate_per_hour;
    }
    if params.comammox_decay_rate_per_hour == legacy.comammox_decay_rate_per_hour {
        params.comammox_decay_rate_per_hour = defaults.comammox_decay_rate_per_hour;
    }
}
