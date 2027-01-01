use std::collections::BTreeMap;
use std::ops::Index;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{PlantGuild, TankState};
use crate::systems::light::{beer_lambert_at_depth, column_average_attenuation_factor};

/// Specific leaf area for FastStem guild (cm² of colonizable surface per gram).
const FAST_STEM_SPECIFIC_LEAF_AREA_CM2_PER_G: f64 = 40.0;

/// Specific leaf area for RootFeedingRosette guild (cm² per gram).
const ROOT_ROSETTE_SPECIFIC_LEAF_AREA_CM2_PER_G: f64 = 25.0;

/// Moss leaves weigh 6 to 31 g/m² (ten land mosses, Waite and Sack 2010), here 20.
const MOSS_SPECIFIC_LEAF_AREA_CM2_PER_G: f64 = 500.0;
/// Light that a layer of moss leaves takes, as a power of e. A choice, for leaves that point anywhere.
const MOSS_EXTINCTION_PER_LAYER: f64 = 0.5;

/// Share of the light that a leaf gets in the mean of a cushion, for all the moss of a tank.
pub(crate) fn light_in_moss(state: &TankState, biomass_g: f64) -> f64 {
    let layers = biomass_g * MOSS_SPECIFIC_LEAF_AREA_CM2_PER_G / state.moss_ground_cm2();
    column_average_attenuation_factor(MOSS_EXTINCTION_PER_LAYER, layers)
}

/// Stands for the stones and wood of a tank whose geometry counts none, taken from the back pane:
/// what they would carry stays known when a keeper scrapes the glass.
const LEAST_HARDSCAPE_CM2: f64 = 0.01;

/// Ecological zones where biofilm can colonize, decomposition can occur,
/// or redox conditions differ from the bulk water column.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HabitatKind {
    /// Biological filter media inside the filter housing.
    FilterMedia,
    /// The pane towards the viewer, `length_cm` wide.
    FrontGlass,
    BackGlass,
    /// The pane at the viewer's left hand, `width_cm` wide.
    LeftGlass,
    RightGlass,
    /// Rocks and driftwood.
    Hardscape,
    /// Living plant leaf and stem surfaces available for epiphytic colonization.
    PlantSurfaces,
    /// The top surface of the substrate bed (tank footprint when substrate is present).
    SubstrateSurface,
    /// Internal grain surfaces within the substrate column (interstitial spaces).
    SubstrateDeep,
}

impl HabitatKind {
    /// All habitat kinds in canonical order.
    pub const ALL: [HabitatKind; 9] = [
        HabitatKind::FilterMedia,
        HabitatKind::FrontGlass,
        HabitatKind::BackGlass,
        HabitatKind::LeftGlass,
        HabitatKind::RightGlass,
        HabitatKind::Hardscape,
        HabitatKind::PlantSurfaces,
        HabitatKind::SubstrateSurface,
        HabitatKind::SubstrateDeep,
    ];

    /// The panes and the hardscape. They are one kind of surface in one kind of place, so what
    /// happens on them must not depend on how the area is divided.
    pub const HARD: [HabitatKind; 5] = [
        HabitatKind::FrontGlass,
        HabitatKind::BackGlass,
        HabitatKind::LeftGlass,
        HabitatKind::RightGlass,
        HabitatKind::Hardscape,
    ];

    pub fn is_hard(self) -> bool {
        Self::HARD.contains(&self)
    }
}

/// Grams on each habitat that is there, walked in the order of [`HabitatKind::ALL`]. A save holds a map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HabitatMap([Option<f64>; HabitatKind::ALL.len()]);

impl HabitatMap {
    pub fn get(&self, kind: &HabitatKind) -> Option<&f64> {
        self.0[*kind as usize].as_ref()
    }

    pub fn get_mut(&mut self, kind: &HabitatKind) -> Option<&mut f64> {
        self.0[*kind as usize].as_mut()
    }

