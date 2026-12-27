mod presets;

use presets::parse_process_params_preset;
use serde::de::DeserializeOwned;
use thiserror::Error;

pub use presets::{
    PlantPreset, ProcessParamsPreset, Provenance, ScenarioPreset, ShrimpPreset, SourceWaterPreset,
    SubstratePreset,
};
// Re-export core provenance types for convenience.
pub use tank_core::types::provenance::{
    check_all_ranges, check_param_range, format_param, ConfidenceLevel, ParamMeta, RangeWarning,
};

#[derive(Debug, Error)]
pub enum PresetError {
    #[error("unknown preset `{id}` in category `{category}`")]
    UnknownPreset { category: &'static str, id: String },
    #[error("failed to parse preset `{id}` in category `{category}`: {message}")]
    Parse {
        category: &'static str,
        id: String,
        message: String,
    },
    #[error("validation failed for preset `{id}` in category `{category}`: {message}")]
    Validation {
        category: &'static str,
        id: String,
        message: String,
    },
}

pub fn load_source_water(id: &str) -> Result<SourceWaterPreset, PresetError> {
    let (preset, diagnostics) = load_source_water_with_diagnostics(id)?;
    emit_diagnostics(&diagnostics);
    Ok(preset)
}

pub fn load_substrate(id: &str) -> Result<SubstratePreset, PresetError> {
    let (preset, diagnostics) = load_substrate_with_diagnostics(id)?;
    emit_diagnostics(&diagnostics);
    Ok(preset)
}

pub fn load_plant(id: &str) -> Result<PlantPreset, PresetError> {
    let (preset, diagnostics) = load_plant_with_diagnostics(id)?;
    emit_diagnostics(&diagnostics);
    Ok(preset)
}

pub fn load_shrimp(id: &str) -> Result<ShrimpPreset, PresetError> {
    let (preset, diagnostics) = load_shrimp_with_diagnostics(id)?;
    emit_diagnostics(&diagnostics);
    Ok(preset)
}

pub fn load_process_params(id: &str) -> Result<ProcessParamsPreset, PresetError> {
    let (preset, diagnostics) = load_process_params_with_diagnostics(id)?;
    emit_diagnostics(&diagnostics);
    Ok(preset)
}

pub fn load_source_water_with_diagnostics(
    id: &str,
) -> Result<(SourceWaterPreset, Vec<String>), PresetError> {
    load_validated_with_range_diagnostics(
        "source_water",
        id,
        SOURCE_WATER_PRESETS,
        SourceWaterPreset::validate,
        SourceWaterPreset::check_ranges,
    )
}

pub fn load_substrate_with_diagnostics(
    id: &str,
) -> Result<(SubstratePreset, Vec<String>), PresetError> {
    load_validated_with_range_diagnostics(
        "substrate",
        id,
        SUBSTRATE_PRESETS,
        SubstratePreset::validate,
        SubstratePreset::check_ranges,
    )
}

pub fn load_plant_with_diagnostics(id: &str) -> Result<(PlantPreset, Vec<String>), PresetError> {
    load_validated_with_range_diagnostics(
        "plants",
        id,
        PLANT_PRESETS,
        PlantPreset::validate,
        PlantPreset::check_ranges,
    )
}

pub fn load_shrimp_with_diagnostics(id: &str) -> Result<(ShrimpPreset, Vec<String>), PresetError> {
    if id == "neocaridina_davidi" {
        return load_validated_with_range_diagnostics(
            "shrimp",
            id,
            SHRIMP_PRESETS,
            ShrimpPreset::validate,
            ShrimpPreset::check_ranges,
        );
    }
    let species = CARIDINA
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| PresetError::UnknownPreset {
            category: "shrimp",
            id: id.to_owned(),
        })?;
    let profiles = CARIDINA_PROFILES.get_or_init(|| {
        toml::from_str(include_str!("../data/shrimp/caridina.toml"))
            .expect("shipped Caridina profiles must parse")
    });
    let mut profile = profiles[species.profile]
        .as_table()
        .expect("profile table")
        .clone();
    for (field, value) in [
        ("id", id),
        ("name", species.name),
        ("species", species.latin),
    ] {
        profile.insert(field.into(), toml::Value::String(value.into()));
    }
    let adult = mass_from_length_g(species.length_cm);
    for (field, mass) in [
        ("adult_mass_g", adult),
        // The shares of a cherry shrimp.
        ("mature_mass_g", adult * 5.0 / 12.0),
        ("sub_adult_mass_g", adult / 5.0),
    ] {
        profile.insert(field.into(), toml::Value::Float(mass));
    }
    let preset: ShrimpPreset =
        toml::Value::Table(profile)
            .try_into()
            .map_err(|error: toml::de::Error| PresetError::Parse {
                category: "shrimp",
                id: id.into(),
                message: error.to_string(),
            })?;
    preset
        .validate()
        .map_err(|message| PresetError::Validation {
            category: "shrimp",
            id: id.into(),
            message,
        })?;
    let diagnostics = format_range_diagnostics("shrimp", id, &preset.check_ranges());
    Ok((preset, diagnostics))
}

