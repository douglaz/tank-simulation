use std::collections::BTreeMap;

use tank_core::{
    AnimalState, FilterState, MicrobeState, PlantGuild, PlantGuildState, ProcessParams,
    ShrimpRuntimeParams, SimMeta, SimSeed, SourceWaterProfile, SubstrateLayerState, TankGeometry,
    TankState, WaterState,
};
use tank_data::{load_scenario, ScenarioPreset};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenarioGeometryOverrides {
    pub size_scale: f64,
    pub fill_ratio: f64,
}

impl Default for ScenarioGeometryOverrides {
    fn default() -> Self {
        Self {
            size_scale: 1.0,
            fill_ratio: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupSubstratePreset {
    InertSand,
    InertGravel,
    ActivePlanted,
    ActivePlantedWithCoarsePorous,
}

impl StartupSubstratePreset {
    pub const ALL: [Self; 4] = [
        Self::InertSand,
        Self::InertGravel,
        Self::ActivePlanted,
        Self::ActivePlantedWithCoarsePorous,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::InertSand => "inert_sand",
            Self::InertGravel => "inert_gravel",
            Self::ActivePlanted => "active_planted",
            Self::ActivePlantedWithCoarsePorous => "active_planted + coarse_porous",
        }
    }

    fn preset_ids(self) -> &'static [&'static str] {
        match self {
            Self::InertSand => &["inert_sand"],
            Self::InertGravel => &["inert_gravel"],
            Self::ActivePlanted => &["active_planted"],
            Self::ActivePlantedWithCoarsePorous => &["active_planted", "coarse_porous"],
        }
    }

    fn from_ids(ids: &[String]) -> Option<Self> {
        let ids = ids.iter().map(String::as_str).collect::<Vec<_>>();
        match ids.as_slice() {
            ["inert_sand"] => Some(Self::InertSand),
            ["inert_gravel"] => Some(Self::InertGravel),
            ["active_planted"] => Some(Self::ActivePlanted),
            ["active_planted", "coarse_porous"] => Some(Self::ActivePlantedWithCoarsePorous),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupPlantSelection {
    FastStemOnly,
    RootFeedingRosetteOnly,
    BothGuilds,
    None,
}

impl StartupPlantSelection {
    pub const ALL: [Self; 4] = [
        Self::FastStemOnly,
        Self::RootFeedingRosetteOnly,
        Self::BothGuilds,
        Self::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::FastStemOnly => "FastStem only",
            Self::RootFeedingRosetteOnly => "RootFeedingRosette only",
            Self::BothGuilds => "Both guilds",
            Self::None => "None",
        }
    }

    fn preset_ids(self) -> &'static [&'static str] {
        match self {
            Self::FastStemOnly => &["fast_stem"],
            Self::RootFeedingRosetteOnly => &["root_rosette"],
            Self::BothGuilds => &["fast_stem", "root_rosette"],
            Self::None => &[],
        }
    }

    fn from_ids(ids: &[String]) -> Option<Self> {
        let mut normalized = ids.iter().map(String::as_str).collect::<Vec<_>>();
        normalized.sort_unstable();
        match normalized.as_slice() {
            [] => Some(Self::None),
            ["fast_stem"] => Some(Self::FastStemOnly),
            ["root_rosette"] => Some(Self::RootFeedingRosetteOnly),
            ["fast_stem", "root_rosette"] => Some(Self::BothGuilds),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupLightPreset {
    Hours6,
    Hours8,
    Hours10,
    Hours12,
}

impl StartupLightPreset {
    pub const ALL: [Self; 4] = [Self::Hours6, Self::Hours8, Self::Hours10, Self::Hours12];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hours6 => "6h",
            Self::Hours8 => "8h",
            Self::Hours10 => "10h",
            Self::Hours12 => "12h",
        }
    }

    pub fn hours(self) -> f64 {
        match self {
            Self::Hours6 => 6.0,
            Self::Hours8 => 8.0,
            Self::Hours10 => 10.0,
            Self::Hours12 => 12.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupHeaterPreset {
    Off,
    Celsius24,
    Celsius25,
    Celsius26,
}

impl StartupHeaterPreset {
    pub const ALL: [Self; 4] = [Self::Off, Self::Celsius24, Self::Celsius25, Self::Celsius26];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Celsius24 => "24 C",
            Self::Celsius25 => "25 C",
            Self::Celsius26 => "26 C",
        }
    }

    pub fn setpoint_c(self) -> Option<f64> {
        match self {
            Self::Off => None,
            Self::Celsius24 => Some(24.0),
            Self::Celsius25 => Some(25.0),
            Self::Celsius26 => Some(26.0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartupOverrides {
    pub geometry: ScenarioGeometryOverrides,
    pub source_water_profile_id: Option<String>,
    pub substrate_preset: Option<StartupSubstratePreset>,
    pub plant_selection: Option<StartupPlantSelection>,
    pub filter_enabled: Option<bool>,
    pub light_preset: Option<StartupLightPreset>,
    pub heater_preset: Option<StartupHeaterPreset>,
    pub aeration_enabled: Option<bool>,
    pub initial_adult_shrimp_count: Option<u32>,
}

pub fn default_scenario_ids() -> &'static [&'static str] {
    tank_data::scenario_ids()
}

pub fn startup_source_water_ids() -> &'static [&'static str] {
    tank_data::source_water_ids()
}

pub fn load_named_scenario(id: &str) -> Result<ScenarioPreset, tank_data::PresetError> {
    load_scenario(id)
}

pub fn seeded_state_with_overrides(
    seed: SimSeed,
    scenario_id: &str,
    overrides: ScenarioGeometryOverrides,
) -> Result<TankState, tank_data::PresetError> {
    seeded_state_with_full_overrides(
        seed,
        scenario_id,
        StartupOverrides {
            geometry: overrides,
            ..StartupOverrides::default()
        },
    )
}

pub fn seeded_state_with_full_overrides(
    seed: SimSeed,
    scenario_id: &str,
    overrides: StartupOverrides,
) -> Result<TankState, tank_data::PresetError> {
    validate_geometry_overrides(scenario_id, overrides.geometry)?;
    let mut scenario = load_named_scenario(scenario_id)?;
    scenario.tank_length_cm *= overrides.geometry.size_scale;
    scenario.tank_width_cm *= overrides.geometry.size_scale;
    scenario.tank_height_cm *= overrides.geometry.size_scale;
    scenario.fill_height_cm =
        (scenario.fill_height_cm * overrides.geometry.size_scale * overrides.geometry.fill_ratio)
            .min(scenario.tank_height_cm);

    // Scale substrate nutrient stores proportionally to the footprint change.
    // Preset charges are absolute totals designed for size_scale=1.0; a larger
    // footprint should carry proportionally more nutrients.
    let area_scale = overrides.geometry.size_scale * overrides.geometry.size_scale;

    let mut state = materialize_scenario(seed, scenario)?;
    apply_startup_overrides(&mut state, overrides)?;
    if (area_scale - 1.0).abs() > f64::EPSILON {
        for layer in &mut state.substrate_layers {
            layer.nutrient_store_mg_n_total *= area_scale;
            layer.nutrient_store_mg_p_total *= area_scale;
        }
    }

    validate_scenario_state(&mut state, scenario_id)?;
    Ok(state)
}

pub fn startup_defaults_for_scenario(
    scenario_id: &str,
) -> Result<StartupOverrides, tank_data::PresetError> {
    let scenario = load_named_scenario(scenario_id)?;
    let substrate_preset =
        StartupSubstratePreset::from_ids(&scenario.substrate_ids).ok_or_else(|| {
            tank_data::PresetError::Validation {
                category: "scenarios",
                id: scenario_id.to_string(),
                message: format!(
                    "startup template does not support substrate combination {:?}",
                    scenario.substrate_ids
                ),
            }
        })?;
    let plant_selection =
        StartupPlantSelection::from_ids(&scenario.plant_ids).ok_or_else(|| {
            tank_data::PresetError::Validation {
                category: "scenarios",
                id: scenario_id.to_string(),
                message: format!(
                    "startup template does not support plant combination {:?}",
                    scenario.plant_ids
                ),
            }
        })?;

    let (light_preset, heater_preset, aeration_enabled, initial_adult_shrimp_count) =
        match scenario_id {
            "medium_planted" => (
                StartupLightPreset::Hours10,
                StartupHeaterPreset::Celsius25,
                false,
                10,
            ),
            "warm_room" => (
                StartupLightPreset::Hours8,
                StartupHeaterPreset::Off,
                true,
                5,
            ),
            _ => (
                StartupLightPreset::Hours6,
                StartupHeaterPreset::Off,
                false,
                0,
            ),
        };

    Ok(StartupOverrides {
        geometry: ScenarioGeometryOverrides::default(),
        source_water_profile_id: Some(scenario.source_water_id),
        substrate_preset: Some(substrate_preset),
        plant_selection: Some(plant_selection),
        filter_enabled: Some(true),
        light_preset: Some(light_preset),
        heater_preset: Some(heater_preset),
        aeration_enabled: Some(aeration_enabled),
        initial_adult_shrimp_count: Some(initial_adult_shrimp_count),
    })
}

/// Materializes a scenario preset into a fully resolved `TankState`.
///
/// - Geometry comes from the scenario.
/// - `environment.ambient_temp_c` comes from the scenario.
/// - Initial `WaterState` totals come from the source-water profile × fill volume.
/// - Substrate layers come from the scenario's substrate preset IDs.
/// - Plant guilds come from the scenario's plant preset IDs.
/// - Source-water catalog is populated with all known source-water presets.
/// - Process parameters come from the scenario's process params preset.
pub fn seeded_state(seed: SimSeed, scenario_id: &str) -> Result<TankState, tank_data::PresetError> {
    let scenario = load_named_scenario(scenario_id)?;
    let mut state = materialize_scenario(seed, scenario)?;
    validate_scenario_state(&mut state, scenario_id)?;
    Ok(state)
}

fn validate_scenario_state(
    state: &mut TankState,
    scenario_id: &str,
) -> Result<(), tank_data::PresetError> {
    tank_core::enforce_invariants(state).map_err(|error| tank_data::PresetError::Validation {
        category: "scenarios",
        id: scenario_id.to_owned(),
        message: error.to_string(),
    })
}

fn materialize_scenario(
    seed: SimSeed,
    scenario: ScenarioPreset,
) -> Result<TankState, tank_data::PresetError> {
    // Geometry
    let geometry = TankGeometry {
        length_cm: scenario.tank_length_cm,
        width_cm: scenario.tank_width_cm,
        height_cm: scenario.tank_height_cm,
        fill_height_cm: scenario.fill_height_cm,
        glass_thickness_mm: 5.0,
        open_top: true,
        lid_exchange_factor: 0.25,
    };

    // Source water profile for initial fill
    let source_water_preset = tank_data::load_source_water(&scenario.source_water_id)?;
    let source_profile = SourceWaterProfile::from(&source_water_preset);

    // Initial water state from source-water profile
    let water = WaterState::from_source_profile(&source_profile, &geometry);

    // Build source-water catalog with all known presets
    let mut source_water_catalog = BTreeMap::new();
    for sw_id in tank_data::source_water_ids() {
        let sw_preset = tank_data::load_source_water(sw_id)?;
        source_water_catalog.insert(sw_id.to_string(), SourceWaterProfile::from(&sw_preset));
    }

    // Process parameters
    let process_preset = tank_data::load_process_params(&scenario.process_params_id)?;
    let process_params = ProcessParams::from(&process_preset);

    // Substrate layers
    let substrate_layers = build_substrate_layers(&geometry, &scenario.substrate_ids)?;

    // Plant guilds
    let plant_guilds = build_plant_guilds(&scenario.plant_ids, &substrate_layers, true)?;

    // Shrimp species parameters
    let shrimp_preset = tank_data::load_shrimp(&scenario.shrimp_profile_id)?;
    let shrimp_params = ShrimpRuntimeParams::from(&shrimp_preset);

    // Environment
    let environment = tank_core::EnvironmentState {
        ambient_temp_c: scenario.ambient_temp_c,
        ..Default::default()
    };

    let mut state = TankState::new(seed);
    if scenario.id == "nano_cycle" {
        // Trace inoculum (g active dry biomass), fitted to fishless succession.
        state.microbe.ammonia_oxidizer_biomass_g = 0.0000002;
        state.microbe.nitrite_oxidizer_biomass_g = 0.000018;
        state.microbe.comammox_biomass_g = 0.00000003;
        state.filter_state.biofilter_maturity_index = 0.0;
    }
    state.meta = SimMeta {
        scenario_id: Some(scenario.id),
        notes: Some(scenario.name),
    };
    state.geometry = geometry;
    state.environment = environment;
    state.water = water;
    state.substrate_layers = substrate_layers;
    state.plant_guilds = plant_guilds;
    state.source_water_catalog = source_water_catalog;
    state.process_params = process_params;
    state.shrimp_params = shrimp_params;

    // Seed stability tracker baselines from actual water state to prevent
    // false chemistry-swing detection on the first update.
    let volume_l = state.geometry.water_volume_l();
    state
        .stability_tracker
        .seed_from_water(&state.water, volume_l);

    Ok(state)
}

fn apply_startup_overrides(
    state: &mut TankState,
    overrides: StartupOverrides,
) -> Result<(), tank_data::PresetError> {
    if let Some(source_water_id) = overrides.source_water_profile_id.as_deref() {
        let profile = if let Some(existing) = state.source_water_catalog.get(source_water_id) {
            existing.clone()
        } else {
            let preset = tank_data::load_source_water(source_water_id)?;
            let profile = SourceWaterProfile::from(&preset);
            state
                .source_water_catalog
                .insert(source_water_id.to_string(), profile.clone());
            profile
        };
        state.water = WaterState::from_source_profile(&profile, &state.geometry);
    }

    if let Some(substrate_preset) = overrides.substrate_preset {
        let substrate_ids = substrate_preset
            .preset_ids()
            .iter()
            .map(|id| (*id).to_string())
            .collect::<Vec<_>>();
        state.substrate_layers = build_substrate_layers(&state.geometry, &substrate_ids)?;
    }

    if overrides.substrate_preset.is_some() || overrides.plant_selection.is_some() {
        let plant_ids = if let Some(plant_selection) = overrides.plant_selection {
            plant_selection
                .preset_ids()
                .iter()
                .map(|id| (*id).to_string())
                .collect::<Vec<_>>()
        } else {
            state
                .plant_guilds
                .iter()
                .map(|plant| match plant.guild {
                    PlantGuild::FastStem => "fast_stem".to_string(),
                    PlantGuild::RootFeedingRosette => "root_rosette".to_string(),
                })
                .collect::<Vec<_>>()
        };
        state.plant_guilds = build_plant_guilds(&plant_ids, &state.substrate_layers, false)?;
    }

    if let Some(filter_enabled) = overrides.filter_enabled {
        state.hardware.filter.enabled = filter_enabled;
        if filter_enabled {
            if state.hardware.filter.flow_lph <= 0.0 {
                state.hardware.filter.flow_lph = 200.0;
            }
        } else {
            state.hardware.filter.flow_lph = 0.0;
        }
    }

    if let Some(light_preset) = overrides.light_preset {
        state.hardware.light.enabled = true;
        state.hardware.light.photoperiod_hours = light_preset.hours();
    }

    if let Some(heater_preset) = overrides.heater_preset {
        match heater_preset.setpoint_c() {
            Some(setpoint_c) => {
                state.hardware.heater.enabled = true;
                state.hardware.heater.setpoint_c = setpoint_c;
            }
            None => {
                state.hardware.heater.enabled = false;
                state.hardware.heater.setpoint_c = 24.0;
            }
        }
        state.hardware.heater.last_output_w = 0.0;
    }

    if let Some(aeration_enabled) = overrides.aeration_enabled {
        state.hardware.aeration.enabled = aeration_enabled;
        state.hardware.aeration.intensity = if aeration_enabled { 0.35 } else { 0.0 };
    }

    if let Some(initial_adult_shrimp_count) = overrides.initial_adult_shrimp_count {
        state.animal = AnimalState::with_adults(initial_adult_shrimp_count);
    }

    // Reseed stability baselines so that overridden water chemistry is not
    // treated as a "swing" on the first daily update.
    let volume_l = state.geometry.water_volume_l();
    state
        .stability_tracker
        .seed_from_water(&state.water, volume_l);

    Ok(())
}

fn build_substrate_layers(
    geometry: &TankGeometry,
    substrate_ids: &[String],
) -> Result<Vec<SubstrateLayerState>, tank_data::PresetError> {
    let mut substrate_layers = Vec::new();
    let footprint = geometry.footprint_area_cm2();
    for sub_id in substrate_ids {
        let sub_preset = tank_data::load_substrate(sub_id)?;
        substrate_layers.push(SubstrateLayerState {
            kind: match sub_preset.id.as_str() {
                "inert_sand" => tank_core::SubstrateKind::InertSand,
                "inert_gravel" => tank_core::SubstrateKind::InertGravel,
                "active_planted" => tank_core::SubstrateKind::ActivePlanted,
                "coarse_porous" => tank_core::SubstrateKind::CoarsePorous,
                other => {
                    return Err(tank_data::PresetError::Validation {
                        category: "substrate",
                        id: other.to_string(),
                        message: format!("unsupported substrate kind: `{other}`"),
                    });
                }
            },
            depth_cm: sub_preset.depth_cm,
            nutrient_store_mg_n_total: sub_preset.nutrient_charge_mg_n_total,
            nutrient_store_mg_p_total: sub_preset.nutrient_charge_mg_p_total,
            cation_exchange_capacity_index: sub_preset.cation_exchange_capacity_index,
            detritus_trapping_index: sub_preset.detritus_trapping_index,
            colonizable_area_cm2: footprint * sub_preset.colonizable_area_factor,
            low_oxygen_tendency_index: sub_preset.low_oxygen_tendency_index,
            grazing_surface_index: sub_preset.grazing_surface_index,
        });
    }
    if substrate_layers.is_empty() {
        substrate_layers.push(SubstrateLayerState::default());
    }
    Ok(substrate_layers)
}

fn build_plant_guilds(
    plant_ids: &[String],
    substrate_layers: &[SubstrateLayerState],
    include_default_when_empty: bool,
) -> Result<Vec<PlantGuildState>, tank_data::PresetError> {
    let mut plant_guilds = Vec::new();
    for plant_id in plant_ids {
        let plant_preset = tank_data::load_plant(plant_id)?;
        let guild = match plant_preset.guild.as_str() {
            "FastStem" => PlantGuild::FastStem,
            "RootFeedingRosette" => PlantGuild::RootFeedingRosette,
            other => {
                return Err(tank_data::PresetError::Validation {
                    category: "plants",
                    id: plant_id.clone(),
                    message: format!("unsupported plant guild: `{other}`"),
                });
            }
        };
        plant_guilds.push(PlantGuildState {
            guild,
            biomass_g: 5.0,
            health_index: 0.8,
            crowding_index: 0.1,
            habitat_index: if guild == PlantGuild::RootFeedingRosette {
                root_rosette_habitat_index(substrate_layers)
            } else {
                0.8
            },
            water_column_uptake_bias: Some(plant_preset.water_column_uptake_bias),
            substrate_uptake_bias: Some(plant_preset.substrate_uptake_bias),
        });
    }
    if plant_guilds.is_empty() && include_default_when_empty {
        plant_guilds.push(PlantGuildState::default());
    }
    Ok(plant_guilds)
}

fn root_rosette_habitat_index(substrate_layers: &[SubstrateLayerState]) -> f64 {
    substrate_layers
        .iter()
        .map(|layer| layer.cation_exchange_capacity_index)
        .fold(0.0_f64, f64::max)
        .max(0.3)
}

fn validate_geometry_overrides(
    scenario_id: &str,
    overrides: ScenarioGeometryOverrides,
) -> Result<(), tank_data::PresetError> {
    if !overrides.size_scale.is_finite() || overrides.size_scale <= 0.0 {
        return Err(tank_data::PresetError::Validation {
            category: "scenarios",
            id: scenario_id.to_string(),
            message: format!(
                "size_scale must be finite and > 0.0, got {}",
                overrides.size_scale
            ),
        });
    }

    if !overrides.fill_ratio.is_finite() || !(0.1..=1.0).contains(&overrides.fill_ratio) {
        return Err(tank_data::PresetError::Validation {
            category: "scenarios",
            id: scenario_id.to_string(),
            message: format!(
                "fill_ratio must be finite and in 0.1..=1.0, got {}",
                overrides.fill_ratio
            ),
        });
    }

    Ok(())
}

/// Creates a deterministic cycling fixture pair: one seeded, one unseeded.
/// Both tanks are otherwise identical (~20L nano tank with moderate source water,
/// fed daily, with aeration enabled).
/// The seeded tank starts with elevated nitrifier biomass and higher maturity;
/// the unseeded tank starts with minimal microbes and low maturity.
pub fn cycling_fixture_pair(seed: SimSeed) -> (TankState, TankState) {
    let base = cycling_base_state(seed);

    let mut seeded = base.clone();
    seeded.meta.scenario_id = Some("cycling_seeded".to_string());
    // Seeded: same decomposer biomass but much higher nitrifier biomass + maturity
    seeded.microbe = MicrobeState {
        decomposer_biomass_g: 0.1,
        ammonia_oxidizer_biomass_g: 0.001,
        nitrite_oxidizer_biomass_g: 0.000375,
        comammox_biomass_g: 0.00025,
        maturity_index: 0.6,
    };
    seeded.filter_state = FilterState {
        biofilter_maturity_index: 0.6,
        clogging_index: 0.0,
        seeded_biomass_index: 0.8,
    };

    let mut unseeded = base;
    unseeded.meta.scenario_id = Some("cycling_unseeded".to_string());
    // Unseeded: same decomposer biomass but minimal nitrifier biomass + maturity
    unseeded.microbe = MicrobeState {
        decomposer_biomass_g: 0.1,
        ammonia_oxidizer_biomass_g: 0.000025,
        nitrite_oxidizer_biomass_g: 0.0000125,
        comammox_biomass_g: 0.000005,
        maturity_index: 0.05,
    };
    unseeded.filter_state = FilterState {
        biofilter_maturity_index: 0.05,
        clogging_index: 0.0,
        seeded_biomass_index: 0.0,
    };

    (seeded, unseeded)
}

/// Base state shared by both cycling fixtures.
fn cycling_base_state(seed: SimSeed) -> TankState {
    let geometry = TankGeometry {
        length_cm: 30.0,
        width_cm: 25.0,
        height_cm: 30.0,
        fill_height_cm: 26.0,
        glass_thickness_mm: 5.0,
        open_top: true,
        lid_exchange_factor: 0.25,
    };

    let water = WaterState::default_for_geometry(&geometry);

    let mut state = TankState::new(seed);
    state.geometry = geometry;
    state.water = water;
    state.water.temperature_c = 25.0;
    state.environment.ambient_temp_c = 25.0;

    // Enable moderate aeration
    state.hardware.aeration.enabled = true;
    state.hardware.aeration.intensity = 0.3;

    // Single fast-stem plant
    state.plant_guilds = vec![PlantGuildState {
        guild: PlantGuild::FastStem,
        biomass_g: 3.0,
        health_index: 0.8,
        crowding_index: 0.1,
        habitat_index: 0.8,
        water_column_uptake_bias: Some(0.9),
        substrate_uptake_bias: Some(0.2),
    }];

    state.process_params = ProcessParams::default();

    // Re-seed stability baseline after replacing geometry/water above.
    let volume_l = state.geometry.water_volume_l();
    state
        .stability_tracker
        .seed_from_water(&state.water, volume_l);

    state
}