    pub fn contains_key(&self, kind: &HabitatKind) -> bool {
        self.get(kind).is_some()
    }

    pub fn insert(&mut self, kind: HabitatKind, grams: f64) {
        self.0[kind as usize] = Some(grams);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn len(&self) -> usize {
        self.values().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (&HabitatKind, &f64)> {
        let all = HabitatKind::ALL.iter().zip(&self.0);
        all.filter_map(|(kind, grams)| Some((kind, grams.as_ref()?)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&HabitatKind, &mut f64)> {
        let all = HabitatKind::ALL.iter().zip(&mut self.0);
        all.filter_map(|(kind, grams)| Some((kind, grams.as_mut()?)))
    }

    pub fn keys(&self) -> impl Iterator<Item = &HabitatKind> {
        self.iter().map(|(kind, _)| kind)
    }

    pub fn values(&self) -> impl Iterator<Item = &f64> {
        self.0.iter().flatten()
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut f64> {
        self.0.iter_mut().flatten()
    }
}

impl Index<&HabitatKind> for HabitatMap {
    type Output = f64;

    fn index(&self, kind: &HabitatKind) -> &f64 {
        self.get(kind).expect("the habitat is there")
    }
}

impl FromIterator<(HabitatKind, f64)> for HabitatMap {
    fn from_iter<I: IntoIterator<Item = (HabitatKind, f64)>>(pools: I) -> Self {
        let mut map = Self::default();
        for (kind, grams) in pools {
            map.insert(kind, grams);
        }
        map
    }
}

impl<const N: usize> From<[(HabitatKind, f64); N]> for HabitatMap {
    fn from(pools: [(HabitatKind, f64); N]) -> Self {
        pools.into_iter().collect()
    }
}

impl Serialize for HabitatMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de> Deserialize<'de> for HabitatMap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(BTreeMap::deserialize(deserializer)?.into_iter().collect())
    }
}

/// A pane that a keeper cleans, or all four.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GlassPane {
    Front,
    Back,
    Left,
    Right,
    All,
}

impl GlassPane {
    pub const ALL: [GlassPane; 5] = [
        GlassPane::Front,
        GlassPane::Back,
        GlassPane::Left,
        GlassPane::Right,
        GlassPane::All,
    ];

    pub fn habitats(self) -> &'static [HabitatKind] {
        static HARD: [HabitatKind; 5] = HabitatKind::HARD;
        match self {
            Self::All => &HARD[..4],
            pane => &HARD[pane as usize..=pane as usize],
        }
    }
}

impl std::fmt::Display for GlassPane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Front => "front pane",
            Self::Back => "back pane",
            Self::Left => "left pane",
            Self::Right => "right pane",
            Self::All => "all panes",
        })
    }
}

/// A single habitat entry describing colonizable area and normalized
/// environmental exposure modifiers.
///
/// All exposure modifiers are bounded in \[0, 1\] where 0 means no exposure
/// and 1 means maximum exposure. Downstream systems read these modifiers as
/// the canonical source for habitat-specific flow, oxygen, and light conditions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HabitatEntry {
    pub kind: HabitatKind,
    /// Total colonizable surface area (cm²).
    pub colonizable_area_cm2: f64,
    /// Normalized flow exposure \[0, 1\]. Higher values indicate stronger
    /// water circulation past the habitat surface.
    pub flow_exposure: f64,
    /// Normalized oxygen exposure \[0, 1\]. Higher values indicate better
    /// dissolved oxygen availability at the habitat.
    pub oxygen_exposure: f64,
    /// Normalized light exposure \[0, 1\]. Structural fraction of tank
    /// illumination that reaches the habitat surface.
    pub light_exposure: f64,
}

/// Shared environmental context computed once per registry build and passed
/// to each per-habitat helper.
struct HabitatEnv {
    normalized_flow: f64,
    aeration_boost: f64,
    light_intensity: f64,
    avg_crowding: f64,
    avg_low_o2: f64,
    /// Beer-Lambert: fraction of surface light reaching the substrate surface.
    substrate_light_fraction: f64,
    /// Beer-Lambert: mean fraction of surface light across the water column.
    column_avg_light_fraction: f64,
}