pub fn load_process_params_with_diagnostics(
    id: &str,
) -> Result<(ProcessParamsPreset, Vec<String>), PresetError> {
    load_parsed_validated_with_range_diagnostics(
        "process",
        id,
        PROCESS_PRESETS,
        parse_process_params_preset,
        ProcessParamsPreset::validate,
        ProcessParamsPreset::check_ranges,
    )
}

pub fn load_scenario(id: &str) -> Result<ScenarioPreset, PresetError> {
    load_from_registry("scenarios", id, SCENARIO_PRESETS)
}

pub fn source_water_ids() -> &'static [&'static str] {
    &[
        "soft_acidic",
        "moderate",
        "hard_shrimp",
        "ro_like",
        "bee_ro",
        "sulawesi_mineral",
    ]
}

pub fn substrate_ids() -> &'static [&'static str] {
    &[
        "inert_sand",
        "inert_gravel",
        "active_planted",
        "coarse_porous",
    ]
}

pub fn plant_ids() -> &'static [&'static str] {
    &["fast_stem", "root_rosette"]
}

struct CaridinaSpecies {
    id: &'static str,
    name: &'static str,
    latin: &'static str,
    profile: &'static str,
    /// Mean adult length of both sexes from rostrum tip to tail fan. docs/SPECIES.md gives the sources.
    length_cm: f64,
}

/// Neocaridina's mean adult length and wet mass anchor every other species' mass.
const REFERENCE_LENGTH_CM: f64 = 2.725;
const REFERENCE_MASS_G: f64 = 0.12;

/// Wet mass of an adult shrimp, which grows with the cube of its length.
fn mass_from_length_g(length_cm: f64) -> f64 {
    REFERENCE_MASS_G * (length_cm / REFERENCE_LENGTH_CM).powi(3)
}

/// Mean adult length of a species, for telling its size to a person.
pub fn shrimp_length_cm(id: &str) -> Option<f64> {
    if id == "neocaridina_davidi" {
        return Some(REFERENCE_LENGTH_CM);
    }
    let species = CARIDINA.iter().find(|species| species.id == id)?;
    Some(species.length_cm)
}

pub fn shrimp_ids() -> &'static [&'static str] {
    tank_core::SHRIMP_SPECIES_IDS
}

macro_rules! caridina_catalog {
    ($(($id:literal, $name:literal, $latin:literal, $profile:literal, $length:literal)),+ $(,)?) => {
        const CARIDINA: &[CaridinaSpecies] = &[
            $(CaridinaSpecies {
                id: $id, name: $name, latin: $latin, profile: $profile, length_cm: $length,
            }),+
        ];
    };
}

static CARIDINA_PROFILES: std::sync::OnceLock<toml::Table> = std::sync::OnceLock::new();

