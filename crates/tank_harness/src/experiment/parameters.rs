use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;
use tank_core::TankState;
use tank_scenarios::StartupOverrides;

use super::ManifestError;

pub(super) type Values = BTreeMap<String, Value>;

enum Target {
    Startup(fn(&mut StartupOverrides, Value) -> serde_json::Result<()>),
    NumericStartup {
        read: fn(&StartupOverrides, &TankState) -> f64,
        write: fn(&mut StartupOverrides, f64),
    },
    State {
        read: fn(&TankState) -> f64,
        write: fn(&mut TankState, f64),
    },
    Schedule(f64),
    ScheduleString,
}

#[derive(Serialize)]
pub(super) struct Parameter {
    name: &'static str,
    unit: &'static str,
    bounds: Option<[f64; 2]>,
    provenance: &'static str,
    #[serde(skip)]
    target: Target,
}

macro_rules! startup {
    ($field:ident, $unit:literal) => {
        Parameter {
            name: stringify!($field),
            unit: $unit,
            bounds: None,
            provenance: "Scenario startup override",
            target: Target::Startup(|overrides, value| {
                overrides.$field = serde_json::from_value(value)?;
                Ok(())
            }),
        }
    };
}

macro_rules! numeric {
    ($name:ident, $unit:literal, $min:expr, $max:expr, $note:literal, $target:expr) => {
        Parameter {
            name: stringify!($name),
            unit: $unit,
            bounds: Some([$min, $max]),
            provenance: $note,
            target: $target,
        }
    };
}

macro_rules! state {
    ($group:ident.$field:ident, $unit:literal, $min:expr, $max:expr, $note:literal) => {
        numeric!(
            $field,
            $unit,
            $min,
            $max,
            $note,
            Target::State {
                read: |state| state.$group.$field,
                write: |state, value| state.$group.$field = value
            }
        )
    };
}