/// Recompute the full habitat registry from current tank state.
///
/// Colonizable areas are derived from geometry, hardware configuration, and
/// plant biomass. Exposure modifiers respond to filter flow, aeration,
/// clogging, light intensity, and substrate properties.
pub fn compute_habitat_registry(state: &TankState) -> Vec<HabitatEntry> {
    let volume_l = state.water_volume_l().max(f64::EPSILON);
    let flow_lph = if state.hardware.filter.enabled {
        state.hardware.filter.flow_lph
    } else {
        0.0
    };

    let k = state.extinction_coefficient();
    let h = state.water_depth_above_substrate_cm();

    let env = HabitatEnv {
        // Turnover rate normalized: 10 turnovers/hour maps to 1.0
        normalized_flow: (flow_lph / volume_l / 10.0).clamp(0.0, 1.0),
        aeration_boost: if state.hardware.aeration.enabled {
            state.hardware.aeration.intensity
        } else {
            0.0
        },
        light_intensity: if state.hardware.light.enabled {
            state.hardware.light.intensity_index
        } else {
            0.0
        },
        avg_crowding: state.derived_plant_crowding_index(),
        avg_low_o2: state.avg_substrate_index(|l| l.low_oxygen_tendency_index),
        substrate_light_fraction: beer_lambert_at_depth(k, h),
        column_avg_light_fraction: column_average_attenuation_factor(k, h),
    };

    HabitatKind::ALL
        .iter()
        .map(|&kind| {
            let (area, flow, oxygen, light) = match kind {
                HabitatKind::FilterMedia => compute_filter_media(state, &env),
                HabitatKind::FrontGlass
                | HabitatKind::BackGlass
                | HabitatKind::LeftGlass
                | HabitatKind::RightGlass
                | HabitatKind::Hardscape => compute_hard_surface(state, kind, &env),
                HabitatKind::PlantSurfaces => compute_plant_surfaces(state, &env),
                HabitatKind::SubstrateSurface => compute_substrate_surface(state, &env),
                HabitatKind::SubstrateDeep => compute_substrate_deep(state, &env),
            };
            HabitatEntry {
                kind,
                colonizable_area_cm2: area.max(0.0),
                flow_exposure: flow.clamp(0.0, 1.0),
                oxygen_exposure: oxygen.clamp(0.0, 1.0),
                light_exposure: light.clamp(0.0, 1.0),
            }
        })
        .collect()
}

/// Look up a single habitat entry by kind from a registry slice.
pub fn find_habitat(registry: &[HabitatEntry], kind: HabitatKind) -> Option<&HabitatEntry> {
    registry.iter().find(|h| h.kind == kind)
}

/// Colonizable area of each pane and of the hardscape, in the order of [`HabitatKind::HARD`].
pub(crate) fn hard_areas_cm2(registry: &[HabitatEntry]) -> [f64; HabitatKind::HARD.len()] {
    HabitatKind::HARD
        .map(|kind| find_habitat(registry, kind).map_or(0.0, |entry| entry.colonizable_area_cm2))
}

// ---------------------------------------------------------------------------
// Per-habitat computation helpers
// ---------------------------------------------------------------------------

fn compute_filter_media(state: &TankState, env: &HabitatEnv) -> (f64, f64, f64, f64) {
    let area = if state.hardware.filter.enabled {
        state.hardware.filter.media_area_cm2
    } else {
        0.0
    };

    let flow = if state.hardware.filter.enabled {
        0.6 + 0.35 * env.normalized_flow
    } else {
        0.05
    };

    let oxygen = if state.hardware.filter.enabled {
        (0.6 + 0.2 * env.aeration_boost) * (1.0 - 0.5 * state.filter_state.clogging_index)
    } else {
        0.1
    };

    let light = 0.05 * env.light_intensity;

    (area, flow, oxygen, light)
}

