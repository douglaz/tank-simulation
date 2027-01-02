use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tank_core::types::{
    check_all_ranges, format_param, legacy_total_param_to_mg_per_l,
    legacy_total_param_to_mg_per_m2, ParamMeta, RangeWarning, ShrimpRuntimeParams,
    NITRIFICATION_ALK_MEQ_PER_MG_N,
};
use tank_core::{ProcessParams, SimError, SourceWaterProfile};

/// Preset-level provenance metadata (describes the preset file as a whole).
///
/// `confidence` intentionally remains free-form so whole-file summaries can
/// use coarse labels such as `"high"` or `"medium"`. Per-parameter
/// `param_meta.*.confidence` uses the validated `ConfidenceLevel` enum.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Provenance {
    pub source_title: Option<String>,
    pub source_url: Option<String>,
    pub source_year: Option<u16>,
    pub confidence: Option<String>,
    pub notes: Option<String>,
}

fn empty_param_meta() -> ParamMeta {
    ParamMeta {
        unit: None,
        source: None,
        confidence: None,
        valid_range: None,
        notes: None,
    }
}

trait ParamMetaPreset {
    fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta>;
    fn lookup_param_value(&self, name: &str) -> Option<f64>;

    fn has_param_named(&self, name: &str) -> bool {
        self.lookup_param_value(name).is_some()
    }

    fn provenance_param_value(&self, name: &str) -> Option<f64> {
        self.lookup_param_value(name)
    }

    fn unknown_param_meta_keys(&self) -> Vec<&str> {
        self.param_meta_map()
            .keys()
            .filter(|name| !self.has_param_named(name))
            .map(String::as_str)
            .collect()
    }

    fn format_param(&self, name: &str) -> Option<String> {
        let meta = self.param_meta_map().get(name);
        let value = match meta {
            Some(_) => self.provenance_param_value(name)?,
            None => self.lookup_param_value(name)?,
        };
        Some(match meta {
            Some(meta) => format_param(name, value, meta),
            None => format_param(name, value, &empty_param_meta()),
        })
    }

    fn check_ranges(&self) -> Vec<RangeWarning> {
        check_all_ranges(self.param_meta_map(), &|name| {
            self.provenance_param_value(name)
        })
    }
}

fn validate_metadata(preset: &impl ParamMetaPreset) -> Result<(), String> {
    let unknown = preset.unknown_param_meta_keys();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "unknown param_meta entries: {}",
            unknown.join(", ")
        ))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceWaterPreset {
    pub id: String,
    pub name: String,
    pub temperature_c: f64,
    pub ammonia_mg_n_per_l: f64,
    pub nitrite_mg_n_per_l: f64,
    pub nitrate_mg_n_per_l: f64,
    pub phosphate_mg_p_per_l: f64,
    pub dic_mg_c_per_l: f64,
    pub doc_mg_c_per_l: f64,
    pub don_mg_n_per_l: f64,
    pub alkalinity_meq_per_l: f64,
    pub calcium_mg_per_l: f64,
    pub magnesium_mg_per_l: f64,
    pub sodium_mg_per_l: f64,
    pub potassium_mg_per_l: f64,
    pub bicarbonate_mg_per_l: f64,
    pub chloride_mg_per_l: f64,
    pub sulfate_mg_per_l: f64,
    pub provenance: Option<Provenance>,

    /// Per-parameter provenance metadata keyed by parameter name.
    /// Missing entries mean no provenance has been attached yet.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub param_meta: BTreeMap<String, ParamMeta>,
}

impl SourceWaterPreset {
    fn unknown_param_meta_keys(&self) -> Vec<&str> {
        ParamMetaPreset::unknown_param_meta_keys(self)
    }

    /// Look up a source-water parameter value by name. Returns `None` for
    /// unknown names.
    pub fn param_value(&self, name: &str) -> Option<f64> {
        ParamMetaPreset::lookup_param_value(self, name)
    }

    pub fn format_param(&self, name: &str) -> Option<String> {
        ParamMetaPreset::format_param(self, name)
    }

    /// Check all param_meta entries with valid_range against current values.
    /// Returns warnings for out-of-range values (never errors).
    pub fn check_ranges(&self) -> Vec<RangeWarning> {
        ParamMetaPreset::check_ranges(self)
    }

    /// Validates metadata and the runtime source-water limits.
    pub fn validate(&self) -> Result<(), String> {
        let unknown_param_meta_keys = self.unknown_param_meta_keys();
        if !unknown_param_meta_keys.is_empty() {
            return Err(format!(
                "unknown param_meta entries: {}",
                unknown_param_meta_keys.join(", ")
            ));
        }

        SourceWaterProfile::from(self).validate(&self.id).map_err(|err| {
            if let SimError::InvalidSourceProfile { field: "carbonate_derived_ph", value, .. } = err {
                format!("carbonate-derived pH {value} falls outside the calibrated source-water envelope")
            } else {
                err.to_string()
            }
        })
    }
}

impl From<&SourceWaterPreset> for SourceWaterProfile {
    fn from(preset: &SourceWaterPreset) -> Self {
        Self {
            temperature_c: preset.temperature_c,
            ammonia_mg_n_per_l: preset.ammonia_mg_n_per_l,
            nitrite_mg_n_per_l: preset.nitrite_mg_n_per_l,
            nitrate_mg_n_per_l: preset.nitrate_mg_n_per_l,
            phosphate_mg_p_per_l: preset.phosphate_mg_p_per_l,
            dic_mg_c_per_l: preset.dic_mg_c_per_l,
            doc_mg_c_per_l: preset.doc_mg_c_per_l,
            don_mg_n_per_l: preset.don_mg_n_per_l,
            alkalinity_meq_per_l: preset.alkalinity_meq_per_l,
            calcium_mg_per_l: preset.calcium_mg_per_l,
            magnesium_mg_per_l: preset.magnesium_mg_per_l,
            sodium_mg_per_l: preset.sodium_mg_per_l,
            potassium_mg_per_l: preset.potassium_mg_per_l,
            bicarbonate_mg_per_l: preset.bicarbonate_mg_per_l,
            chloride_mg_per_l: preset.chloride_mg_per_l,
            sulfate_mg_per_l: preset.sulfate_mg_per_l,
        }
    }
}

impl ParamMetaPreset for SourceWaterPreset {
    fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta> {
        &self.param_meta
    }

