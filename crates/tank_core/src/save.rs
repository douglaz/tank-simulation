use serde::{Deserialize, Serialize};

use crate::{
    engine::{Engine, SimulationEngine},
    systems::temperature,
    types::{PlayerAction, SimError, TankState},
};

const PREVIOUS_SCHEMA_VERSION: u32 = 2;
pub const SCHEMA_VERSION: u32 = 3;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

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
        if !matches!(
            self.schema_version,
            PREVIOUS_SCHEMA_VERSION | SCHEMA_VERSION
        ) {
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
        if self.schema_version == PREVIOUS_SCHEMA_VERSION {
            state.animal.restore_legacy_egg_cohort();
        }
        validate_loaded_population(&state)?;
        validate_loaded_hardware(&state)?;
        for (id, profile) in &state.source_water_catalog {
            profile.validate(id)?;
        }
        // Litter defaults to zero in version 2 because its share of existing
        // detritus is unknown. Validate original action payloads at current limits.
        crate::invariants::enforce_invariants(&mut state)?;

        let engine = Engine::from_parts(state, self.queued_actions);
        // Validate the queue in order and exercise the first hour on a copy.
        // The loaded clock, RNG, pending actions and state stay at the save point.
        engine.clone().advance_hours(1)?;
        Ok(engine)
    }
}

// A mismatched cohort would mature clutches belonging to nonexistent adults.
fn validate_loaded_population(state: &TankState) -> Result<(), SimError> {
    let animal = &state.animal;
    let eggs = &animal.egg_cohorts;
    let count: u64 = eggs.iter().map(|cohort| u64::from(cohort.count)).sum();
    if animal.berried_females_count > animal.adults_count
        || count != u64::from(animal.berried_females_count)
        || eggs
            .iter()
            .any(|cohort| !cohort.progress_days.is_finite() || cohort.progress_days < 0.0)
    {
        return Err(SimError::InvariantViolation {
            field: "animal.egg_cohorts",
            value: count as f64,
        });
    }
    Ok(())
}

fn validate_loaded_hardware(state: &TankState) -> Result<(), SimError> {
    PlayerAction::ChangePhotoperiod {
        hours: state.hardware.light.photoperiod_hours,
    }
    .validate()?;
    PlayerAction::ChangeLightIntensity {
        intensity_index: state.hardware.light.intensity_index,
    }
    .validate()?;
    PlayerAction::ChangeAeration {
        enabled: state.hardware.aeration.enabled,
        intensity: state.hardware.aeration.intensity,
    }
    .validate()?;
    let heater = &state.hardware.heater;
    for (field, value) in [
        ("heater.deadband_c", heater.deadband_c),
        ("heater.max_watts", heater.max_watts),
        ("heater.last_output_w", heater.last_output_w),
        ("filter.flow_lph", state.hardware.filter.flow_lph),
    ] {
        if !value.is_finite() || value < 0.0 {
            return Err(SimError::InvariantViolation { field, value });
        }
    }
    if !(0.0..=1.0).contains(&heater.efficiency) {
        return Err(SimError::FractionOutOfRange {
            field: "heater.efficiency",
            value: heater.efficiency,
        });
    }
    let heater_energy = temperature::heater_energy_j(heater.max_watts * heater.efficiency);
    if !heater_energy.is_finite() {
        return Err(SimError::InvariantViolation {
            field: "heater.max_energy_per_hour_j",
            value: heater_energy,
        });
    }
    Ok(())
}