caridina_catalog! {
    ("caridina_logemanni", "Bee shrimp", "Caridina logemanni", "bee", 2.325),
    ("caridina_mariae", "Tiger shrimp", "Caridina mariae", "tiger", 2.525),
    ("caridina_conghuensis", "Conghuensis", "Caridina conghuensis", "bee", 1.5875),
    ("caridina_trifasciata", "Trifasciata", "Caridina trifasciata", "stream", 1.725),
    ("caridina_venusta", "Bumblebee", "Caridina venusta", "bee", 1.925),
    ("caridina_serrata", "Dalmatian", "Caridina serrata", "stream", 2.175),
    ("caridina_cantonensis", "Cantonensis", "Caridina cantonensis", "stream", 2.325),
    ("caridina_sp_raccoon_tiger", "Raccoon Tiger", "Caridina sp. Raccoon Tiger", "stream", 2.225),
    ("caridina_rubropunctata", "Vietnam Leopard", "Caridina rubropunctata", "leopard", 2.275),
    ("caridina_haivanensis", "Princess Bee", "Caridina haivanensis", "stream", 2.875),
    ("caridina_dennerli", "Cardinal", "Caridina dennerli", "lake", 1.3125),
    ("caridina_striata", "Red Line", "Caridina striata", "lake", 1.4375),
    ("caridina_woltereckae", "Towuti Harlequin", "Caridina woltereckae", "lake", 1.5),
    ("caridina_spongicola", "Harlequin", "Caridina spongicola", "lake", 1.1),
    ("caridina_glaubrechti", "Red Orchid", "Caridina glaubrechti", "lake", 1.35),
    ("caridina_ensifera", "Ensifera", "Caridina ensifera", "lake", 2.65),
    ("caridina_spinata", "Goldflake", "Caridina spinata", "lake", 1.9625),
    ("caridina_loehae", "Loehae", "Caridina loehae", "lake", 1.1375),
    ("caridina_holthuisi", "Matano Tiger", "Caridina holthuisi", "lake", 1.3375),
    ("caridina_profundicola", "Profundicola", "Caridina profundicola", "lake", 2.2375),
    ("caridina_caerulea", "Blue Morph", "Caridina caerulea", "lake", 2.225),
    ("caridina_multidentata", "Amano", "Caridina multidentata", "amano", 4.875),
    ("caridina_gracilirostris", "Red Nose", "Caridina gracilirostris", "red_nose", 3.375),
    ("caridina_cf_babaulti", "Babaulti", "Caridina cf. babaulti", "green", 2.625),
    ("caridina_cf_serratirostris", "Ninja", "Caridina cf. serratirostris", "ninja", 2.525),
    ("caridina_typus", "Typus", "Caridina typus", "typus", 2.475),
    ("caridina_parvidentata", "Malawa", "Caridina parvidentata", "green", 1.375),
    ("caridina_thambipillai", "Mandarin", "Caridina thambipillai", "mandarin", 3.35),
}

pub fn process_ids() -> &'static [&'static str] {
    &["default"]
}

pub fn scenario_ids() -> &'static [&'static str] {
    &[
        "nano_cycle",
        "medium_planted",
        "warm_room",
        "bee_tank",
        "sulawesi_tank",
    ]
}

fn load_from_registry<T>(
    category: &'static str,
    id: &str,
    registry: &[(&str, &str)],
) -> Result<T, PresetError>
where
    T: DeserializeOwned,
{
    let Some((_, raw)) = registry.iter().find(|(entry_id, _)| *entry_id == id) else {
        return Err(PresetError::UnknownPreset {
            category,
            id: id.to_string(),
        });
    };

    toml::from_str(raw).map_err(|error| PresetError::Parse {
        category,
        id: id.to_string(),
        message: error.to_string(),
    })
}

