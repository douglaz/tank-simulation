use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::rng::{SimRng, SimSeed};

use super::{
    find_habitat, glass, AlgaeState, AnimalState, BudgetTotals, ConcentrationView, DetritusState,
    EnvironmentState, FilterState, GlassCells, GlassPane, GlassPart, GlassPatches, HabitatEntry,
    HabitatKind, HabitatMap, HardwareState, MicrobeState, MicrofaunaState, OrganicMass, PlantGuild,
    PlantGuildState, ProcessParams, ShrimpRuntimeParams, SimEvent, SourceWaterProfile,
    StabilityTracker, SubstrateKind, SubstrateLayerState, SubstrateZone, SubstrateZoneGeometry,
    SubstrateZoneNutrientAvailability, TankGeometry, WaterState,
};

/// Upper sides of the stones and wood that the page draws, against the floor: 0.48 to 0.53 in three tanks.
const MOSS_GROUND_PER_FLOOR: f64 = 0.5;
/// A moss canopy weighs 68 to 235 g/m² dry (ten land mosses, Waite and Sack 2010).
const FULL_MOSS_G_PER_M2: f64 = 150.0;

/// What the copies of a state share until one of them writes to it. Every hour keeps a copy for the
/// way back, and most hours leave this alone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Shared<T>(Arc<T>);

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl<T> From<T> for Shared<T> {
    fn from(value: T) -> Self {
        Self(Arc::new(value))
    }
}

