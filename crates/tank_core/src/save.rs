use serde::{Deserialize, Serialize};

use crate::{
    engine::{Engine, SimulationEngine},
    types::{PlayerAction, SimError, TankState},
};

const COHORT_LEGACY_SCHEMA_VERSION: u32 = 2;
pub const SCHEMA_VERSION: u32 = 4;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
// The calibrated Vmax values are 200× the old AOB/comammox values and 400×
// the old NOB value. Convert the reciprocal pool units on older saves.
pub(crate) const LEGACY_AOB_BIOMASS_SCALE: f64 = 200.0;
pub(crate) const LEGACY_NOB_BIOMASS_SCALE: f64 = 400.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveFile {
    pub schema_version: u32,
    pub app_version: String,
    pub state: TankState,
    pub queued_actions: Vec<PlayerAction>,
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
    for (yield_g, physical_default, scale) in [
        (
            &mut params.aob_growth_yield,
            defaults.aob_growth_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
        (
            &mut params.nob_growth_yield,
            defaults.nob_growth_yield,
            LEGACY_NOB_BIOMASS_SCALE,
        ),
        (
            &mut params.comammox_growth_yield,
            defaults.comammox_growth_yield,
            LEGACY_AOB_BIOMASS_SCALE,
        ),
    ] {
        if (0.0..=0.1).contains(yield_g) && *yield_g != physical_default {
            *yield_g /= scale;
        }
    }

    if params.nob_decay_rate_per_hour == 0.003 {
        params.nob_decay_rate_per_hour = defaults.nob_decay_rate_per_hour;
    }
    if params.comammox_decay_rate_per_hour == 0.004 {
        params.comammox_decay_rate_per_hour = defaults.comammox_decay_rate_per_hour;
    }
}