fn load_validated_with_range_diagnostics<T, V, W>(
    category: &'static str,
    id: &str,
    registry: &[(&str, &str)],
    validate: V,
    check_ranges: W,
) -> Result<(T, Vec<String>), PresetError>
where
    T: DeserializeOwned,
    V: Fn(&T) -> Result<(), String>,
    W: Fn(&T) -> Vec<RangeWarning>,
{
    load_parsed_validated_with_range_diagnostics(
        category,
        id,
        registry,
        |raw| toml::from_str(raw),
        validate,
        check_ranges,
    )
}

fn load_parsed_validated_with_range_diagnostics<T, P, E, V, W>(
    category: &'static str,
    id: &str,
    registry: &[(&str, &str)],
    parse: P,
    validate: V,
    check_ranges: W,
) -> Result<(T, Vec<String>), PresetError>
where
    P: Fn(&str) -> Result<T, E>,
    E: std::fmt::Display,
    V: Fn(&T) -> Result<(), String>,
    W: Fn(&T) -> Vec<RangeWarning>,
{
    let Some((_, raw)) = registry.iter().find(|(entry_id, _)| *entry_id == id) else {
        return Err(PresetError::UnknownPreset {
            category,
            id: id.to_string(),
        });
    };

    let preset = parse(raw).map_err(|error| PresetError::Parse {
        category,
        id: id.to_string(),
        message: error.to_string(),
    })?;

    validate(&preset).map_err(|message| PresetError::Validation {
        category,
        id: id.to_string(),
        message,
    })?;
    let diagnostics = format_range_diagnostics(category, id, &check_ranges(&preset));
    Ok((preset, diagnostics))
}

fn format_range_diagnostics(
    category: &'static str,
    id: &str,
    warnings: &[RangeWarning],
) -> Vec<String> {
    warnings
        .iter()
        .map(|warning| format!("warning: preset `{id}` in category `{category}`: {warning}"))
        .collect()
}

fn emit_diagnostics(diagnostics: &[String]) {
    for diagnostic in diagnostics {
        eprintln!("{diagnostic}");
    }
}

const SOURCE_WATER_PRESETS: &[(&str, &str)] = &[
    ("bee_ro", include_str!("../data/source_water/bee_ro.toml")),
    (
        "sulawesi_mineral",
        include_str!("../data/source_water/sulawesi_mineral.toml"),
    ),
    (
        "soft_acidic",
        include_str!("../data/source_water/soft_acidic.toml"),
    ),
    (
        "moderate",
        include_str!("../data/source_water/moderate.toml"),
    ),
    (
        "hard_shrimp",
        include_str!("../data/source_water/hard_shrimp.toml"),
    ),
    ("ro_like", include_str!("../data/source_water/ro_like.toml")),
];

const SUBSTRATE_PRESETS: &[(&str, &str)] = &[
    (
        "inert_sand",
        include_str!("../data/substrate/inert_sand.toml"),
    ),
    (
        "inert_gravel",
        include_str!("../data/substrate/inert_gravel.toml"),
    ),
    (
        "active_planted",
        include_str!("../data/substrate/active_planted.toml"),
    ),
    (
        "coarse_porous",
        include_str!("../data/substrate/coarse_porous.toml"),
    ),
];

const PLANT_PRESETS: &[(&str, &str)] = &[
    ("fast_stem", include_str!("../data/plants/fast_stem.toml")),
    (
        "root_rosette",
        include_str!("../data/plants/root_rosette.toml"),
    ),
];

const SHRIMP_PRESETS: &[(&str, &str)] = &[(
    "neocaridina_davidi",
    include_str!("../data/shrimp/neocaridina_davidi.toml"),
)];

const PROCESS_PRESETS: &[(&str, &str)] =
    &[("default", include_str!("../data/process/default.toml"))];