/// Biofilm that no wipe gets off the glass, too thin for a shrimp to stop at.
const BIOFILM_LEFT_G_PER_M2: f64 = 0.01;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct SimMeta {
    pub scenario_id: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TankState {
    pub meta: SimMeta,
    pub geometry: TankGeometry,
    pub environment: EnvironmentState,
    pub hardware: HardwareState,
    pub water: WaterState,
    pub substrate_layers: Vec<SubstrateLayerState>,
    pub filter_state: FilterState,
    pub plant_guilds: Vec<PlantGuildState>,
    pub algae: AlgaeState,
    pub microbe: MicrobeState,
    pub microfauna: MicrofaunaState,
    pub animal: AnimalState,
    pub detritus: DetritusState,
    pub event_log: Vec<SimEvent>,
    pub last_event_day: Shared<BTreeMap<String, u32>>,
    pub rng: SimRng,
    /// Runtime-resolved source-water catalog keyed by preset id.
    pub source_water_catalog: Shared<BTreeMap<String, SourceWaterProfile>>,
    /// Runtime-resolved process parameters for heat transfer and chemistry systems.
    pub process_params: ProcessParams,
    /// Materialized shrimp species parameters for deterministic save/load.
    pub shrimp_params: ShrimpRuntimeParams,
    /// Tracks recent chemistry swings for shrimp stress.
    pub stability_tracker: StabilityTracker,
    /// Derived serialized habitat registry: colonizable areas and exposure
    /// modifiers for each ecological zone. Refresh whenever geometry,
    /// hardware, substrate, filter state, or plant state changes.
    pub habitat_registry: Vec<HabitatEntry>,
    /// Cumulative nitrogen permanently removed from the system as N₂ gas
    /// via denitrification (mg N). This is an explicit export pathway in
    /// the nitrogen budget — not recycled, not unexplained loss.
    pub cumulative_n2_export_mg_n: f64,
    /// How the growth lies on panes that were cleaned in part. Empty while every pane is even.
    pub glass_patches: GlassPatches,
}

impl TankState {
    pub fn new(seed: SimSeed) -> Self {
        let geometry = TankGeometry::default();
        let default_substrate = SubstrateLayerState::default();
        let substrate_layers = vec![SubstrateLayerState {
            colonizable_area_cm2: default_substrate
                .derived_colonizable_area_cm2(geometry.footprint_area_cm2()),
            ..default_substrate
        }];
        let water = WaterState::default_for_volume_l(
            geometry.water_volume_l_with_substrate_depth(
                substrate_layers
                    .iter()
                    .map(|layer| layer.depth_cm.max(0.0))
                    .sum(),
            ),
        );
        let mut state = Self {
            meta: SimMeta::default(),
            geometry: geometry.clone(),
            environment: EnvironmentState::default(),
            hardware: HardwareState::default(),
            water,
            substrate_layers,
            filter_state: FilterState::default(),
            plant_guilds: vec![
                PlantGuildState::default(),
                PlantGuildState {
                    guild: PlantGuild::RootFeedingRosette,
                    biomass_g: 3.0,
                    tissue_mg_per_g: crate::FULL_PLANT_TISSUE,
                    health_index: 0.8,
                    crowding_index: 0.1,
                    habitat_index: 0.7,
                    water_column_uptake_bias: Some(0.3),
                    substrate_uptake_bias: Some(0.9),
                },
            ],
            algae: AlgaeState::default(),
            microbe: MicrobeState::default(),
            microfauna: MicrofaunaState::default(),
            animal: AnimalState::default(),
            detritus: DetritusState::default(),
            event_log: Vec::new(),
            last_event_day: Default::default(),
            rng: SimRng::new(seed),
            source_water_catalog: Default::default(),
            process_params: ProcessParams::default(),
            shrimp_params: ShrimpRuntimeParams::default(),
            stability_tracker: StabilityTracker::default(),
            habitat_registry: Vec::new(),
            cumulative_n2_export_mg_n: 0.0,
            glass_patches: GlassPatches::new(),
        };
        // Seed stability baseline from the freshly built water state so the
        // first daily update does not register a false chemistry swing.
        state.reseed_stability_tracker();
        state.refresh_habitat_registry();
        state
    }

    pub fn seeded_example(seed: SimSeed) -> Self {
        let mut state = Self::new(seed);
        let old_volume_l = state.water_volume_l();
        state.meta.scenario_id = Some("seeded_example".to_string());
        state.substrate_layers = vec![
            SubstrateLayerState {
                kind: SubstrateKind::ActivePlanted,
                depth_cm: 2.0,
                nutrient_store_mg_n_total: 40.0,
                nutrient_store_mg_p_total: 10.0,
                exchangeable_ammonia_mg_n_total: 0.0,
                acidity: Default::default(),
                organic_matter: Default::default(),
                cation_exchange_capacity_index: 0.8,
                detritus_trapping_index: 0.4,
                colonizable_area_factor: SubstrateKind::ActivePlanted
                    .default_colonizable_area_factor(),
                colonizable_area_cm2: 400.0,
                low_oxygen_tendency_index: 0.5,
                grazing_surface_index: 0.5,
                porosity: SubstrateKind::ActivePlanted.default_porosity(),
                o2_penetration_depth_cm: 2.0,
            },
            SubstrateLayerState {
                kind: SubstrateKind::CoarsePorous,
                depth_cm: 1.0,
                nutrient_store_mg_n_total: 5.0,
                nutrient_store_mg_p_total: 1.0,
                exchangeable_ammonia_mg_n_total: 0.0,
                acidity: Default::default(),
                organic_matter: Default::default(),
                cation_exchange_capacity_index: 0.2,
                detritus_trapping_index: 0.6,
                colonizable_area_factor: SubstrateKind::CoarsePorous
                    .default_colonizable_area_factor(),
                colonizable_area_cm2: 250.0,
                low_oxygen_tendency_index: 0.6,
                grazing_surface_index: 0.7,
                porosity: SubstrateKind::CoarsePorous.default_porosity(),
                o2_penetration_depth_cm: 1.0,
            },
        ];
        let volume_l = state.water_volume_l();
        state
            .water
            .rescale_totals_for_volume(old_volume_l, volume_l);
        state.reseed_stability_tracker();
        state.refresh_habitat_registry();
        state
    }

    pub fn avg_substrate_index<F>(&self, select: F) -> f64
    where
        F: Fn(&SubstrateLayerState) -> f64,
    {
        if self.substrate_layers.is_empty() {
            return 0.0;
        }

        let total_depth: f64 = self
            .substrate_layers
            .iter()
            .map(|layer| layer.depth_cm.max(0.0))
            .sum();
        if total_depth <= f64::EPSILON {
            return 0.0;
        }

        let weighted_sum = self
            .substrate_layers
            .iter()
            .map(|layer| layer.depth_cm.max(0.0) * select(layer).clamp(0.0, 1.0))
            .sum::<f64>();

        (weighted_sum / total_depth).clamp(0.0, 1.0)
    }

    pub fn substrate_depth_cm(&self) -> f64 {
        self.substrate_layers
            .iter()
            .map(|layer| layer.depth_cm.max(0.0))
            .sum()
    }

    pub fn substrate_volume_l(&self) -> f64 {
        self.geometry
            .substrate_displacement_l(self.substrate_depth_cm())
            .max(0.0)
    }

    pub fn water_volume_l(&self) -> f64 {
        self.geometry
            .water_volume_l_with_substrate_depth(self.substrate_depth_cm())
            .max(0.0)
    }

    pub fn water_depth_above_substrate_cm(&self) -> f64 {
        (self.geometry.fill_height_cm - self.substrate_depth_cm())
            .clamp(0.0, self.geometry.fill_height_cm.max(0.0))
    }

    /// Canonical shared O₂ penetration boundary depth (cm below the
    /// substrate surface) for the full stacked substrate bed.
    pub fn substrate_o2_penetration_depth_cm(&self) -> f64 {
        let total_depth_cm = self.substrate_depth_cm();
        if total_depth_cm <= f64::EPSILON {
            return 0.0;
        }

        self.substrate_layers
            .iter()
            .map(|layer| layer.resolved_o2_penetration_depth_cm(total_depth_cm))
            .fold(total_depth_cm, f64::min)
            .clamp(0.0, total_depth_cm)
    }

    pub fn substrate_zone_geometry(&self, zone: SubstrateZone) -> SubstrateZoneGeometry {
        let footprint_area_cm2 = self.geometry.footprint_area_cm2();
        let o2_penetration_depth_cm = self.substrate_o2_penetration_depth_cm();
        let mut geometry = SubstrateZoneGeometry::default();
        let mut layer_top_depth_cm = 0.0;

        for layer in &self.substrate_layers {
            geometry.depth_cm +=
                layer.zone_depth_cm(layer_top_depth_cm, o2_penetration_depth_cm, zone);
            geometry.volume_cm3 += layer.zone_volume_cm3(
                layer_top_depth_cm,
                o2_penetration_depth_cm,
                footprint_area_cm2,
                zone,
            );
            geometry.pore_volume_cm3 += layer.zone_pore_volume_cm3(
                layer_top_depth_cm,
                o2_penetration_depth_cm,
                footprint_area_cm2,
                zone,
            );
            geometry.colonizable_area_cm2 += layer.zone_colonizable_area_cm2(
                layer_top_depth_cm,
                o2_penetration_depth_cm,
                footprint_area_cm2,
                zone,
            );
            layer_top_depth_cm += layer.depth_cm.max(0.0);
        }

        geometry
    }

    pub fn substrate_oxic_zone_geometry(&self) -> SubstrateZoneGeometry {
        self.substrate_zone_geometry(SubstrateZone::Oxic)
    }

    pub fn substrate_suboxic_zone_geometry(&self) -> SubstrateZoneGeometry {
        self.substrate_zone_geometry(SubstrateZone::Suboxic)
    }

    pub fn substrate_oxic_volume_cm3(&self) -> f64 {
        self.substrate_oxic_zone_geometry().volume_cm3
    }

    pub fn substrate_suboxic_volume_cm3(&self) -> f64 {
        self.substrate_suboxic_zone_geometry().volume_cm3
    }

    pub fn substrate_oxic_pore_volume_cm3(&self) -> f64 {
        self.substrate_oxic_zone_geometry().pore_volume_cm3
    }

    pub fn substrate_suboxic_pore_volume_cm3(&self) -> f64 {
        self.substrate_suboxic_zone_geometry().pore_volume_cm3
    }

    pub fn substrate_zone_nutrient_availability(
        &self,
        zone: SubstrateZone,
    ) -> SubstrateZoneNutrientAvailability {
        let footprint_area_m2 = self.geometry.footprint_area_m2();
        let o2_penetration_depth_cm = self.substrate_o2_penetration_depth_cm();
        let mut nutrients = SubstrateZoneNutrientAvailability::default();
        let mut layer_top_depth_cm = 0.0;

        for layer in &self.substrate_layers {
            let layer_nutrients = layer.zone_nutrient_availability(
                layer_top_depth_cm,
                o2_penetration_depth_cm,
                footprint_area_m2,
                zone,
            );
            nutrients.nitrogen_mg_total += layer_nutrients.nitrogen_mg_total;
            nutrients.phosphorus_mg_total += layer_nutrients.phosphorus_mg_total;
            layer_top_depth_cm += layer.depth_cm.max(0.0);
        }

        nutrients.nitrogen_mg_per_m2 =
            area_density_mg_per_m2(nutrients.nitrogen_mg_total, footprint_area_m2);
        nutrients.phosphorus_mg_per_m2 =
            area_density_mg_per_m2(nutrients.phosphorus_mg_total, footprint_area_m2);

        nutrients
    }

    pub fn substrate_oxic_nutrient_availability(&self) -> SubstrateZoneNutrientAvailability {
        self.substrate_zone_nutrient_availability(SubstrateZone::Oxic)
    }

    pub fn substrate_suboxic_nutrient_availability(&self) -> SubstrateZoneNutrientAvailability {
        self.substrate_zone_nutrient_availability(SubstrateZone::Suboxic)
    }

    /// Crumbs in the open water. The others lie on the floor, where they neither dim the light nor reach the filter.
    pub fn drifting_crumbs_g(&self) -> f64 {
        self.process_params.drifting_crumb_share * self.detritus.fine_detritus_g_total()
    }

    /// Extinction coefficient k (1/cm) for Beer-Lambert light attenuation.
    ///
    /// k = k_water + k_algae × \[algae\] + k_doc × \[DOC\] + k_detritus × \[drifting crumbs\]
    ///
    /// where brackets denote concentrations derived from biomass totals and
    /// water volume.
    pub fn extinction_coefficient(&self) -> f64 {
        let volume_l = self.water_volume_l().max(f64::EPSILON);
        let algae_conc = self.algae.suspended_biomass_g / volume_l;
        let doc_conc = self.water.dissolved_organic_carbon_mg_c_total / volume_l;
        let detritus_conc = self.drifting_crumbs_g() / volume_l;
        (self.process_params.base_extinction_coeff_per_cm
            + self.process_params.algae_extinction_coeff_per_cm_per_g_l * algae_conc
            + self.process_params.doc_extinction_coeff_per_cm_per_mg_c_l * doc_conc
            + self.process_params.detritus_extinction_coeff_per_cm_per_g_l * detritus_conc)
            .max(0.0)
    }

    /// How far the plants of the bed fill their room. Moss stands on stones and wood and takes none of it.
    pub fn derived_plant_crowding_index(&self) -> f64 {
        let surface_area_m2 = self.geometry.footprint_area_m2().max(f64::MIN_POSITIVE);
        let rooted = |plant: &&PlantGuildState| plant.guild != PlantGuild::Moss;
        let total_plant_biomass_g: f64 = (self.plant_guilds.iter().filter(rooted))
            .map(|plant| plant.biomass_g)
            .sum();
        (total_plant_biomass_g
            / (surface_area_m2 * self.process_params.plant_crowding_biomass_g_per_m2.max(1.0)))
        .clamp(0.0, 1.0)
    }

    /// The stones and wood that moss can cover, cm². A geometry that counts none still has those of the picture.
    pub fn moss_ground_cm2(&self) -> f64 {
        let counted = self.geometry.hardscape_area_cm2;
        if counted > 0.0 {
            counted
        } else {
            MOSS_GROUND_PER_FLOOR * self.geometry.footprint_area_cm2()
        }
        .max(f64::MIN_POSITIVE)
    }

    /// Dry mass of moss that covers all its ground in full cushions.
    pub fn full_moss_g(&self) -> f64 {
        FULL_MOSS_G_PER_M2 * self.moss_ground_cm2() / 1e4
    }

    pub fn substrate_n_mg_n_per_m2(&self) -> f64 {
        area_density_mg_per_m2(
            self.substrate_layers
                .iter()
                .map(|layer| layer.nutrient_store_mg_n_total)
                .sum(),
            self.geometry.footprint_area_m2(),
        )
    }

    pub fn substrate_p_mg_p_per_m2(&self) -> f64 {
        area_density_mg_per_m2(
            self.substrate_layers
                .iter()
                .map(|layer| layer.nutrient_store_mg_p_total)
                .sum(),
            self.geometry.footprint_area_m2(),
        )
    }

    pub fn reseed_stability_tracker(&mut self) {
        let volume_l = self.water_volume_l();
        self.stability_tracker
            .seed_from_water(&self.water, volume_l);
        self.animal
            .seed_acclimation_from_water(&self.water, volume_l);
    }

    pub fn reseed_shrimp_acclimation(&mut self) {
        let volume_l = self.water_volume_l();
        self.animal
            .seed_acclimation_from_water(&self.water, volume_l);
    }

    pub(crate) fn refresh_habitat_caches(&mut self) {
        let crowding_index = self.derived_plant_crowding_index();
        for plant in &mut self.plant_guilds {
            plant.crowding_index = crowding_index;
        }
        let footprint_area_cm2 = self.geometry.footprint_area_cm2();
        for layer in &mut self.substrate_layers {
            layer.colonizable_area_factor = layer.resolved_colonizable_area_factor();
            layer.colonizable_area_cm2 = layer.derived_colonizable_area_cm2(footprint_area_cm2);
        }
        let before = super::habitat::hard_areas_cm2(&self.habitat_registry);
        self.habitat_registry = super::habitat::compute_habitat_registry(self);
        let areas = super::habitat::hard_areas_cm2(&self.habitat_registry);
        // A new tank, another geometry or a save from before the panes were apart: what grows on
        // glass and hardscape covers the surfaces that there are now evenly.
        if before
            .iter()
            .zip(&areas)
            .any(|(a, b)| (a - b).abs() > 1e-9 * b)
        {
            super::biology::spread_evenly(&mut self.algae.periphyton_by_habitat, &areas);
            super::biology::spread_evenly(&mut self.microbe.decomposer_by_habitat, &areas);
            self.glass_patches.clear();
        }
    }

    pub fn refresh_habitat_registry(&mut self) {
        self.refresh_habitat_caches();

        // Reconcile per-habitat pools against the refreshed registry.
        self.ensure_habitat_pools();
    }

    /// Cut a share of every plant. Returns the dry mass of the cuttings and what is in them.
    pub(crate) fn trim_plants(&mut self, fraction: f64) -> (f64, OrganicMass) {
        let mut trimmed_g = 0.0;
        let mut cuttings = OrganicMass::default();
        for plant in &mut self.plant_guilds {
            let trimmed = plant.biomass_g * fraction;
            plant.biomass_g -= trimmed;
            trimmed_g += trimmed;
            cuttings += OrganicMass::plant(trimmed, plant.tissue_mg_per_g);
        }
        (trimmed_g, cuttings)
    }

    /// Scrape `fraction` of the algae and biofilm off `part` of `pane`. Returns the grams that settle
    /// as fine detritus. A thorough wipe takes every alga, for spores settle on clean glass, but
    /// leaves a trace of biofilm, which only grows from what is there.
    pub fn clean_glass(&mut self, pane: GlassPane, part: &GlassPart, fraction: f64) -> f64 {
        let wiped = part.cells();
        for kind in pane.habitats() {
            if wiped != GlassCells::ALL || self.glass_patches.contains_key(kind) {
                glass::split(self.glass_patches.entry(*kind).or_default(), &wiped);
            }
        }
        let patches = &mut self.glass_patches;
        let registry = &self.habitat_registry;
        let mut scrape = |pools: &mut HabitatMap, layer, trace_g_per_m2: f64| {
            let off = pane.habitats().iter().filter_map(|kind| {
                let biomass = pools.get_mut(kind)?;
                let area_m2 = find_habitat(registry, *kind)?.colonizable_area_cm2 / 10_000.0;
                let scraped = |grams: f64, area_m2: f64| {
                    let most = (grams - trace_g_per_m2 * area_m2).max(0.0);
                    (grams * fraction).min(most)
                };
                let Some(patches) = patches.get_mut(kind) else {
                    let removed = scraped(*biomass, area_m2);
                    *biomass -= removed;
                    return Some(removed);
                };
                let (mut left, mut removed) = (0.0, 0.0);
                for patch in patches.iter_mut() {
                    let share = patch.share();
                    let grams = *biomass * share * *patch.layer(layer);
                    let off = if patch.cells.without(&wiped) == GlassCells::NONE {
                        scraped(grams, area_m2 * share)
                    } else {
                        0.0
                    };
                    *patch.layer(layer) = (grams - off) / share;
                    left += grams - off;
                    removed += off;
                }
                glass::scale_to_mean(patches, layer);
                *biomass = left;
                Some(removed)
            });
            off.sum::<f64>()
        };
        let algae = scrape(
            &mut self.algae.periphyton_by_habitat,
            glass::Layer::Algae,
            0.0,
        );
        let biofilm = scrape(
            &mut self.microbe.decomposer_by_habitat,
            glass::Layer::Biofilm,
            BIOFILM_LEFT_G_PER_M2,
        );
        self.algae.sync_periphyton_total();
        self.microbe.sync_decomposer_total();
        for kind in pane.habitats() {
            let thickness = self.thickness(*kind);
            if let Some(patches) = self.glass_patches.get_mut(kind) {
                glass::join(patches, thickness, glass::MAX_PATCHES_IN_HOUR, -1.0);
            }
        }
        let settled = OrganicMass::algae(algae) + OrganicMass::microbe(biofilm);
        self.detritus.fine_detritus += settled;
        settled.dry_mass_g()
    }

    /// Algae and biofilm on a habitat, in g/m².
    fn thickness(&self, kind: HabitatKind) -> [f64; 2] {
        let area_m2 = find_habitat(&self.habitat_registry, kind)
            .map_or(0.0, |entry| entry.colonizable_area_cm2 / 1e4);
        [
            &self.algae.periphyton_by_habitat,
            &self.microbe.decomposer_by_habitat,
        ]
        .map(|pools| pools.get(&kind).copied().unwrap_or(0.0) / area_m2.max(f64::MIN_POSITIVE))
    }

    /// Join the patches of each pane that have grown alike, and forget those of an even pane.
    pub(crate) fn join_glass_patches(&mut self) {
        // They grow alike over days.
        let midnight = self.environment.hour_of_day == 0;
        let many = |patches: &Vec<_>| patches.len() > glass::MAX_GLASS_PATCHES;
        if !midnight && !self.glass_patches.values().any(many) {
            return;
        }
        let mut panes = std::mem::take(&mut self.glass_patches);
        panes.retain(|&kind, patches| {
            glass::join_alike(patches, self.thickness(kind));
            !patches.is_empty()
        });
        self.glass_patches = panes;
    }

    /// Normalize per-habitat biomass maps against the current habitat registry.
    ///
    /// Legacy saves still backfill from lumped totals, while existing maps are
    /// also pruned and redistributed when habitats disappear or appear.
    fn ensure_habitat_pools(&mut self) {
        self.algae
            .normalize_periphyton_habitats(&self.habitat_registry);
        self.microbe
            .normalize_decomposer_habitats(&self.habitat_registry);
    }

    pub fn concentrations(&self) -> ConcentrationView<'_> {
        self.water.concentration_view(self.water_volume_l())
    }

    pub fn tan_mg_n_per_l(&self) -> f64 {
        self.concentrations().tan_mg_n_per_l()
    }

    pub fn nitrite_mg_n_per_l(&self) -> f64 {
        self.concentrations().nitrite_mg_n_per_l()
    }

    pub fn nitrate_mg_n_per_l(&self) -> f64 {
        self.concentrations().nitrate_mg_n_per_l()
    }

    pub fn don_mg_n_per_l(&self) -> f64 {
        self.concentrations().don_mg_n_per_l()
    }

    pub fn doc_mg_c_per_l(&self) -> f64 {
        self.concentrations().doc_mg_c_per_l()
    }

    pub fn dic_mg_c_per_l(&self) -> f64 {
        self.concentrations().dic_mg_c_per_l()
    }

    pub fn do_mg_per_l(&self) -> f64 {
        self.concentrations().do_mg_per_l()
    }

    pub fn total_nitrogen(&self) -> f64 {
        BudgetTotals::from_state(self).nitrogen_mg
    }

    pub fn total_carbon(&self) -> f64 {
        BudgetTotals::from_state(self).carbon_mg
    }

    pub fn budget_totals(&self) -> BudgetTotals {
        BudgetTotals::from_state(self)
    }

    pub fn phosphate_mg_p_per_l(&self) -> f64 {
        self.concentrations().phosphate_mg_p_per_l()
    }

    pub fn alkalinity_meq_per_l(&self) -> f64 {
        self.concentrations().alkalinity_meq_per_l()
    }

    pub fn calcium_mg_per_l(&self) -> f64 {
        self.concentrations().calcium_mg_per_l()
    }

    pub fn magnesium_mg_per_l(&self) -> f64 {
        self.concentrations().magnesium_mg_per_l()
    }

    pub fn gh_d(&self) -> f64 {
        self.concentrations().gh_d()
    }

    pub fn kh_d(&self) -> f64 {
        self.concentrations().kh_d()
    }

    pub fn tds_mg_per_l(&self) -> f64 {
        self.concentrations().tds_mg_per_l()
    }

    pub fn conductivity_us_cm(&self) -> f64 {
        self.concentrations().conductivity_us_cm()
    }
}

impl Default for TankState {
    fn default() -> Self {
        Self::new(SimSeed(0))
    }
}

fn area_density_mg_per_m2(total_mg: f64, area_m2: f64) -> f64 {
    if !total_mg.is_finite() || !area_m2.is_finite() || area_m2 <= f64::EPSILON {
        0.0
    } else {
        (total_mg / area_m2).max(0.0)
    }
}