pub(super) static PARAMETERS: &[Parameter] = &[
    numeric!(
        size_scale,
        "ratio",
        f64::MIN_POSITIVE,
        f64::MAX,
        "Scenario geometry scaling",
        Target::NumericStartup {
            read: |overrides, _| overrides.geometry.size_scale,
            write: |overrides, value| overrides.geometry.size_scale = value,
        }
    ),
    numeric!(
        fill_ratio,
        "ratio",
        0.1,
        1.0,
        "Scenario geometry scaling",
        Target::NumericStartup {
            read: |overrides, _| overrides.geometry.fill_ratio,
            write: |overrides, value| overrides.geometry.fill_ratio = value,
        }
    ),
    startup!(source_water_profile_id, "preset ID"),
    startup!(substrate_preset, "preset ID"),
    startup!(plant_selection, "preset ID"),
    startup!(filter_enabled, "boolean"),
    numeric!(
        filter_media_area_cm2,
        "cm²",
        0.0,
        1.0e10,
        "Scenario scaling and engine hardware bounds",
        Target::NumericStartup {
            read: |_, state| state.hardware.filter.media_area_cm2,
            write: |overrides, value| overrides.filter_media_area_cm2 = Some(value),
        }
    ),
    numeric!(
        filter_flow_lph,
        "L/h",
        0.0,
        1.0e7,
        "Scenario turnover guideline and engine hardware bounds",
        Target::State {
            read: |state| state.hardware.filter.flow_lph,
            write: |state, value| state.hardware.filter.flow_lph = value
        }
    ),
    startup!(light_preset, "preset ID"),
    startup!(heater_preset, "preset ID"),
    startup!(aeration_enabled, "boolean"),
    startup!(initial_adult_shrimp_count, "whole shrimp, 0–10000"),
    startup!(auto_stock_shrimp, "boolean"),
    state!(
        process_params.aob_vmax_mg_n_per_g_per_hour,
        "mg N/g active dry biomass/h",
        200.0,
        300.0,
        "Default process preset: routine-care cycling calibration"
    ),
    state!(
        process_params.nob_vmax_mg_n_per_g_per_hour,
        "mg N/g active dry biomass/h",
        56.0,
        84.0,
        "Default process preset: routine-care cycling calibration"
    ),
    state!(
        process_params.comammox_vmax_fraction,
        "fraction of AOB vmax",
        0.2,
        0.8,
        "Default process preset: Kits et al. 2017 and heuristic scaling"
    ),
    state!(
        process_params.plant_max_growth_rate_fast_stem_per_day,
        "1/day",
        0.04,
        0.15,
        "Default process preset: heuristic, Kasselmann 2003"
    ),
    state!(
        process_params.plant_max_growth_rate_root_rosette_per_day,
        "1/day",
        0.02,
        0.10,
        "Default process preset: heuristic, Kasselmann 2003"
    ),
    state!(
        process_params.plant_bicarbonate_efficiency_fast_stem,
        "fraction",
        0.0,
        1.0,
        "Default process preset: heuristic, Iversen et al. 2019 and Maberly & Madsen 2002"
    ),
    state!(
        process_params.plant_bicarbonate_efficiency_root_rosette,
        "fraction",
        0.0,
        1.0,
        "Default process preset: heuristic, Iversen et al. 2019 and Maberly & Madsen 2002"
    ),
    state!(
        process_params.substrate_cec_exchange_rate_per_hour,
        "1/h",
        0.0,
        0.5,
        "Default process preset: heuristic, aquasoil CEC ammonium exchange timescale"
    ),
    state!(
        process_params.substrate_cec_nh4_partition_l_per_l,
        "L/L",
        0.0,
        50.0,
        "Default process preset: heuristic, Rosenfeld 1979 and Okamura & Wada 1984"
    ),
    state!(
        process_params.substrate_cec_max_mg_n_per_l,
        "mg N/L",
        0.0,
        5000.0,
        "Default process preset: heuristic, Okamura & Wada 1984"
    ),
    state!(
        process_params.algae_max_growth_rate_per_day,
        "1/day",
        0.1,
        0.5,
        "Default process preset: Reynolds 2006 and Eppley 1972"
    ),
    state!(
        process_params.periphyton_max_growth_rate_per_day,
        "1/day",
        0.08,
        0.30,
        "Default process preset: heuristic, Borchardt 1996 and Stevenson et al. 1996"
    ),
    state!(
        process_params.shrimp_base_mortality_per_day,
        "1/day",
        0.0,
        1.0,
        "Default process preset: heuristic baseline daily mortality, probability bounds"
    ),
    state!(
        process_params.shrimp_stress_mortality_scale,
        "multiplier",
        0.0,
        1.0,
        "Default process preset: heuristic stress contribution to mortality"
    ),
    state!(
        shrimp_params.hatch_success_base,
        "fraction",
        0.0,
        1.0,
        "Neocaridina preset: heuristic hatch success ceiling"
    ),
    state!(
        shrimp_params.failed_molt_mortality_scale,
        "fraction",
        0.0,
        1.0,
        "Neocaridina preset: heuristic stage mortality after a failed molt"
    ),
    state!(
        shrimp_params.osmotic_acclimation_tau_days,
        "days",
        0.1,
        365.0,
        "Neocaridina preset: heuristic exponential ionic acclimation time constant"
    ),
    state!(
        shrimp_params.osmotic_shock_gh_scale_d,
        "°dGH",
        0.01,
        100.0,
        "Neocaridina preset: heuristic GH mismatch scale for acute osmotic shock"
    ),
    state!(
        shrimp_params.osmotic_shock_kh_scale_d,
        "°dKH",
        0.01,
        100.0,
        "Neocaridina preset: heuristic KH mismatch scale for acute osmotic shock"
    ),
    state!(
        shrimp_params.osmotic_shock_tds_scale_mg_per_l,
        "mg/L",
        1.0,
        10_000.0,
        "Neocaridina preset: heuristic 7-ion TDS mismatch scale for acute osmotic shock"
    ),
    state!(
        shrimp_params.osmotic_shock_deadband,
        "fraction",
        0.0,
        0.95,
        "Neocaridina preset: heuristic ionic mismatch threshold for acute osmotic shock"
    ),
    state!(
        shrimp_params.osmotic_stress_response_scale,
        "1/day",
        0.0,
        10.0,
        "Neocaridina preset: heuristic acute osmotic stress response scale"
    ),
    state!(
        shrimp_params.osmotic_molt_risk_weight,
        "fraction",
        0.0,
        1.0,
        "Neocaridina preset: heuristic acute osmotic molt-failure risk weight"
    ),
    state!(
        process_params.reaeration_kla_base,
        "1/h",
        0.0,
        1.0,
        "Default process preset: heuristic gas transfer coefficient"
    ),
    state!(
        process_params.aeration_kla_boost,
        "1/h",
        0.0,
        1.0,
        "Default process preset: heuristic additional aeration coefficient"
    ),
    numeric!(
        feed_grams,
        "g",
        0.0,
        100.0,
        "Feed action dose",
        Target::Schedule(0.02)
    ),
    numeric!(
        water_change_percent,
        "%",
        0.0,
        100.0,
        "Water change action dose",
        Target::Schedule(20.0)
    ),
    numeric!(
        water_change_interval_hours,
        "whole hours",
        1.0,
        u32::MAX as f64,
        "Water change repetition interval",
        Target::Schedule(168.0)
    ),
    Parameter {
        name: "water_change_source_profile_id",
        unit: "preset ID",
        bounds: None,
        provenance: "Water change replacement source-water preset ID",
        target: Target::ScheduleString,
    },
];