    fn lookup_param_value(&self, name: &str) -> Option<f64> {
        match name {
            "temperature_c" => Some(self.temperature_c),
            "ammonia_mg_n_per_l" => Some(self.ammonia_mg_n_per_l),
            "nitrite_mg_n_per_l" => Some(self.nitrite_mg_n_per_l),
            "nitrate_mg_n_per_l" => Some(self.nitrate_mg_n_per_l),
            "phosphate_mg_p_per_l" => Some(self.phosphate_mg_p_per_l),
            "dic_mg_c_per_l" => Some(self.dic_mg_c_per_l),
            "doc_mg_c_per_l" => Some(self.doc_mg_c_per_l),
            "don_mg_n_per_l" => Some(self.don_mg_n_per_l),
            "alkalinity_meq_per_l" => Some(self.alkalinity_meq_per_l),
            "calcium_mg_per_l" => Some(self.calcium_mg_per_l),
            "magnesium_mg_per_l" => Some(self.magnesium_mg_per_l),
            "sodium_mg_per_l" => Some(self.sodium_mg_per_l),
            "potassium_mg_per_l" => Some(self.potassium_mg_per_l),
            "bicarbonate_mg_per_l" => Some(self.bicarbonate_mg_per_l),
            "chloride_mg_per_l" => Some(self.chloride_mg_per_l),
            "sulfate_mg_per_l" => Some(self.sulfate_mg_per_l),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubstratePreset {
    pub id: String,
    pub name: String,
    pub depth_cm: f64,
    pub cation_exchange_capacity_index: f64,
    pub detritus_trapping_index: f64,
    pub colonizable_area_factor: f64,
    pub low_oxygen_tendency_index: f64,
    pub grazing_surface_index: f64,
    pub nutrient_charge_mg_n_total: f64,
    pub nutrient_charge_mg_p_total: f64,
    #[serde(default)]
    pub exchangeable_ammonia_mg_n_total: f64,
    #[serde(default)]
    pub exchange_acidity_meq_per_l: f64,
    #[serde(default)]
    pub exchange_bases_meq_per_l: f64,
    pub provenance: Option<Provenance>,

    /// Per-parameter provenance metadata keyed by parameter name.
    /// Missing entries mean no provenance has been attached yet.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub param_meta: BTreeMap<String, ParamMeta>,
}

impl SubstratePreset {
    fn unknown_param_meta_keys(&self) -> Vec<&str> {
        ParamMetaPreset::unknown_param_meta_keys(self)
    }

    /// Look up a substrate parameter value by name. Returns `None` for
    /// unknown names.
    pub fn param_value(&self, name: &str) -> Option<f64> {
        ParamMetaPreset::lookup_param_value(self, name)
    }

    pub fn format_param(&self, name: &str) -> Option<String> {
        ParamMetaPreset::format_param(self, name)
    }

    /// Check all param_meta entries with valid_range against current values.
    /// Returns warnings for out-of-range values (never errors).
    pub fn check_ranges(&self) -> Vec<RangeWarning> {
        ParamMetaPreset::check_ranges(self)
    }

    /// Validates that all substrate fields are finite and non-negative.
    pub fn validate(&self) -> Result<(), String> {
        let unknown_param_meta_keys = self.unknown_param_meta_keys();
        if !unknown_param_meta_keys.is_empty() {
            return Err(format!(
                "unknown param_meta entries: {}",
                unknown_param_meta_keys.join(", ")
            ));
        }

        let fields: &[(&str, f64)] = &[
            ("depth_cm", self.depth_cm),
            (
                "exchange_acidity_meq_per_l",
                self.exchange_acidity_meq_per_l,
            ),
            ("exchange_bases_meq_per_l", self.exchange_bases_meq_per_l),
            (
                "cation_exchange_capacity_index",
                self.cation_exchange_capacity_index,
            ),
            ("detritus_trapping_index", self.detritus_trapping_index),
            ("colonizable_area_factor", self.colonizable_area_factor),
            ("low_oxygen_tendency_index", self.low_oxygen_tendency_index),
            ("grazing_surface_index", self.grazing_surface_index),
            (
                "nutrient_charge_mg_n_total",
                self.nutrient_charge_mg_n_total,
            ),
            (
                "nutrient_charge_mg_p_total",
                self.nutrient_charge_mg_p_total,
            ),
            (
                "exchangeable_ammonia_mg_n_total",
                self.exchangeable_ammonia_mg_n_total,
            ),
        ];
        for (name, value) in fields {
            if !value.is_finite() {
                return Err(format!("field `{name}` must be finite, got {value}"));
            }
            if *value < 0.0 {
                return Err(format!("field `{name}` must be non-negative, got {value}"));
            }
        }
        Ok(())
    }
}

impl ParamMetaPreset for SubstratePreset {
    fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta> {
        &self.param_meta
    }

    fn lookup_param_value(&self, name: &str) -> Option<f64> {
        match name {
            "depth_cm" => Some(self.depth_cm),
            "exchange_acidity_meq_per_l" => Some(self.exchange_acidity_meq_per_l),
            "exchange_bases_meq_per_l" => Some(self.exchange_bases_meq_per_l),
            "cation_exchange_capacity_index" => Some(self.cation_exchange_capacity_index),
            "detritus_trapping_index" => Some(self.detritus_trapping_index),
            "colonizable_area_factor" => Some(self.colonizable_area_factor),
            "low_oxygen_tendency_index" => Some(self.low_oxygen_tendency_index),
            "grazing_surface_index" => Some(self.grazing_surface_index),
            "nutrient_charge_mg_n_total" => Some(self.nutrient_charge_mg_n_total),
            "nutrient_charge_mg_p_total" => Some(self.nutrient_charge_mg_p_total),
            "exchangeable_ammonia_mg_n_total" => Some(self.exchangeable_ammonia_mg_n_total),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlantPreset {
    pub id: String,
    pub name: String,
    pub guild: String,
    pub growth_rate_index: f64,
    pub water_column_uptake_bias: f64,
    pub substrate_uptake_bias: f64,
    pub provenance: Option<Provenance>,

    /// Per-parameter provenance metadata keyed by parameter name.
    /// Missing entries mean no provenance has been attached yet.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub param_meta: BTreeMap<String, ParamMeta>,
}

impl PlantPreset {
    fn unknown_param_meta_keys(&self) -> Vec<&str> {
        ParamMetaPreset::unknown_param_meta_keys(self)
    }

    /// Look up a plant parameter value by name. Returns `None` for unknown
    /// names.
    pub fn param_value(&self, name: &str) -> Option<f64> {
        ParamMetaPreset::lookup_param_value(self, name)
    }

    pub fn format_param(&self, name: &str) -> Option<String> {
        ParamMetaPreset::format_param(self, name)
    }

    /// Check all param_meta entries with valid_range against current values.
    /// Returns warnings for out-of-range values (never errors).
    pub fn check_ranges(&self) -> Vec<RangeWarning> {
        ParamMetaPreset::check_ranges(self)
    }

    /// Validates that all plant fields are finite and non-negative.
    pub fn validate(&self) -> Result<(), String> {
        let unknown_param_meta_keys = self.unknown_param_meta_keys();
        if !unknown_param_meta_keys.is_empty() {
            return Err(format!(
                "unknown param_meta entries: {}",
                unknown_param_meta_keys.join(", ")
            ));
        }

        let fields: &[(&str, f64)] = &[
            ("growth_rate_index", self.growth_rate_index),
            ("water_column_uptake_bias", self.water_column_uptake_bias),
            ("substrate_uptake_bias", self.substrate_uptake_bias),
        ];
        for (name, value) in fields {
            if !value.is_finite() {
                return Err(format!("field `{name}` must be finite, got {value}"));
            }
            if *value < 0.0 {
                return Err(format!("field `{name}` must be non-negative, got {value}"));
            }
        }
        Ok(())
    }
}

impl ParamMetaPreset for PlantPreset {
    fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta> {
        &self.param_meta
    }

    fn lookup_param_value(&self, name: &str) -> Option<f64> {
        match name {
            "growth_rate_index" => Some(self.growth_rate_index),
            "water_column_uptake_bias" => Some(self.water_column_uptake_bias),
            "substrate_uptake_bias" => Some(self.substrate_uptake_bias),
            _ => None,
        }
    }
}

// The preset schema, overrides and metadata lookup use the same field list.
macro_rules! shrimp_preset {
    (
        required { $( $(#[$required_attr:meta])* $required:ident: $required_type:ty, )* }
        optional { $( $optional:ident: $optional_type:ty, )* }
    ) => {
        #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
        pub struct ShrimpPreset {
            pub id: String,
            pub name: String,
            pub species: String,
            #[serde(default)]
            pub saltwater_development: bool,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub no_hatch_from_c: Option<f64>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub high_temp_repro_shoulder: Option<f64>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub egg_days_at_c: Option<[[f64; 2]; 3]>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub juvenile_days_at_c: Option<[[f64; 2]; 3]>,
            $( $(#[$required_attr])* pub $required: $required_type, )*
            $( #[serde(default)] pub $optional: Option<$optional_type>, )*
            pub provenance: Option<Provenance>,
            #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
            pub param_meta: BTreeMap<String, ParamMeta>,
        }

        impl ShrimpPreset {
            pub fn runtime_params(&self, legacy_total_maturation_days: f64) -> ShrimpRuntimeParams {
                self.resolve_params(Some(legacy_total_maturation_days))
            }

            fn resolve_params(&self, legacy_total: Option<f64>) -> ShrimpRuntimeParams {
                let mut params = ShrimpRuntimeParams {
                    species_id: self.id.clone(),
                    species_name: self.name.clone(),
                    saltwater_development: self.saltwater_development,
                    no_hatch_from_c: self.no_hatch_from_c,
                    high_temp_repro_shoulder: self.high_temp_repro_shoulder,
                    egg_days_at_c: self.egg_days_at_c,
                    juvenile_days_at_c: self.juvenile_days_at_c,
                    $( $required: self.$required, )*
                    ..ShrimpRuntimeParams::default()
                };
                if let Some(days) = legacy_total {
                    params.apply_legacy_total_maturation_days(days);
                }
                $(
                    if let Some(value) = self.$optional {
                        params.$optional = value;
                    }
                )*
                params
            }
        }

        impl ParamMetaPreset for ShrimpPreset {
            fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta> {
                &self.param_meta
            }

            fn lookup_param_value(&self, name: &str) -> Option<f64> {
                match name {
                    "no_hatch_from_c" => self.no_hatch_from_c,
                    "high_temp_repro_shoulder" => self.high_temp_repro_shoulder,
                    "egg_days_at_c" => self.egg_days_at_c.map(|[[_, days], ..]| days),
                    "juvenile_days_at_c" => self.juvenile_days_at_c.map(|[[_, days], ..]| days),
                    $( stringify!($required) => Some(f64::from(self.$required)), )*
                    $( stringify!($optional) => Some(f64::from(self.$optional
                        .unwrap_or_else(|| ShrimpRuntimeParams::default().$optional))), )*
                    _ => None,
                }
            }
        }
    };
}

shrimp_preset! {
    required {
        optimal_temp_min_c: f64,
        optimal_temp_max_c: f64,
        gh_min_d: f64,
        gh_max_d: f64,
    #[serde(default = "default_shrimp_base_spawn_rate")]
        base_spawn_rate: f64,
    #[serde(default = "default_shrimp_egg_duration_days")]
        egg_duration_days: u32,
    #[serde(default = "default_shrimp_hatch_success_base")]
        hatch_success_base: f64,
    #[serde(default = "default_shrimp_juvenile_sensitivity")]
        juvenile_sensitivity: f64,
    #[serde(default = "default_shrimp_high_temp_repro_penalty_start")]
        high_temp_repro_penalty_start_c: f64,
    #[serde(default = "default_shrimp_high_temp_repro_penalty_full")]
        high_temp_repro_penalty_full_c: f64,
    }
    optional {
        base_mortality_factor: f64,
        ph_min: f64,
        ph_max: f64,
        kh_min_d: f64,
        kh_max_d: f64,
        adult_mass_g: f64,
        mature_mass_g: f64,
        sub_adult_mass_g: f64,
        juvenile_mass_g: f64,
        low_temp_repro_ramp_width_c: f64,
        body_nitrogen_mg_per_g_wet_mass: f64,
        body_carbon_mg_per_g_wet_mass: f64,
        body_phosphorus_mg_per_g_wet_mass: f64,
        juvenile_to_subadult_days: f64,
        subadult_to_adult_days: f64,
        juvenile_maturation_condition_threshold: f64,
        subadult_maturation_condition_threshold: f64,
        base_molt_interval_days: f64,
        failed_molt_mortality_scale: f64,
        failed_molt_accum_increase_per_failed_stage: f64,
        failed_molt_accum_recovery_per_successful_stage: f64,
        failed_molt_stress_blend: f64,
        sub_adult_sensitivity: f64,
        base_clutch_size: u32,
        min_clutch_condition: f64,
        ca_min_mg_per_l: f64,
        mg_min_mg_per_l: f64,
        molt_reserve_fraction: f64,
        molt_reserve_factor_floor: f64,
        molt_condition_weight: f64,
        molt_reserve_weight: f64,
        molt_failure_poor_condition_threshold: f64,
        molt_failure_instability_threshold: f64,
        temp_condition_low_divisor_c: f64,
        temp_condition_high_divisor_c: f64,
        temp_condition_min_factor: f64,
        molt_stress_warning_threshold: f64,
        molt_stress_mortality_threshold: f64,
        molt_stress_mineral_gh_weight: f64,
        molt_stress_mineral_ca_weight: f64,
        molt_stress_mineral_mg_weight: f64,
        molt_stress_pressure_mineral_weight: f64,
        molt_stress_pressure_instability_weight: f64,
        molt_stress_pressure_condition_weight: f64,
        molt_stress_condition_midpoint: f64,
        molt_stress_pressure_thermal_weight: f64,
        molt_stress_thermal_cap: f64,
        molt_stress_pressure_hourly_weight: f64,
        molt_stress_rise_smoothing: f64,
        molt_stress_decay_smoothing: f64,
        molt_gh_excess_penalty_divisor: f64,
        molt_mineral_factor_floor: f64,
        juvenile_molt_interval_days: f64,
        sub_adult_molt_interval_days: f64,
        molt_success_threshold: f64,
        critical_molt_gh_ratio: f64,
        chloride_protection_factor: f64,
        nh3_stress_threshold_mg_n_per_l: f64,
        nh3_stress_response_scale: f64,
        condition_do_reference_mg_l: f64,
        condition_nh3_sensitivity: f64,
        condition_nitrite_sensitivity: f64,
        condition_hourly_stress_penalty_weight: f64,
        density_repro_threshold_per_l: f64,
        density_repro_half_suppression_per_l: f64,
        hatchling_loss_cm2_per_day: f64,
        tan_repro_threshold_mg_n_per_l: f64,
        tan_repro_full_suppression_mg_n_per_l: f64,
        no2_repro_threshold_mg_n_per_l: f64,
        no2_repro_full_suppression_mg_n_per_l: f64,
        egg_drop_temp_swing_c: f64,
        egg_drop_instability_threshold: f64,
        egg_drop_max_probability: f64,
        egg_oxygen_reference_mg_l: f64,
        reproductive_readiness_smoothing: f64,
        full_clutch_condition_threshold: f64,
        instability_temp_swing_c: f64,
        instability_ph_swing: f64,
        instability_gh_swing_d: f64,
        instability_do_swing_mg_l: f64,
        instability_rise_smoothing: f64,
        instability_decay_smoothing: f64,
        osmotic_acclimation_tau_days: f64,
        osmotic_shock_gh_scale_d: f64,
        osmotic_shock_kh_scale_d: f64,
        osmotic_shock_tds_scale_mg_per_l: f64,
        osmotic_shock_deadband: f64,
        osmotic_stress_response_scale: f64,
        osmotic_molt_risk_weight: f64,
    }
}

impl ShrimpPreset {
    /// Look up a shrimp parameter value by name. Returns `None` for unknown
    /// names. Optional preset fields fall back to the runtime defaults used by
    /// `ShrimpRuntimeParams` so provenance on those defaults stays visible.
    pub fn param_value(&self, name: &str) -> Option<f64> {
        ParamMetaPreset::lookup_param_value(self, name)
    }

    pub fn format_param(&self, name: &str) -> Option<String> {
        ParamMetaPreset::format_param(self, name)
    }

    /// Check all param_meta entries with valid_range against current values.
    /// Returns warnings for out-of-range values (never errors).
    pub fn check_ranges(&self) -> Vec<RangeWarning> {
        ParamMetaPreset::check_ranges(self)
    }

    /// Validate metadata and the runtime shrimp parameters.
    pub fn validate(&self) -> Result<(), String> {
        validate_metadata(self)?;
        tank_core::invariants::validate_shrimp_runtime_params(&self.resolve_params(None))
            .map_err(|error| error.to_string())
    }
}

macro_rules! process_preset {
    ($( $(#[$attr:meta])* $field:ident, )*) => {
        #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
        pub struct ProcessParamsPreset {
            pub id: String,
            pub name: String,
            $( $(#[$attr])* pub $field: f64, )*
            pub provenance: Option<Provenance>,
            #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
            pub param_meta: BTreeMap<String, ParamMeta>,
        }

        impl From<&ProcessParamsPreset> for ProcessParams {
            fn from(preset: &ProcessParamsPreset) -> Self {
                let defaults = Self::default();
                Self {
                    $( $field: preset.$field, )*
                    base_extinction_coeff_per_cm: defaults.base_extinction_coeff_per_cm,
                    algae_extinction_coeff_per_cm_per_g_l: defaults.algae_extinction_coeff_per_cm_per_g_l,
                    doc_extinction_coeff_per_cm_per_mg_c_l: defaults.doc_extinction_coeff_per_cm_per_mg_c_l,
                    detritus_extinction_coeff_per_cm_per_g_l: defaults.detritus_extinction_coeff_per_cm_per_g_l,
                    nitrifier_base_density_g_per_cm2: defaults.nitrifier_base_density_g_per_cm2,
                }
            }
        }

        impl ParamMetaPreset for ProcessParamsPreset {
            fn param_meta_map(&self) -> &BTreeMap<String, ParamMeta> {
                &self.param_meta
            }

            fn lookup_param_value(&self, name: &str) -> Option<f64> {
                match name {
                    $( stringify!($field) => Some(self.$field), )*
                    _ => None,
                }
            }
        }
    };
}

process_preset! {
    mineralization_rate_per_day,
    nitrification_vmax,
    reaeration_kla_base,
    aeration_kla_boost,
    background_bod_mg_o2_per_g_biomass_per_hour,
    plant_photosynthesis_o2_mg_per_g_per_hour,
    respiration_dic_rate_mg_c_per_g_per_hour,
    photosynthesis_dic_rate_mg_c_per_g_per_hour,
    k_surface_w_per_m2_k,
    k_wall_w_per_m2_k,

    // Nitrogen cycle: feed leaching
    #[serde(default = "default_feed_leach_rate")]
    feed_leach_rate_per_hour,
    #[serde(default = "default_fine_detritus_dissolution_rate")]
    fine_detritus_dissolution_rate_per_hour,
    #[serde(default = "default_litter_dissolution_rate")]
    litter_dissolution_rate_per_hour,
    #[serde(default = "default_body_dissolution_rate")]
    body_dissolution_rate_per_hour,
    #[serde(default = "default_drifting_crumb_share")]
    drifting_crumb_share,
    #[serde(default = "default_feed_n_to_c_ratio")]
    feed_n_to_c_ratio,
    #[serde(default = "default_feed_phosphorus_mg_per_g")]
    feed_phosphorus_mg_per_g,

    // Decomposer mineralization
    #[serde(default = "default_decomposer_vmax")]
    decomposer_vmax_per_hour,
    #[serde(default = "default_decomposer_k_doc", alias = "decomposer_k_doc_mg")]
    decomposer_k_doc_mg_c_per_l,
    #[serde(default = "default_decomposer_k_do", alias = "decomposer_k_do_mg")]
    decomposer_k_do_mg_per_l,
    #[serde(default = "default_decomposer_growth_yield")]
    decomposer_growth_yield,
    #[serde(default = "default_decomposer_decay_rate")]
    decomposer_decay_rate_per_hour,

    // AOB kinetics
    #[serde(default = "default_aob_vmax")]
    aob_vmax_mg_n_per_g_per_hour,
    #[serde(default = "default_aob_k_tan", alias = "aob_k_tan_mg_n_per_l")]
    aob_k_tan_mg_n_per_l,
    #[serde(default = "default_aob_k_do", alias = "aob_k_do_mg")]
    aob_k_do_mg_per_l,
    #[serde(default = "default_aob_growth_yield")]
    aob_growth_yield,
    #[serde(default = "default_aob_decay_rate")]
    aob_decay_rate_per_hour,

    // NOB kinetics
    #[serde(default = "default_nob_vmax")]
    nob_vmax_mg_n_per_g_per_hour,
    #[serde(default = "default_nob_k_nitrite", alias = "nob_k_nitrite_mg")]
    nob_k_nitrite_mg_n_per_l,
    #[serde(default = "default_nob_k_do", alias = "nob_k_do_mg")]
    nob_k_do_mg_per_l,
    #[serde(default = "default_nob_growth_yield")]
    nob_growth_yield,
    #[serde(default = "default_nob_decay_rate")]
    nob_decay_rate_per_hour,

    // Comammox kinetics
    #[serde(default = "default_comammox_vmax_fraction")]
    comammox_vmax_fraction,
    #[serde(default = "default_comammox_k_tan", alias = "comammox_k_tan_mg")]
    comammox_k_tan_mg_n_per_l,
    #[serde(default = "default_comammox_k_do", alias = "comammox_k_do_mg")]
    comammox_k_do_mg_per_l,
    #[serde(default = "default_comammox_growth_yield")]
    comammox_growth_yield,
    #[serde(default = "default_comammox_decay_rate")]
    comammox_decay_rate_per_hour,

    // Denitrification kinetics
    #[serde(default = "default_denitrification_vmax")]
    denitrification_vmax_mg_n_per_l_per_hour,
    #[serde(default = "default_denitrification_k_no3")]
    denitrification_k_no3_mg_n_per_l,
    #[serde(default = "default_denitrification_k_doc")]
    denitrification_k_doc_mg_c_per_l,
    #[serde(default = "default_denitrification_pore_water_mixing_factor")]
    denitrification_pore_water_mixing_factor,
    #[serde(default = "default_denitrification_activity_maturation_days")]
    denitrification_activity_maturation_days,

    // Root-zone oxygenation (radial oxygen loss)
    #[serde(default = "default_rol_rate_cm_per_g")]
    rol_rate_cm_per_g,

    // Substrate CEC / ammonium exchange
    #[serde(default = "default_substrate_cec_exchange_rate_per_hour")]
    substrate_cec_exchange_rate_per_hour,
    #[serde(default = "default_substrate_cec_nh4_partition_l_per_l")]
    substrate_cec_nh4_partition_l_per_l,
    #[serde(default = "default_substrate_cec_max_mg_n_per_l")]
    substrate_cec_max_mg_n_per_l,

    // Stoichiometric constants
    #[serde(default = "default_o2_per_mg_n")]
    o2_per_mg_n_nitrified,
    #[serde(default = "default_alk_per_mg_n")]
    alkalinity_meq_per_mg_n_nitrified,

    #[serde(default = "default_plant_max_growth_fast_stem")]
    plant_max_growth_rate_fast_stem_per_day,
    #[serde(default = "default_plant_max_growth_root_rosette")]
    plant_max_growth_rate_root_rosette_per_day,
    #[serde(default = "default_plant_respiration_fraction")]
    plant_respiration_fraction_per_day,
    #[serde(default = "default_plant_senescence_fraction")]
    plant_senescence_fraction_per_day,
    #[serde(default = "default_plant_health_response", alias = "plant_health_recovery_per_day")]
    plant_health_response_per_day,
    #[serde(default = "default_plant_half_sat_n")]
    plant_half_saturation_n_mg_n_per_l,
    #[serde(default = "default_plant_half_sat_p")]
    plant_half_saturation_p_mg_p_per_l,
    #[serde(default = "default_plant_half_sat_c")]
    plant_half_saturation_c_mg_c_per_l,
    #[serde(default = "default_plant_bicarbonate_efficiency_fast_stem")]
    plant_bicarbonate_efficiency_fast_stem,
    #[serde(default = "default_plant_bicarbonate_efficiency_root_rosette")]
    plant_bicarbonate_efficiency_root_rosette,
    #[serde(default = "default_plant_half_sat_n_substrate")]
    plant_half_saturation_n_substrate_mg_n_per_m2,
    #[serde(default = "default_plant_half_sat_p_substrate")]
    plant_half_saturation_p_substrate_mg_p_per_m2,
    #[serde(default = "default_plant_light_half_sat")]
    plant_light_half_saturation,
    #[serde(default = "default_plant_temp_optimum")]
    plant_temp_optimum_c,
    #[serde(default = "default_plant_temp_sigma")]
    plant_temp_sigma_c,
    #[serde(default = "default_plant_crowding_biomass")]
    plant_crowding_biomass_g_per_m2,

    #[serde(default = "default_algae_max_growth")]
    algae_max_growth_rate_per_day,
    #[serde(default = "default_periphyton_max_growth")]
    periphyton_max_growth_rate_per_day,
    #[serde(default = "default_algae_respiration_fraction")]
    algae_respiration_fraction_per_day,
    #[serde(
        default = "default_algae_half_sat_n",
        alias = "algae_half_saturation_n_mg_total"
    )]
    algae_half_saturation_n_mg_n_per_l,
    #[serde(
        default = "default_algae_half_sat_p",
        alias = "algae_half_saturation_p_mg_total"
    )]
    algae_half_saturation_p_mg_p_per_l,
    #[serde(default = "default_algae_light_half_sat")]
    algae_light_half_saturation,
    #[serde(default = "default_algae_temp_optimum")]
    algae_temp_optimum_c,
    #[serde(default = "default_algae_temp_sigma")]
    algae_temp_sigma_c,
    #[serde(default = "default_periphyton_capacity")]
    periphyton_capacity_g_per_m2,
    #[serde(default = "default_algae_bloom_threshold")]
    algae_bloom_threshold_g_per_l,
    #[serde(default = "default_algae_nuisance_biomass")]
    algae_nuisance_biomass_g_per_m2,

    // -- Shrimp dynamics --
    #[serde(default = "default_shrimp_base_mortality")]
    shrimp_base_mortality_per_day,
    #[serde(default = "default_shrimp_stress_mortality_scale")]
    shrimp_stress_mortality_scale,
    #[serde(default = "default_shrimp_juvenile_maturation_days")]
    shrimp_juvenile_maturation_days,
    #[serde(default = "default_shrimp_periphyton_grazing")]
    shrimp_periphyton_grazing_g_per_shrimp_per_day,
    #[serde(default = "default_shrimp_condition_smoothing")]
    shrimp_condition_smoothing,
    #[serde(default = "default_shrimp_assimilation_efficiency")]
    shrimp_assimilation_efficiency,
    #[serde(default = "default_litter_worth")]
    litter_worth,
    #[serde(default = "default_feces_worth")]
    feces_worth,
    #[serde(default = "default_shrimp_most_food")]
    shrimp_most_food_mg_per_day,
    #[serde(default = "default_shrimp_scarce_nutrient_kept")]
    shrimp_scarce_nutrient_kept,
    #[serde(default = "default_shrimp_respiration_fraction")]
    shrimp_respiration_fraction_of_assimilated,
    #[serde(default = "default_shrimp_excretion_fraction")]
    shrimp_excretion_fraction_of_assimilated,
    #[serde(default = "default_shrimp_growth_fraction")]
    shrimp_growth_fraction_of_assimilated,
    #[serde(default = "default_shrimp_o2_per_mg_c_respired")]
    shrimp_o2_per_mg_c_respired,

    #[serde(default = "default_death_biomass_to_detritus_fraction")]
    death_biomass_to_detritus_fraction,

    // -- Microfauna turnover --
    #[serde(default = "default_microfauna_mineralization_boost")]
    microfauna_mineralization_boost,
    #[serde(default = "default_microfauna_periphyton_consumption")]
    microfauna_periphyton_consumption,
    #[serde(default = "default_microfauna_population_smoothing")]
    microfauna_population_smoothing,
    #[serde(default = "default_microfauna_shrimp_pressure_threshold")]
    microfauna_shrimp_pressure_threshold,

    #[serde(default = "default_microfauna_assimilation_efficiency")]
    microfauna_assimilation_efficiency,
    #[serde(default = "default_microfauna_respiration_fraction")]
    microfauna_respiration_fraction_of_assimilated,
    #[serde(default = "default_microfauna_excretion_fraction")]
    microfauna_excretion_fraction_of_assimilated,
    #[serde(default = "default_microfauna_growth_fraction")]
    microfauna_growth_fraction_of_assimilated,
}

impl ProcessParamsPreset {
    /// Look up a parameter value by name. Returns `None` for unknown names.
    pub fn param_value(&self, name: &str) -> Option<f64> {
        ParamMetaPreset::lookup_param_value(self, name)
    }

    pub fn format_param(&self, name: &str) -> Option<String> {
        ParamMetaPreset::format_param(self, name)
    }

    /// Check all param_meta entries with valid_range against current values.
    /// Returns warnings for out-of-range values (never errors).
    pub fn check_ranges(&self) -> Vec<RangeWarning> {
        ParamMetaPreset::check_ranges(self)
    }
}

fn default_feed_leach_rate() -> f64 {
    0.12
}
fn default_fine_detritus_dissolution_rate() -> f64 {
    0.08
}
fn default_litter_dissolution_rate() -> f64 {
    ProcessParams::default().litter_dissolution_rate_per_hour
}
fn default_body_dissolution_rate() -> f64 {
    ProcessParams::default().body_dissolution_rate_per_hour
}
fn default_drifting_crumb_share() -> f64 {
    ProcessParams::default().drifting_crumb_share
}
fn default_litter_worth() -> f64 {
    ProcessParams::default().litter_worth
}
fn default_feces_worth() -> f64 {
    ProcessParams::default().feces_worth
}
fn default_shrimp_most_food() -> f64 {
    ProcessParams::default().shrimp_most_food_mg_per_day
}
fn default_shrimp_scarce_nutrient_kept() -> f64 {
    ProcessParams::default().shrimp_scarce_nutrient_kept
}
fn default_feed_phosphorus_mg_per_g() -> f64 {
    tank_core::DEFAULT_FEED_PHOSPHORUS_MG_PER_G
}

fn default_feed_n_to_c_ratio() -> f64 {
    0.16
}
fn default_decomposer_vmax() -> f64 {
    0.02
}
fn default_decomposer_k_doc() -> f64 {
    3.0
}
fn default_decomposer_k_do() -> f64 {
    0.5
}
fn default_decomposer_growth_yield() -> f64 {
    0.3
}
fn default_decomposer_decay_rate() -> f64 {
    0.002
}
fn default_aob_vmax() -> f64 {
    ProcessParams::default().aob_vmax_mg_n_per_g_per_hour
}
fn default_aob_k_tan() -> f64 {
    ProcessParams::default().aob_k_tan_mg_n_per_l
}
fn default_aob_k_do() -> f64 {
    ProcessParams::default().aob_k_do_mg_per_l
}
fn default_aob_growth_yield() -> f64 {
    ProcessParams::default().aob_growth_yield
}
fn default_aob_decay_rate() -> f64 {
    ProcessParams::default().aob_decay_rate_per_hour
}
fn default_nob_vmax() -> f64 {
    ProcessParams::default().nob_vmax_mg_n_per_g_per_hour
}
fn default_nob_k_nitrite() -> f64 {
    ProcessParams::default().nob_k_nitrite_mg_n_per_l
}
fn default_nob_k_do() -> f64 {
    ProcessParams::default().nob_k_do_mg_per_l
}
fn default_nob_growth_yield() -> f64 {
    ProcessParams::default().nob_growth_yield
}
fn default_nob_decay_rate() -> f64 {
    ProcessParams::default().nob_decay_rate_per_hour
}
fn default_comammox_vmax_fraction() -> f64 {
    ProcessParams::default().comammox_vmax_fraction
}
fn default_comammox_k_tan() -> f64 {
    ProcessParams::default().comammox_k_tan_mg_n_per_l
}
fn default_comammox_k_do() -> f64 {
    ProcessParams::default().comammox_k_do_mg_per_l
}
fn default_comammox_growth_yield() -> f64 {
    ProcessParams::default().comammox_growth_yield
}
fn default_comammox_decay_rate() -> f64 {
    ProcessParams::default().comammox_decay_rate_per_hour
}
fn default_denitrification_vmax() -> f64 {
    0.1
}
fn default_denitrification_k_no3() -> f64 {
    2.0
}
fn default_denitrification_k_doc() -> f64 {
    5.0
}
fn default_denitrification_pore_water_mixing_factor() -> f64 {
    0.5
}
fn default_denitrification_activity_maturation_days() -> f64 {
    60.0
}
fn default_rol_rate_cm_per_g() -> f64 {
    0.15
}
fn default_o2_per_mg_n() -> f64 {
    4.57
}
fn default_alk_per_mg_n() -> f64 {
    NITRIFICATION_ALK_MEQ_PER_MG_N
}
fn default_plant_max_growth_fast_stem() -> f64 {
    0.08
}
fn default_plant_max_growth_root_rosette() -> f64 {
    0.06
}
fn default_plant_respiration_fraction() -> f64 {
    ProcessParams::default().plant_respiration_fraction_per_day
}
fn default_plant_senescence_fraction() -> f64 {
    0.005
}
fn default_plant_health_response() -> f64 {
    ProcessParams::default().plant_health_response_per_day
}
fn default_plant_half_sat_n() -> f64 {
    0.4
}
fn default_plant_half_sat_p() -> f64 {
    0.06
}
fn default_plant_half_sat_c() -> f64 {
    1.0
}
fn default_plant_bicarbonate_efficiency_fast_stem() -> f64 {
    ProcessParams::default().plant_bicarbonate_efficiency_fast_stem
}
fn default_plant_bicarbonate_efficiency_root_rosette() -> f64 {
    ProcessParams::default().plant_bicarbonate_efficiency_root_rosette
}
fn default_substrate_cec_exchange_rate_per_hour() -> f64 {
    ProcessParams::default().substrate_cec_exchange_rate_per_hour
}
fn default_substrate_cec_nh4_partition_l_per_l() -> f64 {
    ProcessParams::default().substrate_cec_nh4_partition_l_per_l
}
fn default_substrate_cec_max_mg_n_per_l() -> f64 {
    ProcessParams::default().substrate_cec_max_mg_n_per_l
}
fn default_plant_half_sat_n_substrate() -> f64 {
    80.0
}
fn default_plant_half_sat_p_substrate() -> f64 {
    12.0
}
fn default_plant_light_half_sat() -> f64 {
    0.45
}
fn default_plant_temp_optimum() -> f64 {
    25.0
}
fn default_plant_temp_sigma() -> f64 {
    7.0
}
fn default_plant_crowding_biomass() -> f64 {
    250.0
}
fn default_algae_max_growth() -> f64 {
    0.2
}
fn default_periphyton_max_growth() -> f64 {
    ProcessParams::default().periphyton_max_growth_rate_per_day
}
fn default_algae_respiration_fraction() -> f64 {
    0.03
}
fn default_algae_half_sat_n() -> f64 {
    0.25
}
fn default_algae_half_sat_p() -> f64 {
    0.04
}
fn default_algae_light_half_sat() -> f64 {
    0.35
}
fn default_algae_temp_optimum() -> f64 {
    27.0
}
fn default_algae_temp_sigma() -> f64 {
    8.0
}
fn default_periphyton_capacity() -> f64 {
    6.0
}
fn default_algae_bloom_threshold() -> f64 {
    0.08
}
fn default_algae_nuisance_biomass() -> f64 {
    10.0
}

fn default_shrimp_base_spawn_rate() -> f64 {
    0.15
}
fn default_shrimp_egg_duration_days() -> u32 {
    21
}
fn default_shrimp_hatch_success_base() -> f64 {
    0.7
}
fn default_shrimp_juvenile_sensitivity() -> f64 {
    1.5
}
fn default_shrimp_high_temp_repro_penalty_start() -> f64 {
    28.0
}
fn default_shrimp_high_temp_repro_penalty_full() -> f64 {
    33.0
}

fn default_shrimp_base_mortality() -> f64 {
    0.002
}
fn default_shrimp_stress_mortality_scale() -> f64 {
    0.15
}
fn default_shrimp_juvenile_maturation_days() -> f64 {
    ProcessParams::default().shrimp_juvenile_maturation_days
}
fn default_shrimp_periphyton_grazing() -> f64 {
    ProcessParams::default().shrimp_periphyton_grazing_g_per_shrimp_per_day
}
fn default_shrimp_condition_smoothing() -> f64 {
    0.15
}
fn default_shrimp_assimilation_efficiency() -> f64 {
    0.50
}
fn default_shrimp_respiration_fraction() -> f64 {
    0.70
}
fn default_shrimp_excretion_fraction() -> f64 {
    0.10
}
fn default_shrimp_growth_fraction() -> f64 {
    0.20
}
fn default_shrimp_o2_per_mg_c_respired() -> f64 {
    2.67
}
fn default_death_biomass_to_detritus_fraction() -> f64 {
    1.0
}
fn default_microfauna_mineralization_boost() -> f64 {
    0.15
}
fn default_microfauna_periphyton_consumption() -> f64 {
    0.02
}
fn default_microfauna_population_smoothing() -> f64 {
    0.1
}
fn default_microfauna_shrimp_pressure_threshold() -> f64 {
    3.0
}
fn default_microfauna_assimilation_efficiency() -> f64 {
    0.50
}
fn default_microfauna_respiration_fraction() -> f64 {
    0.70
}
fn default_microfauna_excretion_fraction() -> f64 {
    0.10
}
fn default_microfauna_growth_fraction() -> f64 {
    0.20
}

pub(crate) fn parse_process_params_preset(
    raw: &str,
) -> Result<ProcessParamsPreset, toml::de::Error> {
    let mut value: toml::Value = toml::from_str(raw)?;
    normalize_legacy_process_params_preset(&mut value);
    value.try_into()
}

fn normalize_legacy_process_params_preset(value: &mut toml::Value) {
    let Some(table) = value.as_table_mut() else {
        return;
    };

    let legacy_n = table.remove("plant_half_saturation_n_mg_total");
    if let Some(legacy_n) = legacy_n.as_ref() {
        if !table.contains_key("plant_half_saturation_n_mg_n_per_l") {
            insert_legacy_concentration_param_value(
                table,
                "plant_half_saturation_n_mg_n_per_l",
                legacy_n,
                legacy_total_param_to_mg_per_l,
            );
        }
        if !table.contains_key("plant_half_saturation_n_substrate_mg_n_per_m2") {
            if let Some(legacy_n) = toml_numeric_value(legacy_n) {
                table.insert(
                    "plant_half_saturation_n_substrate_mg_n_per_m2".to_string(),
                    toml::Value::from(legacy_total_param_to_mg_per_m2(legacy_n)),
                );
            }
        }
    }

    let legacy_p = table.remove("plant_half_saturation_p_mg_total");
    if let Some(legacy_p) = legacy_p.as_ref() {
        if !table.contains_key("plant_half_saturation_p_mg_p_per_l") {
            insert_legacy_concentration_param_value(
                table,
                "plant_half_saturation_p_mg_p_per_l",
                legacy_p,
                legacy_total_param_to_mg_per_l,
            );
        }
        if !table.contains_key("plant_half_saturation_p_substrate_mg_p_per_m2") {
            if let Some(legacy_p) = toml_numeric_value(legacy_p) {
                table.insert(
                    "plant_half_saturation_p_substrate_mg_p_per_m2".to_string(),
                    toml::Value::from(legacy_total_param_to_mg_per_m2(legacy_p)),
                );
            }
        }
    }

    if let Some(legacy_c) = table.remove("plant_half_saturation_c_mg_total").as_ref() {
        if !table.contains_key("plant_half_saturation_c_mg_c_per_l") {
            insert_legacy_concentration_param_value(
                table,
                "plant_half_saturation_c_mg_c_per_l",
                legacy_c,
                legacy_total_param_to_mg_per_l,
            );
        }
    }

    if let Some(legacy_n) = table.remove("algae_half_saturation_n_mg_total").as_ref() {
        if !table.contains_key("algae_half_saturation_n_mg_n_per_l") {
            insert_legacy_concentration_param_value(
                table,
                "algae_half_saturation_n_mg_n_per_l",
                legacy_n,
                legacy_total_param_to_mg_per_l,
            );
        }
    }

    if let Some(legacy_p) = table.remove("algae_half_saturation_p_mg_total").as_ref() {
        if !table.contains_key("algae_half_saturation_p_mg_p_per_l") {
            insert_legacy_concentration_param_value(
                table,
                "algae_half_saturation_p_mg_p_per_l",
                legacy_p,
                legacy_total_param_to_mg_per_l,
            );
        }
    }

    // Nitrogen-cycle Ks parameters: convert legacy total-style values
    // (scaled for 20L reference) to native concentration (mg/L).
    let nitrogen_legacy_renames: &[(&str, &str)] = &[
        ("decomposer_k_doc_mg", "decomposer_k_doc_mg_c_per_l"),
        ("decomposer_k_do_mg", "decomposer_k_do_mg_per_l"),
        ("aob_k_tan_mg", "aob_k_tan_mg_n_per_l"),
        ("aob_k_do_mg", "aob_k_do_mg_per_l"),
        ("nob_k_nitrite_mg", "nob_k_nitrite_mg_n_per_l"),
        ("nob_k_do_mg", "nob_k_do_mg_per_l"),
        ("comammox_k_tan_mg", "comammox_k_tan_mg_n_per_l"),
        ("comammox_k_do_mg", "comammox_k_do_mg_per_l"),
    ];
    for &(legacy, canonical) in nitrogen_legacy_renames {
        if let Some(legacy_val) = table.remove(legacy) {
            if !table.contains_key(canonical) {
                insert_legacy_concentration_param_value(
                    table,
                    canonical,
                    &legacy_val,
                    legacy_total_param_to_mg_per_l,
                );
            }
        }
    }

    if let Some(param_meta) = table
        .get_mut("param_meta")
        .and_then(toml::Value::as_table_mut)
    {
        param_meta.remove("plant_health_decline_per_day");
        if let Some(recovery_meta) = param_meta.remove("plant_health_recovery_per_day") {
            param_meta
                .entry("plant_health_response_per_day")
                .or_insert(recovery_meta);
        }
        migrate_legacy_process_param_meta_key(
            param_meta,
            "plant_half_saturation_n_mg_total",
            "plant_half_saturation_n_mg_n_per_l",
            "mg N/L",
            legacy_total_param_to_mg_per_l,
        );
        migrate_legacy_process_param_meta_key(
            param_meta,
            "plant_half_saturation_p_mg_total",
            "plant_half_saturation_p_mg_p_per_l",
            "mg P/L",
            legacy_total_param_to_mg_per_l,
        );
        migrate_legacy_process_param_meta_key(
            param_meta,
            "plant_half_saturation_c_mg_total",
            "plant_half_saturation_c_mg_c_per_l",
            "mg C/L",
            legacy_total_param_to_mg_per_l,
        );
        migrate_legacy_process_param_meta_key(
            param_meta,
            "algae_half_saturation_n_mg_total",
            "algae_half_saturation_n_mg_n_per_l",
            "mg N/L",
            legacy_total_param_to_mg_per_l,
        );
        migrate_legacy_process_param_meta_key(
            param_meta,
            "algae_half_saturation_p_mg_total",
            "algae_half_saturation_p_mg_p_per_l",
            "mg P/L",
            legacy_total_param_to_mg_per_l,
        );
        // Also move nitrogen-cycle param_meta keys.
        for &(legacy, canonical, unit) in &[
            (
                "decomposer_k_doc_mg",
                "decomposer_k_doc_mg_c_per_l",
                "mg C/L",
            ),
            ("decomposer_k_do_mg", "decomposer_k_do_mg_per_l", "mg O₂/L"),
            ("aob_k_tan_mg", "aob_k_tan_mg_n_per_l", "mg N/L"),
            ("aob_k_do_mg", "aob_k_do_mg_per_l", "mg O₂/L"),
            ("nob_k_nitrite_mg", "nob_k_nitrite_mg_n_per_l", "mg N/L"),
            ("nob_k_do_mg", "nob_k_do_mg_per_l", "mg O₂/L"),
            ("comammox_k_tan_mg", "comammox_k_tan_mg_n_per_l", "mg N/L"),
            ("comammox_k_do_mg", "comammox_k_do_mg_per_l", "mg O₂/L"),
        ] {
            migrate_legacy_process_param_meta_key(
                param_meta,
                legacy,
                canonical,
                unit,
                legacy_total_param_to_mg_per_l,
            );
        }
    }
}

fn insert_legacy_concentration_param_value(
    table: &mut toml::map::Map<String, toml::Value>,
    canonical_key: &str,
    legacy_value: &toml::Value,
    transform: fn(f64) -> f64,
) {
    let canonical_value = toml_numeric_value(legacy_value)
        .map(transform)
        .map(toml::Value::from)
        .unwrap_or_else(|| legacy_value.clone());
    table.insert(canonical_key.to_string(), canonical_value);
}

fn toml_numeric_value(value: &toml::Value) -> Option<f64> {
    match value {
        toml::Value::Float(value) => Some(*value),
        toml::Value::Integer(value) => Some(*value as f64),
        _ => None,
    }
}

fn migrate_legacy_process_param_meta_key(
    table: &mut toml::map::Map<String, toml::Value>,
    legacy_key: &'static str,
    canonical_key: &'static str,
    canonical_unit: &'static str,
    transform: fn(f64) -> f64,
) {
    let Some(mut legacy_value) = table.remove(legacy_key) else {
        return;
    };
    normalize_legacy_process_param_meta(&mut legacy_value, canonical_unit, transform);
    table
        .entry(canonical_key.to_string())
        .or_insert(legacy_value);
}

fn normalize_legacy_process_param_meta(
    value: &mut toml::Value,
    canonical_unit: &'static str,
    transform: fn(f64) -> f64,
) {
    let Some(table) = value.as_table_mut() else {
        return;
    };

    table.insert(
        "unit".to_string(),
        toml::Value::String(canonical_unit.to_string()),
    );

    let Some(valid_range) = table
        .get_mut("valid_range")
        .and_then(toml::Value::as_array_mut)
    else {
        return;
    };
    if valid_range.len() != 2 {
        return;
    }

    let Some(lower) = toml_numeric_value(&valid_range[0]).map(transform) else {
        return;
    };
    let Some(upper) = toml_numeric_value(&valid_range[1]).map(transform) else {
        return;
    };
    valid_range[0] = toml::Value::from(lower);
    valid_range[1] = toml::Value::from(upper);
}

/// Legacy process `_mg` / `_mg_total` keys are normalized onto canonical
/// concentration fields during preset parsing, so provenance display only
/// needs to surface the already-normalized canonical values.
impl ProcessParamsPreset {
    pub fn validate(&self) -> Result<(), String> {
        validate_metadata(self)?;
        tank_core::invariants::validate_process_params(&ProcessParams::from(self))
            .map_err(|error| error.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScenarioPreset {
    pub id: String,
    pub name: String,
    pub source_water_id: String,
    pub substrate_ids: Vec<String>,
    pub plant_ids: Vec<String>,
    pub shrimp_profile_id: String,
    pub process_params_id: String,
    pub tank_length_cm: f64,
    pub tank_width_cm: f64,
    pub tank_height_cm: f64,
    pub fill_height_cm: f64,
    pub ambient_temp_c: f64,
    /// Whether active soil still holds its initial acid-form exchange charge.
    #[serde(default)]
    pub fresh_exchange_acidity: bool,
    /// Whether the tank opens with its own water already in balance with its active soil.
    #[serde(default)]
    pub settled_on_soil: bool,
    #[serde(default)]
    pub hardscape_area_cm2: f64,
    #[serde(default)]
    pub initial_adult_shrimp_count: Option<u32>,
    #[serde(default)]
    pub initial_plant_biomass_scale: Option<f64>,
    /// Multiplier on the starter inventory of active nitrifiers.
    #[serde(default)]
    pub nitrifier_inoculum_multiplier: Option<f64>,
    /// Optional scenario-authored biomedia area (cm²). When absent, startup
    /// materialization scales the default hardware media area with footprint.
    #[serde(default)]
    pub filter_media_area_cm2: Option<f64>,
    pub provenance: Option<Provenance>,
}

#[cfg(test)]
mod tests {
    use super::{
        parse_process_params_preset, PlantPreset, ProcessParamsPreset, ShrimpPreset,
        SourceWaterPreset, SubstratePreset,
    };
    use tank_core::types::provenance::{
        check_param_range, format_param, ConfidenceLevel, ParamMeta,
    };
    use tank_core::{
        legacy_total_param_to_mg_per_l, legacy_total_param_to_mg_per_m2, ProcessParams,
    };

    fn default_process_preset() -> ProcessParamsPreset {
        parse_process_params_preset(include_str!("../data/process/default.toml"))
            .expect("default process preset should parse")
    }

    fn source_preset(contents: &str) -> SourceWaterPreset {
        toml::from_str(contents).expect("source preset should parse")
    }

    fn shrimp_preset(contents: &str) -> ShrimpPreset {
        toml::from_str(contents).expect("shrimp preset should parse")
    }

    fn plant_preset(contents: &str) -> PlantPreset {
        toml::from_str(contents).expect("plant preset should parse")
    }

    fn substrate_preset(contents: &str) -> SubstratePreset {
        toml::from_str(contents).expect("substrate preset should parse")
    }

    // ---- Provenance acceptance-criteria tests ----

    #[test]
    fn test_source_water_param_meta_roundtrip_and_range_warning(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
temperature_c = 24.0
ammonia_mg_n_per_l = 0.0
nitrite_mg_n_per_l = 0.0
nitrate_mg_n_per_l = 5.0
phosphate_mg_p_per_l = 0.1
dic_mg_c_per_l = 18.0
doc_mg_c_per_l = 0.0
don_mg_n_per_l = 0.0
alkalinity_meq_per_l = 1.249
calcium_mg_per_l = 25.0
magnesium_mg_per_l = 10.0
sodium_mg_per_l = 12.0
potassium_mg_per_l = 3.0
bicarbonate_mg_per_l = 76.2
chloride_mg_per_l = 18.0
sulfate_mg_per_l = 15.8

[param_meta.nitrate_mg_n_per_l]
unit = "mg N/L"
source = "Municipal water report"
confidence = "literature"
valid_range = [0.0, 2.0]
notes = "Winter baseline"
"#;
        let preset: SourceWaterPreset = toml::from_str(toml_str)?;
        preset.validate().expect("source preset should validate");

        let meta = preset
            .param_meta
            .get("nitrate_mg_n_per_l")
            .expect("metadata should exist");
        assert_eq!(meta.unit.as_deref(), Some("mg N/L"));
        assert_eq!(meta.confidence, Some(ConfidenceLevel::Literature));

        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].param_name, "nitrate_mg_n_per_l");
        assert_eq!(warnings[0].value, 5.0);

        let display = preset
            .format_param("nitrate_mg_n_per_l")
            .expect("parameter should format");
        assert!(display.contains("Municipal water report"));
        assert!(display.contains("range [0.0, 2.0]"));

        let serialized = toml::to_string(&preset)?;
        let roundtrip: SourceWaterPreset = toml::from_str(&serialized)?;
        assert_eq!(roundtrip.param_meta, preset.param_meta);
        Ok(())
    }

    #[test]
    fn test_source_water_unknown_param_meta_keys_are_rejected(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
temperature_c = 24.0
ammonia_mg_n_per_l = 0.0
nitrite_mg_n_per_l = 0.0
nitrate_mg_n_per_l = 5.0
phosphate_mg_p_per_l = 0.1
dic_mg_c_per_l = 18.0
doc_mg_c_per_l = 0.0
don_mg_n_per_l = 0.0
alkalinity_meq_per_l = 1.249
calcium_mg_per_l = 25.0
magnesium_mg_per_l = 10.0
sodium_mg_per_l = 12.0
potassium_mg_per_l = 3.0
bicarbonate_mg_per_l = 76.2
chloride_mg_per_l = 18.0
sulfate_mg_per_l = 15.8

[param_meta.nitrate_typo]
unit = "mg N/L"
"#;
        let preset: SourceWaterPreset = toml::from_str(toml_str)?;
        let err = preset
            .validate()
            .expect_err("unknown source-water param_meta key should fail");
        assert!(err.contains("unknown param_meta entries"));
        assert!(err.contains("nitrate_typo"));
        Ok(())
    }

    #[test]
    fn test_substrate_param_meta_roundtrip_and_range_warning(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test_substrate"
name = "Test Substrate"
depth_cm = 5.0
cation_exchange_capacity_index = 0.9
detritus_trapping_index = 0.6
colonizable_area_factor = 0.8
low_oxygen_tendency_index = 0.4
grazing_surface_index = 0.6
nutrient_charge_mg_n_total = 60.0
nutrient_charge_mg_p_total = 18.0

[param_meta.nutrient_charge_mg_n_total]
unit = "mg N total"
source = "Starter preset pack"
confidence = "expert"
valid_range = [0.0, 40.0]
notes = "Charged substrate can exceed inert baselines"
"#;
        let preset = substrate_preset(toml_str);
        preset.validate().expect("substrate preset should validate");

        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].param_name, "nutrient_charge_mg_n_total");
        assert_eq!(warnings[0].value, 60.0);

        let display = preset
            .format_param("nutrient_charge_mg_n_total")
            .expect("parameter should format");
        assert!(display.contains("Starter preset pack"));
        assert!(display.contains("mg N total"));

        let serialized = toml::to_string(&preset)?;
        let roundtrip: SubstratePreset = toml::from_str(&serialized)?;
        assert_eq!(roundtrip.param_meta, preset.param_meta);
        Ok(())
    }

    #[test]
    fn test_substrate_unknown_param_meta_keys_are_rejected(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test_substrate"
name = "Test Substrate"
depth_cm = 5.0
cation_exchange_capacity_index = 0.9
detritus_trapping_index = 0.6
colonizable_area_factor = 0.8
low_oxygen_tendency_index = 0.4
grazing_surface_index = 0.6
nutrient_charge_mg_n_total = 60.0
nutrient_charge_mg_p_total = 18.0

[param_meta.nutrient_charge_typo]
unit = "mg N total"
"#;
        let preset = substrate_preset(toml_str);
        let err = preset
            .validate()
            .expect_err("unknown substrate param_meta key should fail");
        assert!(err.contains("unknown param_meta entries"));
        assert!(err.contains("nutrient_charge_typo"));
        Ok(())
    }

    #[test]
    fn test_plant_param_meta_roundtrip_and_range_warning() -> Result<(), Box<dyn std::error::Error>>
    {
        let toml_str = r#"
id = "test_plant"
name = "Test Plant"
guild = "FastStem"
growth_rate_index = 0.9
water_column_uptake_bias = 0.9
substrate_uptake_bias = 0.2

[param_meta.water_column_uptake_bias]
unit = "relative weight"
source = "Ecology tuning note"
confidence = "heuristic"
valid_range = [0.0, 0.7]
notes = "Fast stems lean heavily on water-column nutrients"
"#;
        let preset = plant_preset(toml_str);
        preset.validate().expect("plant preset should validate");

        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].param_name, "water_column_uptake_bias");
        assert_eq!(warnings[0].value, 0.9);

        let display = preset
            .format_param("water_column_uptake_bias")
            .expect("parameter should format");
        assert!(display.contains("Ecology tuning note"));
        assert!(display.contains("relative weight"));

        let serialized = toml::to_string(&preset)?;
        let roundtrip: PlantPreset = toml::from_str(&serialized)?;
        assert_eq!(roundtrip.param_meta, preset.param_meta);
        Ok(())
    }

    #[test]
    fn test_plant_unknown_param_meta_keys_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test_plant"
name = "Test Plant"
guild = "FastStem"
growth_rate_index = 0.9
water_column_uptake_bias = 0.9
substrate_uptake_bias = 0.2

[param_meta.uptake_bias_typo]
unit = "relative weight"
"#;
        let preset = plant_preset(toml_str);
        let err = preset
            .validate()
            .expect_err("unknown plant param_meta key should fail");
        assert!(err.contains("unknown param_meta entries"));
        assert!(err.contains("uptake_bias_typo"));
        Ok(())
    }

    /// AC 1: A parameter with full provenance metadata serializes and
    /// deserializes correctly via TOML.
    #[test]
    fn test_provenance_schema_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0

[param_meta.aob_k_tan_mg_n_per_l]
unit = "mg N/L"
source = "EPA 2013 ammonia criteria"
confidence = "literature"
valid_range = [0.1, 5.0]
notes = "K_s for AOB in biofilter context; may differ for free-living AOB"
"#;
        let preset: ProcessParamsPreset = toml::from_str(toml_str)?;
        let meta = preset
            .param_meta
            .get("aob_k_tan_mg_n_per_l")
            .expect("metadata should exist");
        assert_eq!(meta.unit.as_deref(), Some("mg N/L"));
        assert_eq!(meta.source.as_deref(), Some("EPA 2013 ammonia criteria"));
        assert_eq!(meta.confidence, Some(ConfidenceLevel::Literature));
        assert_eq!(meta.valid_range, Some([0.1, 5.0]));
        assert!(meta.notes.as_ref().unwrap().contains("AOB"));

        // Round-trip: serialize back to TOML and re-parse.
        let serialized = toml::to_string(&preset)?;
        let roundtrip: ProcessParamsPreset = toml::from_str(&serialized)?;
        assert_eq!(
            roundtrip.param_meta.get("aob_k_tan_mg_n_per_l"),
            preset.param_meta.get("aob_k_tan_mg_n_per_l")
        );
        Ok(())
    }

    /// AC 2: Provenance fields are all optional. A parameter with just
    /// value + unit loads fine.
    #[test]
    fn test_provenance_optional_fields() -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0

[param_meta.k_surface_w_per_m2_k]
unit = "W/(m²·K)"
"#;
        let preset: ProcessParamsPreset = toml::from_str(toml_str)?;
        let meta = preset
            .param_meta
            .get("k_surface_w_per_m2_k")
            .expect("metadata should exist");
        assert_eq!(meta.unit.as_deref(), Some("W/(m²·K)"));
        assert_eq!(meta.source, None);
        assert_eq!(meta.confidence, None);
        assert_eq!(meta.valid_range, None);
        assert_eq!(meta.notes, None);
        Ok(())
    }

    /// AC 3: Confidence levels are validated on load. Unknown confidence → error.
    #[test]
    fn test_confidence_levels_enum() -> Result<(), Box<dyn std::error::Error>> {
        // Valid levels all parse.
        for level in ["literature", "expert", "heuristic", "placeholder"] {
            let toml_str = format!(
                r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0

[param_meta.aob_k_tan_mg_n_per_l]
confidence = "{level}"
"#
            );
            let result: Result<ProcessParamsPreset, _> = toml::from_str(&toml_str);
            assert!(
                result.is_ok(),
                "confidence level '{level}' should parse, got: {:?}",
                result.err()
            );
        }

        // Unknown level → error.
        let bad_toml = r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0

[param_meta.aob_k_tan_mg_n_per_l]
confidence = "medium"
"#;
        let result: Result<ProcessParamsPreset, _> = toml::from_str(bad_toml);
        assert!(result.is_err(), "unknown confidence 'medium' should fail");
        Ok(())
    }

    #[test]
    fn test_preset_level_provenance_confidence_is_freeform() {
        let preset = default_process_preset();
        assert_eq!(
            preset
                .provenance
                .as_ref()
                .and_then(|provenance| provenance.confidence.as_deref()),
            Some("medium")
        );
    }

    /// AC 4: valid_range specified and value outside → warning (not error).
    #[test]
    fn test_valid_range_enforcement() -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
aob_k_tan_mg_n_per_l = 200.0

[param_meta.aob_k_tan_mg_n_per_l]
unit = "mg N/L"
valid_range = [0.1, 5.0]
"#;
        let preset: ProcessParamsPreset = toml::from_str(toml_str)?;

        // Validation should still succeed (range check is a warning path).
        preset.validate().expect("validate should pass");

        // But range check should produce a warning.
        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].param_name, "aob_k_tan_mg_n_per_l");
        assert_eq!(warnings[0].value, 200.0);
        assert_eq!(warnings[0].range, [0.1, 5.0]);

        // In-range value → no warning.
        let meta = ParamMeta {
            unit: None,
            source: None,
            confidence: None,
            valid_range: Some([0.1, 5.0]),
            notes: None,
        };
        assert!(check_param_range("aob_k_tan_mg_n_per_l", 0.5, &meta).is_none());
        Ok(())
    }

    #[test]
    fn test_valid_range_warns_for_invalid_range_or_non_finite_value() {
        let mut preset = default_process_preset();
        preset.aob_k_tan_mg_n_per_l = f64::INFINITY;
        preset.param_meta.insert(
            "aob_k_tan_mg_n_per_l".to_string(),
            ParamMeta {
                unit: Some("mg N/L".into()),
                source: None,
                confidence: None,
                valid_range: Some([5.0, 0.1]),
                notes: None,
            },
        );

        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].to_string().contains("invalid valid_range"));

        preset
            .param_meta
            .get_mut("aob_k_tan_mg_n_per_l")
            .expect("param_meta entry should exist")
            .valid_range = Some([0.1, 5.0]);
        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].value.is_infinite());
        assert!(warnings[0].to_string().contains("non-finite"));
    }

    /// AC 5: Existing TOML data files WITHOUT provenance metadata still load.
    #[test]
    fn test_backward_compatible_loading() -> Result<(), Box<dyn std::error::Error>> {
        // The shipped default.toml now carries param_meta (added in 6e5.7.2).
        // Verify it loads and validates successfully with the metadata present.
        let preset = default_process_preset();
        assert!(
            !preset.param_meta.is_empty(),
            "shipped default.toml should carry param_meta entries"
        );
        preset
            .validate()
            .expect("default file with param_meta should still validate");

        // Also verify a minimal TOML with only required fields.
        let minimal = r#"
id = "minimal"
name = "Minimal"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
"#;
        let preset: ProcessParamsPreset = toml::from_str(minimal)?;
        assert!(preset.param_meta.is_empty());
        assert!(preset.provenance.is_none());
        assert_eq!(preset.death_biomass_to_detritus_fraction, 1.0);
        assert_eq!(preset.microfauna_assimilation_efficiency, 0.50);
        assert_eq!(preset.microfauna_respiration_fraction_of_assimilated, 0.70);
        assert_eq!(preset.microfauna_excretion_fraction_of_assimilated, 0.10);
        assert_eq!(preset.microfauna_growth_fraction_of_assimilated, 0.20);
        Ok(())
    }

    #[test]
    fn omitted_process_fields_match_packaged_defaults() {
        let mut preset = toml::Value::try_from(default_process_preset()).unwrap();
        let table = preset.as_table_mut().unwrap();
        let omitted: Vec<_> = table
            .keys()
            .filter(|name| {
                name.starts_with("aob_")
                    || name.starts_with("nob_")
                    || name.starts_with("comammox_")
                    || name.starts_with("plant_health_")
                    || name.starts_with("periphyton_")
                    || name.as_str() == "shrimp_periphyton_grazing_g_per_shrimp_per_day"
            })
            .cloned()
            .collect();
        for name in omitted {
            table.remove(&name);
        }

        let parsed: ProcessParamsPreset = preset.try_into().unwrap();
        assert_eq!(
            parsed.plant_health_response_per_day,
            ProcessParams::default().plant_health_response_per_day
        );
        assert_eq!(parsed, default_process_preset());
    }

    #[test]
    fn test_process_preset_parser_migrates_legacy_plant_half_saturation_keys(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let legacy_n_total = 13.0;
        let legacy_p_total = 2.8;
        let legacy_c_total = 34.0;
        let toml_str = format!(
            r#"
id = "legacy"
name = "Legacy"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
plant_half_saturation_n_mg_total = {legacy_n_total}
plant_half_saturation_p_mg_total = {legacy_p_total}
plant_half_saturation_c_mg_total = {legacy_c_total}
"#
        );

        let preset = parse_process_params_preset(&toml_str)?;
        assert_eq!(
            preset.plant_half_saturation_n_mg_n_per_l,
            legacy_total_param_to_mg_per_l(legacy_n_total)
        );
        assert_eq!(
            preset.plant_half_saturation_p_mg_p_per_l,
            legacy_total_param_to_mg_per_l(legacy_p_total)
        );
        assert_eq!(
            preset.plant_half_saturation_c_mg_c_per_l,
            legacy_total_param_to_mg_per_l(legacy_c_total)
        );
        assert_eq!(
            preset.plant_half_saturation_n_substrate_mg_n_per_m2,
            legacy_total_param_to_mg_per_m2(legacy_n_total)
        );
        assert_eq!(
            preset.plant_half_saturation_p_substrate_mg_p_per_m2,
            legacy_total_param_to_mg_per_m2(legacy_p_total)
        );

        Ok(())
    }

    #[test]
    fn test_process_preset_parser_migrates_legacy_algae_half_saturation_keys(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let legacy_n_total = 5.0;
        let legacy_p_total = 0.8;
        let toml_str = format!(
            r#"
id = "legacy"
name = "Legacy"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
algae_half_saturation_n_mg_total = {legacy_n_total}
algae_half_saturation_p_mg_total = {legacy_p_total}
"#
        );

        let preset = parse_process_params_preset(&toml_str)?;
        assert_eq!(
            preset.algae_half_saturation_n_mg_n_per_l,
            legacy_total_param_to_mg_per_l(legacy_n_total)
        );
        assert_eq!(
            preset.algae_half_saturation_p_mg_p_per_l,
            legacy_total_param_to_mg_per_l(legacy_p_total)
        );

        Ok(())
    }

    #[test]
    fn test_process_preset_parser_migrates_legacy_algae_half_saturation_param_meta_keys(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let legacy_n_total = 5.0;
        let legacy_p_total = 0.8;
        let toml_str = format!(
            r#"
id = "legacy"
name = "Legacy"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
algae_half_saturation_n_mg_total = {legacy_n_total}
algae_half_saturation_p_mg_total = {legacy_p_total}

[param_meta.algae_half_saturation_n_mg_total]
unit = "mg N total"
valid_range = [2.0, 10.0]
"#
        );

        let preset = parse_process_params_preset(&toml_str)?;
        assert_eq!(
            preset.algae_half_saturation_n_mg_n_per_l,
            legacy_total_param_to_mg_per_l(legacy_n_total)
        );
        assert_eq!(
            preset.algae_half_saturation_p_mg_p_per_l,
            legacy_total_param_to_mg_per_l(legacy_p_total)
        );
        assert!(preset
            .param_meta
            .contains_key("algae_half_saturation_n_mg_n_per_l"));
        assert!(!preset
            .param_meta
            .contains_key("algae_half_saturation_n_mg_total"));
        let meta = preset
            .param_meta
            .get("algae_half_saturation_n_mg_n_per_l")
            .expect("canonical metadata should exist");
        assert_eq!(meta.unit.as_deref(), Some("mg N/L"));
        assert_eq!(meta.valid_range, Some([0.1, 0.5]));

        Ok(())
    }

    #[test]
    fn test_process_preset_parser_migrates_legacy_nitrogen_param_meta_range_units(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let legacy_aob_total = 20.0;
        let toml_str = format!(
            r#"
id = "legacy"
name = "Legacy"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
aob_k_tan_mg = {legacy_aob_total}

[param_meta.aob_k_tan_mg]
unit = "mg N total"
source = "legacy test source"
confidence = "literature"
valid_range = [10.0, 40.0]
"#
        );

        let preset = parse_process_params_preset(&toml_str)?;
        assert_eq!(
            preset.aob_k_tan_mg_n_per_l,
            legacy_total_param_to_mg_per_l(legacy_aob_total)
        );
        assert!(!preset.param_meta.contains_key("aob_k_tan_mg"));
        let meta = preset
            .param_meta
            .get("aob_k_tan_mg_n_per_l")
            .expect("canonical metadata should exist");
        assert_eq!(meta.unit.as_deref(), Some("mg N/L"));
        assert_eq!(meta.valid_range, Some([0.5, 2.0]));
        assert_eq!(meta.source.as_deref(), Some("legacy test source"));
        assert_eq!(meta.confidence, Some(ConfidenceLevel::Literature));

        Ok(())
    }

    /// AC 6: Provenance metadata can be formatted for developer display.
    #[test]
    fn test_provenance_display() {
        let meta = ParamMeta {
            unit: Some("mg N/L".into()),
            source: Some("EPA 2013".into()),
            confidence: Some(ConfidenceLevel::Literature),
            valid_range: None,
            notes: None,
        };
        let display = format_param("K_s_aob", 0.5, &meta);
        assert_eq!(display, "K_s_aob: 0.5 mg N/L [literature, EPA 2013]");

        // With all fields.
        let meta_full = ParamMeta {
            unit: Some("mg N/L".into()),
            source: Some("EPA 2013".into()),
            confidence: Some(ConfidenceLevel::Literature),
            valid_range: Some([0.1, 5.0]),
            notes: Some("biofilter context".into()),
        };
        let display_full = format_param("K_s_aob", 0.5, &meta_full);
        assert!(display_full.contains("K_s_aob: 0.5"));
        assert!(display_full.contains("mg N/L"));
        assert!(display_full.contains("literature"));
        assert!(display_full.contains("EPA 2013"));
        assert!(display_full.contains("range [0.1, 5.0]"));
        assert!(display_full.contains("notes: biofilter context"));
    }

    #[test]
    fn test_process_preset_format_param_shows_concentration_value() {
        let mut preset = default_process_preset();
        preset.param_meta.insert(
            "aob_k_tan_mg_n_per_l".to_string(),
            ParamMeta {
                unit: Some("mg N/L".into()),
                source: Some("EPA 2013".into()),
                confidence: Some(ConfidenceLevel::Literature),
                valid_range: Some([0.1, 5.0]),
                notes: None,
            },
        );

        let display = preset
            .format_param("aob_k_tan_mg_n_per_l")
            .expect("parameter should format");
        assert!(display.starts_with("aob_k_tan_mg_n_per_l: 1 "));
        assert!(display.contains("mg N/L"));
        assert!(display.contains("range [0.1, 5.0]"));
    }

    #[test]
    fn test_process_preset_format_param_without_meta_shows_raw_value() {
        let preset = default_process_preset();

        // aob_k_tan_mg_n_per_l now carries param_meta in shipped default.toml,
        // so use a parameter that does NOT have param_meta for this test.
        let display = preset
            .format_param("feed_leach_rate_per_hour")
            .expect("parameter should format");
        assert_eq!(display, "feed_leach_rate_per_hour: 0.12");
    }

    #[test]
    fn test_unknown_param_meta_keys_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.0
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0