fn compute_hard_surface(
    state: &TankState,
    kind: HabitatKind,
    env: &HabitatEnv,
) -> (f64, f64, f64, f64) {
    let geometry = &state.geometry;
    let long = geometry.length_cm * geometry.fill_height_cm;
    let stand_in = (LEAST_HARDSCAPE_CM2 - geometry.hardscape_area_cm2).clamp(0.0, long.max(0.0));
    let area = match kind {
        HabitatKind::Hardscape => geometry.hardscape_area_cm2 + stand_in,
        HabitatKind::BackGlass => long - stand_in,
        HabitatKind::FrontGlass => long,
        _ => geometry.width_cm * geometry.fill_height_cm,
    };

    let flow = 0.15 + 0.45 * env.normalized_flow;
    let oxygen = 0.6 + 0.25 * env.aeration_boost + 0.1 * env.normalized_flow;
    let light =
        0.4 * env.light_intensity * env.column_avg_light_fraction * (1.0 - 0.3 * env.avg_crowding);

    (area, flow, oxygen, light)
}

fn compute_plant_surfaces(state: &TankState, env: &HabitatEnv) -> (f64, f64, f64, f64) {
    let area: f64 = state
        .plant_guilds
        .iter()
        .map(|p| {
            let sla = match p.guild {
                PlantGuild::FastStem => FAST_STEM_SPECIFIC_LEAF_AREA_CM2_PER_G,
                PlantGuild::RootFeedingRosette => ROOT_ROSETTE_SPECIFIC_LEAF_AREA_CM2_PER_G,
                // Algae do not grow on leaves deep in a cushion.
                PlantGuild::Moss => {
                    MOSS_SPECIFIC_LEAF_AREA_CM2_PER_G * light_in_moss(state, p.biomass_g)
                }
            };
            p.biomass_g * sla
        })
        .sum();

    let flow = 0.1 + 0.3 * env.normalized_flow;
    let oxygen = 0.65 + 0.2 * env.aeration_boost + 0.1 * env.normalized_flow;
    let light =
        0.7 * env.light_intensity * env.column_avg_light_fraction * (1.0 - 0.3 * env.avg_crowding);

    (area, flow, oxygen, light)
}

fn compute_substrate_surface(state: &TankState, env: &HabitatEnv) -> (f64, f64, f64, f64) {
    let area = if state.substrate_depth_cm() <= f64::EPSILON {
        0.0
    } else {
        let footprint_area_cm2 = state.geometry.footprint_area_cm2();
        // SubstrateSurface = oxic zone: footprint top surface + oxic interstitial area.
        footprint_area_cm2 + state.substrate_oxic_zone_geometry().colonizable_area_cm2
    };

    let flow = 0.05 + 0.2 * env.normalized_flow;
    let oxygen =
        0.3 + 0.15 * env.normalized_flow - 0.15 * env.avg_low_o2 + 0.1 * env.aeration_boost;
    let light =
        0.25 * env.light_intensity * env.substrate_light_fraction * (1.0 - 0.5 * env.avg_crowding);

    (area, flow, oxygen, light)
}

fn compute_substrate_deep(state: &TankState, env: &HabitatEnv) -> (f64, f64, f64, f64) {
    // SubstrateDeep = suboxic zone: only interstitial area below the O₂
    // penetration depth.
    let area = state.substrate_suboxic_zone_geometry().colonizable_area_cm2;

    let flow = 0.02 + 0.05 * env.normalized_flow;
    // Capped at 0.2: even with flow, deep substrate remains oxygen-limited.
    let oxygen = (0.1 * (1.0 - env.avg_low_o2) + 0.05 * env.normalized_flow).clamp(0.02, 0.2);
    let light = 0.0;

    (area, flow, oxygen, light)
}