const SCENARIO_PRESETS: &[(&str, &str)] = &[
    ("bee_tank", include_str!("../data/scenarios/bee_tank.toml")),
    (
        "sulawesi_tank",
        include_str!("../data/scenarios/sulawesi_tank.toml"),
    ),
    (
        "nano_cycle",
        include_str!("../data/scenarios/nano_cycle.toml"),
    ),
    (
        "medium_planted",
        include_str!("../data/scenarios/medium_planted.toml"),
    ),
    (
        "warm_room",
        include_str!("../data/scenarios/warm_room.toml"),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_range_diagnostics_use_explicit_warning_lines() -> Result<(), PresetError> {
        let registry = &[(
            "test",
            r#"
id = "test"
name = "Test"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.08
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.12
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
aob_k_tan_mg_n_per_l = 200.0

[param_meta.aob_k_tan_mg_n_per_l]
unit = "mg N/L"
valid_range = [0.1, 5.0]
"#,
        )];

        let (_preset, diagnostics) =
            load_validated_with_range_diagnostics::<ProcessParamsPreset, _, _>(
                "process",
                "test",
                registry,
                ProcessParamsPreset::validate,
                ProcessParamsPreset::check_ranges,
            )?;

        assert_eq!(diagnostics.len(), 1);
        assert!(
            diagnostics[0].contains("warning: preset `test` in category `process`"),
            "diagnostic should identify the preset: {}",
            diagnostics[0]
        );
        assert!(
            diagnostics[0].contains("aob_k_tan_mg_n_per_l"),
            "diagnostic should name the offending parameter: {}",
            diagnostics[0]
        );
        assert!(
            diagnostics[0].contains("200"),
            "diagnostic should include the out-of-range value: {}",
            diagnostics[0]
        );
        assert!(
            diagnostics[0].contains("0.1") && diagnostics[0].contains("5"),
            "diagnostic should include the valid range bounds: {}",
            diagnostics[0]
        );
        Ok(())
    }

    #[test]
    fn process_loader_migrates_legacy_kinetic_keys_before_range_checks() -> Result<(), PresetError>
    {
        let registry = &[(
            "legacy",
            r#"
id = "legacy"
name = "Legacy"
mineralization_rate_per_day = 0.15
nitrification_vmax = 0.08
reaeration_kla_base = 0.35
aeration_kla_boost = 0.9
background_bod_mg_o2_per_g_biomass_per_hour = 0.05
plant_photosynthesis_o2_mg_per_g_per_hour = 0.2
respiration_dic_rate_mg_c_per_g_per_hour = 0.08
photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.12
k_surface_w_per_m2_k = 10.0
k_wall_w_per_m2_k = 5.0
aob_k_tan_mg = 200.0

[param_meta.aob_k_tan_mg]
unit = "mg N/L"
valid_range = [0.1, 5.0]
"#,
        )];

        let (preset, diagnostics) = load_parsed_validated_with_range_diagnostics(
            "process",
            "legacy",
            registry,
            parse_process_params_preset,
            ProcessParamsPreset::validate,
            ProcessParamsPreset::check_ranges,
        )?;

        assert_eq!(preset.aob_k_tan_mg_n_per_l, 10.0);
        assert!(preset.param_meta.contains_key("aob_k_tan_mg_n_per_l"));
        assert!(!preset.param_meta.contains_key("aob_k_tan_mg"));
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].contains("parameter `aob_k_tan_mg_n_per_l` value 10"));
        Ok(())
    }

    #[test]
    fn shipped_param_meta_loaders_return_no_diagnostics() -> Result<(), PresetError> {
        assert!(load_source_water_with_diagnostics("moderate")?.1.is_empty());
        assert!(load_substrate_with_diagnostics("active_planted")?
            .1
            .is_empty());
        assert!(load_plant_with_diagnostics("fast_stem")?.1.is_empty());
        assert!(load_shrimp_with_diagnostics("neocaridina_davidi")?
            .1
            .is_empty());
        assert!(load_process_params_with_diagnostics("default")?
            .1
            .is_empty());
        Ok(())
    }

    #[test]
    fn the_catalog_and_the_species_a_save_may_hold_are_the_same() {
        let catalog = CARIDINA.iter().map(|species| species.id);
        assert!(["neocaridina_davidi"]
            .into_iter()
            .chain(catalog)
            .eq(shrimp_ids().iter().copied()));
    }
}