[param_meta.aob_k_tan_typo]
unit = "mg N/L"
"#;
        let preset: ProcessParamsPreset = toml::from_str(toml_str)?;
        let err = preset
            .validate()
            .expect_err("unknown param_meta key should fail");
        assert!(err.contains("unknown param_meta entries"));
        assert!(err.contains("aob_k_tan_typo"));
        Ok(())
    }

    #[test]
    fn test_shrimp_param_meta_supports_defaulted_and_optional_fields(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let toml_str = r#"
id = "test"
name = "Test shrimp"
species = "Neocaridina davidi"
optimal_temp_min_c = 22.0
optimal_temp_max_c = 26.0
gh_min_d = 5.0
gh_max_d = 10.0
egg_duration_days = 21
hatch_success_base = 0.7
juvenile_sensitivity = 1.5
high_temp_repro_penalty_start_c = 28.0
high_temp_repro_penalty_full_c = 33.0
base_molt_interval_days = 50.0

[param_meta.base_spawn_rate]
unit = "per day"
confidence = "heuristic"
notes = "Serde default should still be provenance-visible"

[param_meta.base_clutch_size]
unit = "eggs"
confidence = "expert"
valid_range = [1.0, 20.0]
notes = "Optional field should inherit the runtime default"

[param_meta.juvenile_to_subadult_days]
unit = "days"
confidence = "expert"
valid_range = [10.0, 20.0]
notes = "Optional field should inherit the runtime default"

[param_meta.base_molt_interval_days]
unit = "days"
confidence = "expert"
valid_range = [20.0, 40.0]
"#;
        let preset = shrimp_preset(toml_str);
        preset.validate().expect("shrimp preset should validate");

        assert_eq!(preset.base_spawn_rate, 0.15);
        let spawn_display = preset
            .format_param("base_spawn_rate")
            .expect("defaulted field should format");
        assert!(spawn_display.contains("base_spawn_rate: 0.15"));
        assert!(spawn_display.contains("heuristic"));

        let clutch_display = preset
            .format_param("base_clutch_size")
            .expect("default-backed optional integer should format");
        assert!(clutch_display.contains("base_clutch_size: 25"));
        assert!(clutch_display.contains("runtime default"));

        let maturation_display = preset
            .format_param("juvenile_to_subadult_days")
            .expect("default-backed optional float should format");
        assert!(maturation_display.contains("juvenile_to_subadult_days: 30"));

        let warnings = preset.check_ranges();
        assert_eq!(warnings.len(), 3);
        assert_eq!(warnings[0].param_name, "base_clutch_size");
        assert_eq!(warnings[0].value, 25.0);
        assert_eq!(warnings[1].param_name, "base_molt_interval_days");
        assert_eq!(warnings[1].value, 50.0);
        assert_eq!(warnings[2].param_name, "juvenile_to_subadult_days");
        assert_eq!(warnings[2].value, 30.0);
        Ok(())
    }

    #[test]
    fn preset_validation_enforces_runtime_process_rate_bounds() {
        let mut preset = default_process_preset();
        preset.decomposer_vmax_per_hour = 1.01;
        assert!(preset
            .validate()
            .unwrap_err()
            .contains("decomposer_vmax_per_hour"));
    }

    #[test]
    fn preset_validation_checks_total_shrimp_body_composition() {
        let mut preset = shrimp_preset(include_str!("../data/shrimp/neocaridina_davidi.toml"));
        preset.body_carbon_mg_per_g_wet_mass = Some(900.0);
        preset.body_phosphorus_mg_per_g_wet_mass = Some(150.0);
        assert!(preset
            .validate()
            .unwrap_err()
            .contains("total_body_composition_mg_per_g_wet_mass"));
    }

    #[test]
    fn shrimp_preset_enforces_runtime_egg_and_clutch_bounds() {
        let mut preset = shrimp_preset(include_str!("../data/shrimp/neocaridina_davidi.toml"));
        let max_clutch = tank_core::MAX_SHRIMP;
        preset.egg_duration_days = 3660;
        preset.base_clutch_size = Some(max_clutch);
        // In the cold the curve makes more days of them than any eggs may take.
        assert!(preset.validate().unwrap_err().contains("egg_days_at_c"));
        preset.egg_days_at_c = None;
        preset.param_meta.remove("egg_days_at_c");
        preset.validate().unwrap();

        for (days, clutch, field) in [
            (3661, max_clutch, "egg_duration_days"),
            (3660, max_clutch + 1, "base_clutch_size"),
        ] {
            preset.egg_duration_days = days;
            preset.base_clutch_size = Some(clutch);
            assert!(preset.validate().unwrap_err().contains(field));
        }
    }

    #[test]
    fn root_oxygenation_uses_the_preset_rate() {
        let mut preset = default_process_preset();
        preset.rol_rate_cm_per_g = 0.25;
        assert_eq!(
            tank_core::ProcessParams::from(&preset).rol_rate_cm_per_g,
            0.25
        );
    }

    // ---- Original tests ----

    #[test]
    fn process_preset_rejects_degenerate_shrimp_assimilation_efficiency() {
        let mut preset = default_process_preset();
        preset.shrimp_assimilation_efficiency = 0.0;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("shrimp_assimilation_efficiency"));
    }

    #[test]
    fn process_preset_rejects_invalid_shrimp_partition_sum() {
        let mut preset = default_process_preset();
        preset.shrimp_growth_fraction_of_assimilated = 0.25;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("shrimp_assimilated_partition_sum"));
    }

    #[test]
    fn process_preset_rejects_invalid_dic_rates() {
        let mut preset = default_process_preset();
        preset.respiration_dic_rate_mg_c_per_g_per_hour = -0.01;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("respiration_dic_rate_mg_c_per_g_per_hour"));

        let mut preset = default_process_preset();
        preset.photosynthesis_dic_rate_mg_c_per_g_per_hour = f64::NAN;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("photosynthesis_dic_rate_mg_c_per_g_per_hour"));
    }

    #[test]
    fn process_preset_rejects_non_positive_shrimp_juvenile_maturation_days() {
        let mut preset = default_process_preset();
        preset.shrimp_juvenile_maturation_days = 0.0;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("shrimp_juvenile_maturation_days"));
    }

    #[test]
    fn source_water_preset_rejects_out_of_range_carbonate_ph() {
        let mut preset = source_preset(include_str!("../data/source_water/moderate.toml"));
        preset.dic_mg_c_per_l = 10.0;

        let err = preset.validate().expect_err("preset should be rejected");
        assert!(err.contains("carbonate-derived pH"));
    }

    #[test]
    fn source_water_preset_uses_runtime_limits() {
        let mut preset = source_preset(include_str!("../data/source_water/moderate.toml"));
        preset.calcium_mg_per_l = 10_001.0;
        assert!(preset.validate().unwrap_err().contains("calcium_mg_per_l"));
        preset.calcium_mg_per_l = 10_000.0;
        preset.temperature_c = 41.0;
        assert!(preset.validate().unwrap_err().contains("temperature_c"));
        preset.temperature_c = 40.0;
        preset.validate().unwrap();
    }

    #[test]
    fn source_water_preset_accepts_zero_dic_buffered_limit_case() {
        let mut preset = source_preset(include_str!("../data/source_water/moderate.toml"));
        preset.dic_mg_c_per_l = 0.0;
        preset.alkalinity_meq_per_l = 2.0;

        preset
            .validate()
            .expect("zero-DIC buffered source water should remain valid at the alkaline ceiling");
    }

    #[test]
    fn shipped_source_water_presets_have_distinct_carbonate_ph() {
        let soft = source_preset(include_str!("../data/source_water/soft_acidic.toml"));
        let moderate = source_preset(include_str!("../data/source_water/moderate.toml"));
        let hard = source_preset(include_str!("../data/source_water/hard_shrimp.toml"));
        let ro = source_preset(include_str!("../data/source_water/ro_like.toml"));

        for preset in [&soft, &moderate, &hard, &ro] {
            preset.validate().expect("shipped preset should validate");
        }

        let soft_ph = tank_core::systems::chemistry::preview_source_water_carbonate_equilibrium(
            soft.dic_mg_c_per_l,
            soft.alkalinity_meq_per_l,
            soft.temperature_c,
        )
        .ph;
        let moderate_ph =
            tank_core::systems::chemistry::preview_source_water_carbonate_equilibrium(
                moderate.dic_mg_c_per_l,
                moderate.alkalinity_meq_per_l,
                moderate.temperature_c,
            )
            .ph;
        let hard_ph = tank_core::systems::chemistry::preview_source_water_carbonate_equilibrium(
            hard.dic_mg_c_per_l,
            hard.alkalinity_meq_per_l,
            hard.temperature_c,
        )
        .ph;
        let ro_ph = tank_core::systems::chemistry::preview_source_water_carbonate_equilibrium(
            ro.dic_mg_c_per_l,
            ro.alkalinity_meq_per_l,
            ro.temperature_c,
        )
        .ph;

        assert!(
            soft_ph < moderate_ph,
            "soft acidic should stay below moderate"
        );
        assert!(
            moderate_ph < hard_ph,
            "moderate should stay below hard shrimp"
        );
        assert!(ro_ph < soft_ph, "ro-like should stay below soft acidic");
        assert!(
            (6.5..=7.0).contains(&soft_ph),
            "soft acidic pH {soft_ph:.3} out of band"
        );
        assert!(
            (7.0..=7.5).contains(&moderate_ph),
            "moderate pH {moderate_ph:.3} out of band"
        );
        assert!(
            (7.5..=8.0).contains(&hard_ph),
            "hard shrimp pH {hard_ph:.3} out of band"
        );
        assert!(
            (5.5..=6.5).contains(&ro_ph),
            "ro-like pH {ro_ph:.3} out of band"
        );
    }

    #[test]
    fn shipped_source_water_priority_metadata_matches_summary() {
        let moderate = source_preset(include_str!("../data/source_water/moderate.toml"));
        let hard = source_preset(include_str!("../data/source_water/hard_shrimp.toml"));

        for preset in [&moderate, &hard] {
            preset.validate().expect("shipped preset should validate");
        }

        for name in [
            "dic_mg_c_per_l",
            "alkalinity_meq_per_l",
            "bicarbonate_mg_per_l",
            "chloride_mg_per_l",
        ] {
            assert_eq!(
                moderate
                    .param_meta
                    .get(name)
                    .and_then(|meta| meta.confidence),
                Some(ConfidenceLevel::Heuristic),
                "moderate.{name} should stay heuristic"
            );
            assert_eq!(
                hard.param_meta.get(name).and_then(|meta| meta.confidence),
                Some(ConfidenceLevel::Heuristic),
                "hard_shrimp.{name} should stay heuristic"
            );
        }

        for name in ["calcium_mg_per_l", "magnesium_mg_per_l"] {
            assert_eq!(
                moderate
                    .param_meta
                    .get(name)
                    .and_then(|meta| meta.confidence),
                Some(ConfidenceLevel::Expert),
                "moderate.{name} should be expert-curated"
            );
            assert_eq!(
                hard.param_meta.get(name).and_then(|meta| meta.confidence),
                Some(ConfidenceLevel::Expert),
                "hard_shrimp.{name} should be expert-curated"
            );
        }
    }

    #[test]
    fn shipped_substrate_presets_expose_colonizable_area_metadata() {
        let active = substrate_preset(include_str!("../data/substrate/active_planted.toml"));
        let porous = substrate_preset(include_str!("../data/substrate/coarse_porous.toml"));

        for preset in [&active, &porous] {
            preset.validate().expect("shipped preset should validate");
            let meta = preset
                .param_meta
                .get("colonizable_area_factor")
                .expect("colonizable area metadata should exist");
            assert_eq!(meta.confidence, Some(ConfidenceLevel::Heuristic));
            assert!(meta.source.is_some(), "source should be documented");
            assert!(meta.notes.is_some(), "notes should be documented");
        }

        let porous_notes = porous
            .param_meta
            .get("colonizable_area_factor")
            .and_then(|meta| meta.notes.as_deref())
            .expect("coarse porous note should explain porous-media scaling");
        assert!(
            porous_notes.contains("surface area") && porous_notes.contains("projected footprint"),
            "coarse_porous colonizable_area_factor note should explain why porous media may exceed projected footprint"
        );
    }

    #[test]
    fn shipped_process_priority_metadata_covers_denitrification_fields() {
        let preset = default_process_preset();

        preset
            .validate()
            .expect("shipped process preset should validate");

        for name in [
            "denitrification_vmax_mg_n_per_l_per_hour",
            "denitrification_k_no3_mg_n_per_l",
            "denitrification_k_doc_mg_c_per_l",
        ] {
            let meta = preset
                .param_meta
                .get(name)
                .unwrap_or_else(|| panic!("{name} metadata should exist"));
            assert_eq!(meta.confidence, Some(ConfidenceLevel::Literature));
            assert!(meta.source.is_some(), "{name} should document a source");
        }

        assert_eq!(
            preset
                .param_meta
                .get("denitrification_pore_water_mixing_factor")
                .and_then(|meta| meta.confidence),
            Some(ConfidenceLevel::Heuristic)
        );
        assert_eq!(
            preset
                .param_meta
                .get("denitrification_activity_maturation_days")
                .and_then(|meta| meta.confidence),
            Some(ConfidenceLevel::Expert)
        );
    }

    #[test]
    fn shipped_process_biomass_rate_controls_have_provenance_metadata() {
        let preset = default_process_preset();

        preset
            .validate()
            .expect("shipped process preset should validate");

        for (name, confidence) in [
            ("decomposer_vmax_per_hour", ConfidenceLevel::Heuristic),
            ("decomposer_growth_yield", ConfidenceLevel::Expert),
            ("decomposer_decay_rate_per_hour", ConfidenceLevel::Expert),
            ("aob_vmax_mg_n_per_g_per_hour", ConfidenceLevel::Heuristic),
            ("aob_growth_yield", ConfidenceLevel::Heuristic),
            ("aob_decay_rate_per_hour", ConfidenceLevel::Heuristic),
            ("nob_vmax_mg_n_per_g_per_hour", ConfidenceLevel::Heuristic),
            ("nob_growth_yield", ConfidenceLevel::Literature),
            ("nob_decay_rate_per_hour", ConfidenceLevel::Heuristic),
            ("comammox_vmax_fraction", ConfidenceLevel::Heuristic),
            ("comammox_growth_yield", ConfidenceLevel::Heuristic),
            ("comammox_decay_rate_per_hour", ConfidenceLevel::Heuristic),
        ] {
            let meta = preset
                .param_meta
                .get(name)
                .unwrap_or_else(|| panic!("{name} metadata should exist"));
            assert_eq!(
                meta.confidence,
                Some(confidence),
                "{name} should keep its shipped confidence tier"
            );
            assert!(meta.source.is_some(), "{name} should document a source");
            assert!(meta.notes.is_some(), "{name} should document rationale");
            assert!(
                meta.valid_range.is_some(),
                "{name} should carry a valid range"
            );
        }
    }

    #[test]
    fn shipped_shrimp_priority_metadata_covers_repro_suppression_curve_endpoints() {
        let preset = shrimp_preset(include_str!("../data/shrimp/neocaridina_davidi.toml"));

        preset
            .validate()
            .expect("shipped shrimp preset should validate");

        for name in [
            "tan_repro_full_suppression_mg_n_per_l",
            "no2_repro_full_suppression_mg_n_per_l",
        ] {
            let meta = preset
                .param_meta
                .get(name)
                .unwrap_or_else(|| panic!("{name} metadata should exist"));
            assert_eq!(meta.confidence, Some(ConfidenceLevel::Heuristic));
            assert!(meta.notes.is_some(), "{name} should explain the derivation");
        }
    }

    #[test]
    fn shipped_shrimp_condition_and_nh3_tunables_have_provenance_metadata() {
        let preset = shrimp_preset(include_str!("../data/shrimp/neocaridina_davidi.toml"));

        preset
            .validate()
            .expect("shipped shrimp preset should validate");

        for name in [
            "temp_condition_low_divisor_c",
            "temp_condition_high_divisor_c",
            "temp_condition_min_factor",
            "molt_stress_condition_midpoint",
            "molt_stress_thermal_cap",
            "nh3_stress_response_scale",
        ] {
            let meta = preset
                .param_meta
                .get(name)
                .unwrap_or_else(|| panic!("{name} metadata should exist"));
            assert_eq!(
                meta.confidence,
                Some(ConfidenceLevel::Heuristic),
                "{name} should stay heuristic"
            );
            assert!(meta.source.is_some(), "{name} should document a source");
            assert!(meta.notes.is_some(), "{name} should document rationale");
        }

        let nh3_threshold = preset
            .param_meta
            .get("nh3_stress_threshold_mg_n_per_l")
            .expect("NH3 threshold metadata should exist");
        assert_eq!(
            nh3_threshold.confidence,
            Some(ConfidenceLevel::Expert),
            "NH3 threshold should stay expert-curated"
        );
        assert!(
            nh3_threshold.source.is_some(),
            "NH3 threshold should document a source"
        );
        assert!(
            nh3_threshold.notes.is_some(),
            "NH3 threshold should document rationale"
        );
    }

    #[test]
    fn shrimp_preset_allows_zero_temp_condition_min_factor() {
        let mut preset = shrimp_preset(include_str!("../data/shrimp/neocaridina_davidi.toml"));
        preset.temp_condition_min_factor = Some(0.0);

        preset
            .validate()
            .expect("zero temp_condition_min_factor should remain valid");
    }
}
