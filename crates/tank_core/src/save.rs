use std::collections::BTreeMap;

use serde::{de::IgnoredAny, Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    engine::{Engine, SimulationEngine},
    types::{PlayerAction, SimError, TankState},
};

const COHORT_LEGACY_SCHEMA_VERSION: u32 = 2;
const PRE_CALIBRATION_SCHEMA_VERSION: u32 = 3;
pub const SCHEMA_VERSION: u32 = 4;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
// The calibrated Vmax values are 200× the old AOB/comammox values and 400×
// the old NOB value. Convert the reciprocal pool units on older saves.
pub(crate) const LEGACY_AOB_BIOMASS_SCALE: f64 = 200.0;
pub(crate) const LEGACY_NOB_BIOMASS_SCALE: f64 = 400.0;
const SCHEMA_3_YIELDS: [f64; 3] = [0.00018, 0.00006, 0.00010];
const LEGACY_NOB_DECAY: f64 = 0.003;
const LEGACY_COMAMMOX_DECAY: f64 = 0.004;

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
    // Preserve field presence alongside the typed state decoder's validation.
    state: Box<RawValue>,
    queued_actions: Vec<PlayerAction>,
}

impl TryFrom<SavedJson> for SaveFile {
    type Error = serde_json::Error;

    fn try_from(saved: SavedJson) -> Result<Self, Self::Error> {
        let mut state: TankState = serde_json::from_str(saved.state.get())?;
        if matches!(
            saved.schema_version,
            COHORT_LEGACY_SCHEMA_VERSION | PRE_CALIBRATION_SCHEMA_VERSION
        ) {
            resolve_legacy_process_defaults(saved.schema_version, saved.state.get(), &mut state)?;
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

fn resolve_legacy_process_defaults(
    version: u32,
    state_json: &str,
    state: &mut TankState,
) -> Result<(), serde_json::Error> {
    #[derive(Deserialize)]
    struct SavedFields {
        process_params: BTreeMap<String, IgnoredAny>,
    }

    let fields: SavedFields = serde_json::from_str(state_json)?;
    let [aob_yield, nob_yield, comammox_yield] = if version == COHORT_LEGACY_SCHEMA_VERSION {
        [0.05, 0.04, 0.03]
    } else {
        SCHEMA_3_YIELDS
    };
    let params = &mut state.process_params;
    for (field, value, legacy_default) in [
        (
            "aob_vmax_mg_n_per_g_per_hour",
            &mut params.aob_vmax_mg_n_per_g_per_hour,
            1.5,
        ),
        (
            "nob_vmax_mg_n_per_g_per_hour",
            &mut params.nob_vmax_mg_n_per_g_per_hour,
            1.2,
        ),
        ("aob_growth_yield", &mut params.aob_growth_yield, aob_yield),
        ("nob_growth_yield", &mut params.nob_growth_yield, nob_yield),
        (
            "comammox_growth_yield",
            &mut params.comammox_growth_yield,
            comammox_yield,
        ),
        (
            "nob_decay_rate_per_hour",
            &mut params.nob_decay_rate_per_hour,
            LEGACY_NOB_DECAY,
        ),
        (
            "comammox_decay_rate_per_hour",
            &mut params.comammox_decay_rate_per_hour,
            LEGACY_COMAMMOX_DECAY,
        ),
    ] {
        if !fields.process_params.contains_key(field) {
            *value = legacy_default;
        }
    }
    Ok(())
}

fn migrate_nitrifiers(state: &mut TankState) {
    let microbes = &mut state.microbe;
    let params = &mut state.process_params;
    let defaults = crate::ProcessParams::default();
    microbes.ammonia_oxidizer_biomass_g /= LEGACY_AOB_BIOMASS_SCALE;
    microbes.nitrite_oxidizer_biomass_g /= LEGACY_NOB_BIOMASS_SCALE;
    microbes.comammox_biomass_g /= LEGACY_AOB_BIOMASS_SCALE;
    params.aob_vmax_mg_n_per_g_per_hour *= LEGACY_AOB_BIOMASS_SCALE;
    params.nob_vmax_mg_n_per_g_per_hour *= LEGACY_NOB_BIOMASS_SCALE;

    // The earlier physical yield defaults are already in the new units.
    // Other admitted yields were expressed in the saved pool's units.
    let [aob_yield, nob_yield, comammox_yield] = SCHEMA_3_YIELDS;
    for (yield_g, physical_default, scale) in [
        (
            &mut params.aob_growth_yield,
            aob_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
        (
            &mut params.nob_growth_yield,
            nob_yield,
            LEGACY_NOB_BIOMASS_SCALE,
        ),
        (
            &mut params.comammox_growth_yield,
            comammox_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
    ] {
        if (0.0..=0.1).contains(yield_g) && *yield_g != physical_default {
            *yield_g /= scale;
        }
    }

    if params.nob_decay_rate_per_hour == LEGACY_NOB_DECAY {
        params.nob_decay_rate_per_hour = defaults.nob_decay_rate_per_hour;
    }
    if params.comammox_decay_rate_per_hour == LEGACY_COMAMMOX_DECAY {
        params.comammox_decay_rate_per_hour = defaults.comammox_decay_rate_per_hour;
    }
}