pub(super) fn find(name: &str) -> Result<&'static Parameter, ManifestError> {
    PARAMETERS
        .iter()
        .find(|parameter| parameter.name == name)
        .ok_or_else(|| ManifestError(format!("unknown parameter {name:?}")))
}

impl Parameter {
    fn number(&self, value: &Value) -> Result<f64, ManifestError> {
        let [min, max] = self.bounds.expect("numeric parameter bounds");
        value
            .as_f64()
            .filter(|value| {
                (min..=max).contains(value)
                    && (self.name != "water_change_interval_hours" || value.fract() == 0.0)
            })
            .ok_or_else(|| {
                ManifestError(format!(
                    "{} must be in {min}..={max} {}, got {value}",
                    self.name, self.unit
                ))
            })
    }

    pub(super) fn apply_startup(
        &self,
        overrides: &mut StartupOverrides,
        value: &Value,
    ) -> Result<(), ManifestError> {
        if value.is_null() {
            return Err(ManifestError(format!("{} cannot be null", self.name)));
        }
        match self.target {
            Target::Startup(set) => set(overrides, value.clone())
                .map_err(|error| ManifestError(format!("{}: {error}", self.name)))?,
            Target::NumericStartup { write, .. } => write(overrides, self.number(value)?),
            Target::State { .. } | Target::Schedule(_) => {
                self.number(value)?;
            }
            Target::ScheduleString => {
                if !value.is_string() {
                    return Err(ManifestError(format!("{} must be a string", self.name)));
                }
            }
        }
        Ok(())
    }

    pub(super) fn apply_state(
        &self,
        state: &mut TankState,
        value: &Value,
    ) -> Result<(), ManifestError> {
        if let Target::State { write, .. } = self.target {
            write(state, self.number(value)?);
        }
        Ok(())
    }

    pub(super) fn baseline(
        &self,
        overrides: &StartupOverrides,
        state: &TankState,
    ) -> Result<f64, ManifestError> {
        match self.target {
            Target::NumericStartup { read, .. } => Ok(read(overrides, state)),
            Target::State { read, .. } => Ok(read(state)),
            Target::Schedule(default) if self.name != "water_change_interval_hours" => Ok(default),
            _ => Err(ManifestError(format!(
                "{} requires a continuous numeric parameter for sensitivity",
                self.name
            ))),
        }
    }

    pub(super) fn schedule_value(&self, values: &Values) -> Result<f64, ManifestError> {
        let Target::Schedule(default) = self.target else {
            unreachable!("schedule parameter")
        };
        values
            .get(self.name)
            .map_or(Ok(default), |value| self.number(value))
    }

    pub(super) fn sensitivity_value(
        &self,
        baseline: f64,
        percent: f64,
    ) -> Result<f64, ManifestError> {
        let candidate = baseline * (1.0 + percent / 100.0);
        self.number(&Value::from(candidate))?;
        if candidate == baseline {
            return Err(ManifestError(format!(
                "{} perturbation does not change its baseline value",
                self.name
            )));
        }
        Ok(candidate)
    }
}
