//! What the tank drawing shows, derived from simulation state.
//!
//! A [`Scene`] is a pure function of the engine state, its latest snapshot and
//! the deaths the browser has seen, so it is testable without a browser. The
//! [`Layout`] places plants, grains and shrimp from the tank seed with its own
//! generator; nothing here touches the engine's random stream.

use tank_core::{
    systems::{
        light::is_light_on,
        shrimp::{
            COLD_STRESS_MARGIN_C, HEAT_STRESS_ONSET_C, LOW_DO_STRESS_MG_PER_L,
            NITRITE_STRESS_HAZARD_MG_N_PER_L,
        },
    },
    HabitatKind, PlantGuild, SubstrateKind, TankSnapshot, TankState,
};

use crate::model::{Deaths, Tank};

/// Most living shrimp drawn one by one; the rest are shown as a number.
pub const MAX_DRAWN_SHRIMP: u32 = 24;
/// Most dead shrimp drawn at once.
pub const MAX_DRAWN_DEAD: u32 = 6;
/// Simulated hours a dead shrimp stays visible while it fades.
pub const DEATH_CUE_HOURS: u64 = 48;
/// Simulated hours sinking food or a fresh-water swirl stays visible after care.
pub const CARE_CUE_HOURS: u64 = 6;
/// Stems and rosettes placed per guild; their sizes follow the guild's biomass.
pub const STEMS: usize = 6;
pub const ROSETTES: usize = 3;
/// Most suspended particles drawn in fully murky water.
pub const MAX_PARTICLES: usize = 40;

/// A shrimp stress the model is accumulating right now, by its own thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stress {
    Ammonia,
    Nitrite,
    LowOxygen,
    Heat,
    Cold,
}

impl Stress {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ammonia => "free ammonia",
            Self::Nitrite => "nitrite",
            Self::LowOxygen => "low oxygen",
            Self::Heat => "heat",
            Self::Cold => "cold",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub guild: PlantGuild,
    /// Biomass as a share of the biomass at which the model's crowding index
    /// reaches 1, capped at 1. The drawing scales the plant by it, so 1 fills
    /// the water column.
    pub size: f32,
    /// The guild's health index, 0 to 1.
    pub health: f32,
}

/// Living shrimp by stage as drawn, capped at [`MAX_DRAWN_SHRIMP`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shrimp {
    pub adults: u32,
    pub sub_adults: u32,
    pub juveniles: u32,
    /// Drawn adults that carry eggs.
    pub berried: u32,
    /// Living shrimp beyond the drawing cap.
    pub hidden: u32,
}

impl Shrimp {
    pub fn drawn(&self) -> u32 {
        self.adults + self.sub_adults + self.juveniles
    }
}

/// A dead shrimp on the substrate and how visible it still is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dead {
    pub opacity: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub seed: u64,
    /// Tank length over height.
    pub aspect: f32,
    /// Water surface height as a fraction of the tank height.
    pub water_level: f32,
    pub substrate: Option<SubstrateKind>,
    /// Substrate depth as a fraction of the tank height.
    pub substrate_depth: f32,
    pub lights_on: bool,
    /// Light intensity index, 0 to 1.
    pub light: f32,
    /// Opacity of the haze seen through the tank's width, 0 to 1.
    pub murk: f32,
    /// Haze colour from the shares of algae, dissolved organics and detritus.
    pub murk_rgb: [u8; 3],
    /// Fraction of the glass periphyton capacity in use, 0 to 1.
    pub glass_algae: f32,
    pub plants: Vec<Plant>,
    /// Filter outflow strength 0 to 1, or `None` when the filter is off.
    pub filter: Option<f32>,
    /// Aeration intensity 0 to 1, or `None` when aeration is off.
    pub aeration: Option<f32>,
    pub shrimp: Shrimp,
    pub dead: Vec<Dead>,
    /// Deaths within the last [`DEATH_CUE_HOURS`], drawn or not.
    pub recent_deaths: u32,
    pub stress: Vec<Stress>,
    /// Remaining visibility of food sinking after a feed, 0 to 1.
    pub fed: f32,
    /// Remaining visibility of the swirl after a water change, 0 to 1.
    pub water_changed: f32,
}

impl Scene {
    pub fn new(tank: &Tank) -> Self {
        let mut scene =
            Self::from_state(tank.state(), tank.snapshot(), tank.deaths(), tank.seed().0);
        let care = tank.care_cues();
        scene.fed = care_visibility(care.fed, tank.hour());
        scene.water_changed = care_visibility(care.water_changed, tank.hour());
        scene
    }

    fn from_state(state: &TankState, view: &TankSnapshot, deaths: &[Deaths], seed: u64) -> Self {
        let geometry = &state.geometry;
        let height = geometry.height_cm.max(f64::MIN_POSITIVE);
        let hour = u64::from(view.day) * 24 + u64::from(view.hour);
        let substrate_depth: f64 = state
            .substrate_layers
            .iter()
            .map(|layer| layer.depth_cm.max(0.0))
            .sum();
        let light = &state.hardware.light;
        let (murk, murk_rgb) = haze(state);
        Self {
            seed,
            aspect: (geometry.length_cm / height).clamp(0.5, 4.0) as f32,
            water_level: unit(geometry.fill_height_cm / height),
            substrate: state.substrate_layers.first().map(|layer| layer.kind),
            substrate_depth: unit(substrate_depth / height),
            lights_on: light.enabled
                && light.intensity_index > 0.0
                && is_light_on(view.hour, light.photoperiod_hours),
            light: unit(light.intensity_index),
            murk,
            murk_rgb,
            glass_algae: glass_algae(state),
            plants: plants(state),
            filter: state.hardware.filter.enabled.then(|| {
                let turnover = state.hardware.filter.flow_lph / state.water_volume_l().max(1.0);
                unit(turnover / 10.0) * unit(state.hardware.filter.cleanliness_index).max(0.15)
            }),
            aeration: (state.hardware.aeration.enabled && state.hardware.aeration.intensity > 0.0)
                .then(|| unit(state.hardware.aeration.intensity)),
            shrimp: shrimp(view),
            dead: dead(deaths, hour),
            recent_deaths: deaths
                .iter()
                .filter(|deaths| hour >= deaths.hour && hour - deaths.hour < DEATH_CUE_HOURS)
                .fold(0, |total, deaths| total.saturating_add(deaths.count)),
            stress: stress(state, view),
            fed: 0.0,
            water_changed: 0.0,
        }
    }

    /// Shrimp move slowly while the model is accumulating any stress.
    pub fn sluggish(&self) -> bool {
        !self.stress.is_empty()
    }
}

fn unit(value: f64) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

/// Haze seen through the tank's width from the model's extinction terms
/// above clear water, coloured by each term's share.
fn haze(state: &TankState) -> (f32, [u8; 3]) {
    let params = &state.process_params;
    let volume_l = state.water_volume_l().max(f64::EPSILON);
    let terms = [
        (
            params.algae_extinction_coeff_per_cm_per_g_l * state.algae.suspended_biomass_g
                / volume_l,
            [92.0, 150.0, 58.0],
        ),
        (
            params.doc_extinction_coeff_per_cm_per_mg_c_l
                * state.water.dissolved_organic_carbon_mg_c_total
                / volume_l,
            [150.0, 112.0, 48.0],
        ),
        (
            params.detritus_extinction_coeff_per_cm_per_g_l
                * state.detritus.fine_detritus_g_total()
                / volume_l,
            [118.0, 104.0, 84.0],
        ),
    ]
    .map(|(k, rgb)| (if k.is_finite() { k.max(0.0) } else { 0.0 }, rgb));
    let k: f64 = terms.iter().map(|(k, _)| k).sum();
    if k <= 0.0 {
        return (0.0, [118, 104, 84]);
    }
    let mut rgb = [0.0; 3];
    for (share, color) in terms {
        for (channel, value) in rgb.iter_mut().zip(color) {
            *channel += value * share / k;
        }
    }
    let murk = 1.0 - (-k * state.geometry.width_cm.max(0.0)).exp();
    (unit(murk), rgb.map(|value| value.round() as u8))
}

fn glass_algae(state: &TankState) -> f32 {
    let Some(glass) = state
        .habitat_registry
        .iter()
        .find(|entry| entry.kind == HabitatKind::GlassHardscape)
    else {
        return 0.0;
    };
    let capacity_g =
        glass.colonizable_area_cm2 / 10_000.0 * state.process_params.periphyton_capacity_g_per_m2;
    let biomass_g = state
        .algae
        .periphyton_by_habitat
        .get(&HabitatKind::GlassHardscape)
        .copied()
        .unwrap_or(0.0);
    if capacity_g > 0.0 {
        unit(biomass_g / capacity_g)
    } else {
        0.0
    }
}

/// Each guild's size is its share of the biomass at which the model's
/// crowding index reaches 1. Guilds with no biomass are not drawn.
fn plants(state: &TankState) -> Vec<Plant> {
    let full_g = state.geometry.footprint_area_m2()
        * state
            .process_params
            .plant_crowding_biomass_g_per_m2
            .max(1.0);
    state
        .plant_guilds
        .iter()
        .filter(|plant| plant.biomass_g > 0.0)
        .map(|plant| Plant {
            guild: plant.guild,
            size: unit(plant.biomass_g / full_g.max(f64::MIN_POSITIVE)),
            health: unit(plant.health_index),
        })
        .collect()
}

fn shrimp(view: &TankSnapshot) -> Shrimp {
    let counts = [
        view.adult_shrimp_count,
        view.sub_adult_count,
        view.juveniles_count,
    ];
    let [adults, sub_adults, juveniles] = allocate(counts, MAX_DRAWN_SHRIMP);
    let berried = if view.berried_females_count == 0 || adults == 0 {
        0
    } else {
        let share = u64::from(view.berried_females_count.min(view.adult_shrimp_count))
            * u64::from(adults)
            / u64::from(view.adult_shrimp_count);
        (share as u32).clamp(1, adults)
    };
    let total = counts.iter().copied().fold(0u32, u32::saturating_add);
    Shrimp {
        adults,
        sub_adults,
        juveniles,
        berried,
        hidden: total - (adults + sub_adults + juveniles),
    }
}

/// Split `cap` drawn shrimp across stages in proportion to their counts by
/// largest remainder, giving every present stage at least one when possible.
pub fn allocate(counts: [u32; 3], cap: u32) -> [u32; 3] {
    let total: u64 = counts.iter().map(|&count| u64::from(count)).sum();
    if total <= u64::from(cap) {
        return counts;
    }
    let present = counts.iter().filter(|&&count| count > 0).count() as u32;
    let mut drawn = counts.map(|count| u32::from(count > 0 && present <= cap));
    let left = cap - drawn.iter().sum::<u32>();
    let mut remainders = [0u64; 3];
    for (index, &count) in counts.iter().enumerate() {
        let share = u64::from(count) * u64::from(left);
        let extra = (share / total) as u32;
        drawn[index] += extra.min(count - drawn[index]);
        remainders[index] = share % total;
    }
    let mut order = [0, 1, 2];
    order.sort_by_key(|&index| std::cmp::Reverse(remainders[index]));
    for index in order.into_iter().cycle().take(6) {
        if drawn.iter().sum::<u32>() >= cap {
            break;
        }
        if drawn[index] < counts[index] {
            drawn[index] += 1;
        }
    }
    drawn
}

fn dead(deaths: &[Deaths], hour: u64) -> Vec<Dead> {
    let mut dead: Vec<Dead> = deaths
        .iter()
        .rev()
        .filter(|deaths| hour >= deaths.hour && hour - deaths.hour < DEATH_CUE_HOURS)
        .flat_map(|deaths| {
            let opacity = fade(hour - deaths.hour, DEATH_CUE_HOURS);
            std::iter::repeat_n(Dead { opacity }, deaths.count as usize)
        })
        .take(MAX_DRAWN_DEAD as usize)
        .collect();
    dead.reverse();
    dead
}

fn fade(elapsed: u64, span: u64) -> f32 {
    1.0 - elapsed as f32 / span as f32
}

/// The cue is full in the first reading after the action was applied.
fn care_visibility(applied: Option<u64>, hour: u64) -> f32 {
    applied
        .and_then(|at| hour.checked_sub(at))
        .filter(|&elapsed| elapsed < CARE_CUE_HOURS)
        .map_or(0.0, |elapsed| fade(elapsed, CARE_CUE_HOURS))
}

/// Stresses the model accumulates this hour, compared at its own thresholds.
fn stress(state: &TankState, view: &TankSnapshot) -> Vec<Stress> {
    let params = &state.shrimp_params;
    [
        (
            view.nh3_mg_n_per_l > params.nh3_stress_threshold_mg_n_per_l,
            Stress::Ammonia,
        ),
        (
            view.effective_nitrite_hazard_mg_per_l > NITRITE_STRESS_HAZARD_MG_N_PER_L,
            Stress::Nitrite,
        ),
        (view.do_mg_l < LOW_DO_STRESS_MG_PER_L, Stress::LowOxygen),
        (view.water_temp_c > HEAT_STRESS_ONSET_C, Stress::Heat),
        (
            view.water_temp_c < params.optimal_temp_min_c - COLD_STRESS_MARGIN_C,
            Stress::Cold,
        ),
    ]
    .into_iter()
    .filter_map(|(active, stress)| active.then_some(stress))
    .collect()
}

/// What a sighted keeper reads from the drawing, as sentences for speech.
pub fn describe(scene: &Scene, view: &TankSnapshot) -> String {
    let mut parts = vec![format!(
        "Day {}, {:02}:00, lights {}.",
        view.day,
        view.hour,
        if scene.lights_on { "on" } else { "off" }
    )];
    parts.push(
        match scene.murk {
            m if m < 0.1 => "Water clear.",
            m if m < 0.4 => "Water slightly hazy.",
            m if m < 0.8 => "Water cloudy.",
            _ => "Water opaque.",
        }
        .into(),
    );
    if scene.plants.is_empty() {
        parts.push("No plants.".into());
    }
    for plant in &scene.plants {
        let name = match plant.guild {
            PlantGuild::FastStem => "Stem plants",
            PlantGuild::RootFeedingRosette => "Rosette plants",
        };
        let health = match plant.health {
            h if h >= 0.7 => "healthy",
            h if h >= 0.4 => "yellowing",
            _ => "dying",
        };
        parts.push(if plant.size >= 1.0 {
            format!("{name} {health}, biomass at or above the crowding level.")
        } else {
            format!(
                "{name} {health}, biomass at {:.0}% of the crowding level.",
                plant.size * 100.0
            )
        });
    }
    if scene.glass_algae >= 1.0 {
        parts.push("Glass algae is at or above its modeled capacity.".into());
    } else if scene.glass_algae >= 0.05 {
        parts.push(format!(
            "Glass algae is at {:.0}% of its modeled capacity.",
            (scene.glass_algae * 100.0).floor()
        ));
    }
    let mut equipment = Vec::new();
    if scene.filter.is_some() {
        equipment.push("filter running");
    }
    if scene.aeration.is_some() {
        equipment.push("air bubbles rising");
    }
    if !equipment.is_empty() {
        parts.push(format!("{}.", capitalized(&equipment.join(", "))));
    }
    let total = view.total_shrimp_count;
    if total == 0 {
        parts.push("No shrimp.".into());
    } else {
        let mut stages = Vec::new();
        for (count, one, many) in [
            (view.adult_shrimp_count, "adult", "adults"),
            (view.sub_adult_count, "sub-adult", "sub-adults"),
            (view.juveniles_count, "juvenile", "juveniles"),
        ] {
            if count > 0 {
                stages.push(format!("{count} {}", if count == 1 { one } else { many }));
            }
        }
        let mut text = format!("{total} shrimp: {}", stages.join(", "));
        if view.berried_females_count > 0 {
            text += &format!(", {} carrying eggs", view.berried_females_count);
        }
        parts.push(text + ".");
    }
    if !scene.stress.is_empty() {
        let causes: Vec<_> = scene.stress.iter().map(|stress| stress.label()).collect();
        parts.push(if total > 0 {
            format!("Shrimp sluggish, stressed by {}.", causes.join(", "))
        } else {
            format!("Water would stress shrimp: {}.", causes.join(", "))
        });
    }
    if scene.recent_deaths > 0 {
        parts.push(format!(
            "{} shrimp died in the last two days.",
            scene.recent_deaths
        ));
    }
    if scene.fed > 0.0 {
        parts.push("Food sinking.".into());
    }
    if scene.water_changed > 0.0 {
        parts.push("Fresh water swirling in.".into());
    }
    parts.join(" ")
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A seeded generator for drawing positions, separate from the engine's.
struct Positions(u64);

impl Positions {
    fn new(seed: u64, salt: u64) -> Self {
        Self(seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

/// Where a stem or rosette stands, across the tank from 0 (left) to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlantSpot {
    pub x: f32,
    /// Height or spread relative to the guild's size.
    pub scale: f32,
    pub phase: f32,
}

/// A shrimp's walk: around `home` by up to `range`, at its own pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShrimpSpot {
    pub home: f32,
    pub range: f32,
    pub speed: f32,
    pub phase: f32,
    /// How far up a stem plant it perches, as a share of the stem's
    /// height; 0 walks the substrate.
    pub lift: f32,
}

/// A grain of substrate: position across 0 to 1, depth 0 (top) to 1, size 0 to 1 and shade 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    pub x: f32,
    pub depth: f32,
    pub size: f32,
    pub shade: f32,
}

/// Seeded positions for everything that does not come from the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub stems: [PlantSpot; STEMS],
    pub rosettes: [PlantSpot; ROSETTES],
    pub shrimp: [ShrimpSpot; MAX_DRAWN_SHRIMP as usize],
    pub dead: [f32; MAX_DRAWN_DEAD as usize],
    pub grains: Vec<Grain>,
    /// Suspended particles: x and height 0 to 1 and drift phase.
    pub particles: [[f32; 3]; MAX_PARTICLES],
}

impl Layout {
    pub fn new(seed: u64) -> Self {
        let mut plants = Positions::new(seed, 1);
        let stems = std::array::from_fn(|index| PlantSpot {
            x: (0.1 + 0.42 * index as f32 / (STEMS - 1) as f32 + plants.range(-0.03, 0.03))
                .clamp(0.05, 0.6),
            scale: plants.range(0.7, 1.0),
            phase: plants.range(0.0, std::f32::consts::TAU),
        });
        let rosettes = std::array::from_fn(|index| PlantSpot {
            x: 0.55 + 0.32 * index as f32 / (ROSETTES - 1) as f32 + plants.range(-0.04, 0.04),
            scale: plants.range(0.75, 1.0),
            phase: plants.range(0.0, std::f32::consts::TAU),
        });
        let mut walks = Positions::new(seed, 2);
        let shrimp = std::array::from_fn(|_| ShrimpSpot {
            home: walks.range(0.12, 0.88),
            range: walks.range(0.03, 0.12),
            speed: walks.range(0.15, 0.45),
            phase: walks.range(0.0, std::f32::consts::TAU),
            lift: if walks.unit() < 0.25 {
                walks.range(0.15, 0.5)
            } else {
                0.0
            },
        });
        let mut rest = Positions::new(seed, 3);
        let dead = std::array::from_fn(|_| rest.range(0.15, 0.85));
        let mut sand = Positions::new(seed, 4);
        let grains = (0..90)
            .map(|_| Grain {
                x: sand.unit(),
                depth: sand.unit(),
                size: sand.unit(),
                shade: sand.unit(),
            })
            .collect();
        let mut drift = Positions::new(seed, 5);
        let particles = std::array::from_fn(|_| [drift.unit(), drift.unit(), drift.unit()]);
        Self {
            stems,
            rosettes,
            shrimp,
            dead,
            grains,
            particles,
        }
    }
}

/// The drawing's animation time. It runs only while the drawing moves, so
/// motion resumes where it stopped. Double precision retains small steps
/// in long sessions without resetting the phases.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Motion {
    seconds: f64,
    last: Option<f64>,
}

impl Motion {
    /// The longest step taken at once, so a hidden tab or a slow frame does
    /// not make the tank jump.
    const MAX_STEP: f64 = 0.25;

    /// Whether the drawing animates: only while playing and not reducing motion.
    pub fn is_moving(reduce_motion: bool, playing: bool) -> bool {
        !reduce_motion && playing
    }

    /// Advance to input time `now` (seconds) if `moving`, else hold still.
    pub fn advance(&mut self, now: f64, moving: bool) {
        if !moving {
            self.last = None;
            return;
        }
        if let Some(last) = self.last {
            self.seconds += (now - last).clamp(0.0, Self::MAX_STEP);
        }
        self.last = Some(now);
    }

    pub fn seconds(&self) -> f64 {
        self.seconds
    }
}

/// Where a walking shrimp is at animation time `t` seconds: its position
/// across the tank and whether it faces left. A paused clock holds it still.
pub fn shrimp_pose(spot: &ShrimpSpot, t: f64, pace: f32) -> (f32, bool) {
    let angle = f64::from(spot.phase) + t * f64::from(spot.speed * pace);
    let (sine, cosine) = angle.sin_cos();
    let x = (spot.home + spot.range * sine as f32).clamp(0.04, 0.96);
    (x, cosine < 0.0)
}

pub fn surface_ripple(t: f64, x: f32) -> f32 {
    (f64::from(x) * 40.0 + t * 2.0).sin() as f32
}

/// How far a food pellet has sunk, from 0 at the surface to 1 on the
/// substrate. It follows the feed cue `fed` (1 in the hour of the feed,
/// falling as simulated hours pass), spread by the pellet's `spread` (0 to 1),
/// with a small bounded drift at animation time `t` seconds.
pub fn pellet_fall(fed: f32, spread: f32, t: f64) -> f32 {
    let drift = 0.02 * (t * 0.7 + f64::from(spread) * std::f64::consts::TAU).sin() as f32;
    ((1.0 - fed) + 0.3 * spread + drift).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{PlantGuildState, SimSeed, SimulationEngine};

    fn tank() -> crate::model::Tank {
        let options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
        crate::model::Tank::start("medium_planted", SimSeed(7), options).unwrap()
    }

    fn scene_of(state: &TankState) -> Scene {
        let view = tank_core::Engine::from_parts(state.clone(), vec![]).snapshot();
        Scene::from_state(state, &view, &[], 7)
    }

    #[test]
    fn plant_size_follows_biomass_up_to_the_crowding_scale() {
        let tank = tank();
        let mut state = tank.state().clone();
        let full_g = state.geometry.footprint_area_m2()
            * state.process_params.plant_crowding_biomass_g_per_m2;
        let guild = |biomass_g, health_index| PlantGuildState {
            guild: PlantGuild::FastStem,
            biomass_g,
            health_index,
            crowding_index: 0.0,
            habitat_index: 1.0,
            water_column_uptake_bias: None,
            substrate_uptake_bias: None,
        };
        state.plant_guilds = vec![
            guild(0.0, 1.0),
            guild(full_g / 4.0, 1.0),
            guild(full_g, 0.0),
            guild(full_g * 3.0, 2.0),
        ];
        let plants = plants(&state);
        assert_eq!(plants.len(), 3, "a guild with no biomass is not drawn");
        assert!((plants[0].size - 0.25).abs() < 1e-6);
        assert_eq!((plants[1].size, plants[1].health), (1.0, 0.0));
        assert_eq!((plants[2].size, plants[2].health), (1.0, 1.0));
    }

    #[test]
    fn shrimp_are_capped_with_the_rest_counted() {
        assert_eq!(allocate([3, 2, 1], 24), [3, 2, 1]);
        assert_eq!(allocate([24, 0, 0], 24), [24, 0, 0]);
        assert_eq!(allocate([25, 0, 0], 24), [24, 0, 0]);
        // Every present stage keeps at least one, in proportion otherwise.
        assert_eq!(allocate([1000, 0, 1], 24), [23, 0, 1]);
        assert_eq!(allocate([100, 100, 200], 24), [6, 6, 12]);
        assert_eq!(allocate([10, 10, 10], 2), [1, 1, 0]);
        assert_eq!(allocate([u32::MAX, u32::MAX, u32::MAX], 24), [8, 8, 8]);

        let mut view = tank().snapshot().clone();
        (
            view.adult_shrimp_count,
            view.sub_adult_count,
            view.juveniles_count,
        ) = (30, 0, 10);
        view.berried_females_count = 3;
        view.total_shrimp_count = 40;
        let shrimp = shrimp(&view);
        assert_eq!(shrimp.drawn(), MAX_DRAWN_SHRIMP);
        assert_eq!(shrimp.hidden, 16);
        assert_eq!((shrimp.adults, shrimp.juveniles), (18, 6));
        assert_eq!(
            shrimp.berried, 1,
            "3 of 30 adults berried is 1.8 of 18 drawn"
        );
        view.berried_females_count = 30;
        assert_eq!(super::shrimp(&view).berried, 18);
        view.berried_females_count = 1;
        assert_eq!(
            super::shrimp(&view).berried,
            1,
            "one berried female always shows"
        );
    }

    #[test]
    fn day_and_night_follow_the_light_schedule() {
        let tank = tank();
        let mut state = tank.state().clone();
        state.hardware.light.photoperiod_hours = 10.0;
        let lit = |state: &TankState, hour| {
            let mut state = state.clone();
            state.environment.hour_of_day = hour;
            scene_of(&state).lights_on
        };
        assert!(!lit(&state, 6));
        assert!(
            lit(&state, 7),
            "a 10 h photoperiod centred on noon starts at 07:00"
        );
        assert!(lit(&state, 16));
        assert!(!lit(&state, 17));
        state.hardware.light.enabled = false;
        assert!(!lit(&state, 12), "a switched-off light is night");
    }

    #[test]
    fn stress_uses_the_model_thresholds() {
        let tank = tank();
        let state = tank.state();
        let mut view = tank.snapshot().clone();
        (view.nh3_mg_n_per_l, view.effective_nitrite_hazard_mg_per_l) = (0.0, 0.0);
        (view.do_mg_l, view.water_temp_c) = (LOW_DO_STRESS_MG_PER_L, HEAT_STRESS_ONSET_C);
        assert_eq!(
            stress(state, &view),
            [],
            "the thresholds themselves do not stress"
        );
        view.nh3_mg_n_per_l = state.shrimp_params.nh3_stress_threshold_mg_n_per_l + 1e-6;
        view.effective_nitrite_hazard_mg_per_l = NITRITE_STRESS_HAZARD_MG_N_PER_L + 1e-6;
        view.do_mg_l = LOW_DO_STRESS_MG_PER_L - 1e-6;
        view.water_temp_c = HEAT_STRESS_ONSET_C + 1e-6;
        assert_eq!(
            stress(state, &view),
            [
                Stress::Ammonia,
                Stress::Nitrite,
                Stress::LowOxygen,
                Stress::Heat
            ]
        );
        let cold = state.shrimp_params.optimal_temp_min_c - COLD_STRESS_MARGIN_C;
        view = tank.snapshot().clone();
        view.water_temp_c = cold;
        assert!(!stress(state, &view).contains(&Stress::Cold));
        view.water_temp_c = cold - 1e-6;
        assert!(stress(state, &view).contains(&Stress::Cold));
    }

    #[test]
    fn water_haze_and_glass_algae_follow_the_model() {
        let tank = tank();
        let mut state = tank.state().clone();
        state.algae.suspended_biomass_g = 0.0;
        state.water.dissolved_organic_carbon_mg_c_total = 0.0;
        state.detritus = Default::default();
        assert_eq!(scene_of(&state).murk, 0.0, "clear water has no haze");
        // A bloom at the model's threshold makes the water green and dense.
        state.algae.suspended_biomass_g =
            state.process_params.algae_bloom_threshold_g_per_l * state.water_volume_l();
        let bloom = scene_of(&state);
        assert!(bloom.murk > 0.8, "{}", bloom.murk);
        assert_eq!(bloom.murk_rgb, [92, 150, 58]);

        state
            .algae
            .periphyton_by_habitat
            .insert(HabitatKind::GlassHardscape, 0.0);
        assert_eq!(glass_algae(&state), 0.0);
        let glass = state
            .habitat_registry
            .iter()
            .find(|entry| entry.kind == HabitatKind::GlassHardscape)
            .unwrap();
        let capacity = glass.colonizable_area_cm2 / 10_000.0
            * state.process_params.periphyton_capacity_g_per_m2;
        for (biomass, expected) in [(capacity / 2.0, 0.5), (capacity * 2.0, 1.0)] {
            state
                .algae
                .periphyton_by_habitat
                .insert(HabitatKind::GlassHardscape, biomass);
            assert!((glass_algae(&state) - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn deaths_fade_with_simulated_time() {
        let deaths = [
            Deaths {
                hour: 100,
                count: 2,
            },
            Deaths {
                hour: 140,
                count: 9,
            },
        ];
        let dead = super::dead(&deaths, 147);
        assert_eq!(
            dead.len(),
            MAX_DRAWN_DEAD as usize,
            "drawn dead shrimp are capped"
        );
        assert!(dead
            .iter()
            .all(|dead| (dead.opacity - (1.0 - 7.0 / 48.0)).abs() < 1e-6));
        let dead = super::dead(&deaths[..1], 147);
        assert!((dead[0].opacity - 1.0 / 48.0).abs() < 1e-6);
        assert!(super::dead(&deaths[..1], 148).is_empty());
        let tank = tank();
        let mut view = tank.snapshot().clone();
        (view.day, view.hour) = (6, 3);
        let scene = Scene::from_state(tank.state(), &view, &deaths, 7);
        assert_eq!(scene.recent_deaths, 11, "the count is not capped");
    }

    #[test]
    fn engine_deaths_are_inferred_from_counts() {
        let mut tank = tank();
        let mut native = tank_core::SaveFile::from_json(&tank.save().unwrap())
            .unwrap()
            .into_engine()
            .unwrap();
        let before = tank.snapshot().total_shrimp_count;
        assert!(before > 0);
        let (mut seen, mut hatches, mut checked_reload) = (0, 0, false);
        for _ in 0..24 * 60 {
            let living = tank.snapshot().total_shrimp_count;
            tank.step_hour().unwrap();
            let now = tank.snapshot().total_shrimp_count;
            let hatched = native.step_hour_with_hatches().unwrap();
            hatches += u32::from(hatched > 0);
            let died = tank
                .deaths()
                .last()
                .filter(|d| d.hour == tank.hour())
                .map_or(0, |d| d.count);
            assert_eq!(
                living + hatched,
                now + died,
                "every shrimp is accounted for"
            );
            seen += u32::from(died > 0);
            if !checked_reload
                && died > 0
                && tank
                    .events()
                    .iter()
                    .any(|event| event.kind == tank_core::EventKind::ShrimpDied)
            {
                let mut loaded = crate::model::Tank::load(&tank.save().unwrap()).unwrap();
                assert_eq!(loaded.events(), tank.events());
                assert!(Scene::new(&loaded).dead.is_empty());
                assert_eq!(Scene::new(&loaded).recent_deaths, 0);
                loaded.step_hour().unwrap();
                assert_eq!(Scene::new(&loaded).recent_deaths, 0);
                checked_reload = true;
            }
        }
        assert!(
            checked_reload,
            "no save reloaded with a routine death in its log"
        );
        assert!(seen > 0, "60 days of a stocked tank saw no deaths");
        assert!(hatches > 0, "60 days of a stocked tank saw no hatch");
        assert!(tank
            .deaths()
            .iter()
            .all(|deaths| tank.hour() - deaths.hour < DEATH_CUE_HOURS));
        tank.queue(tank_core::PlayerAction::RemoveShrimp { count: 1 })
            .unwrap();
        let hour = tank.hour();
        let living = tank.snapshot().total_shrimp_count;
        tank.step_hour().unwrap();
        assert_ne!(tank.hour() % 24, 0, "no daily mortality in this hour");
        assert_eq!(tank.snapshot().total_shrimp_count, living - 1);
        assert!(
            tank.deaths().iter().all(|deaths| deaths.hour <= hour),
            "a shrimp removed alive is not a death"
        );
    }

    #[test]
    fn pellets_sink_with_the_hours_since_the_feed_not_the_animation_clock() {
        for spread in [0.0, 1.0] {
            for t in [0.0, 20.0, 86_400.0] {
                let fall = |elapsed| pellet_fall(fade(elapsed, CARE_CUE_HOURS), spread, t);
                assert!((0.0..0.4).contains(&fall(0)), "fresh feed at t = {t}");
                assert!((1..CARE_CUE_HOURS).all(|hour| fall(hour - 1) < fall(hour)));
                assert!((0.8..=1.0).contains(&fall(CARE_CUE_HOURS - 1)));
            }
        }
    }

    #[test]
    fn layout_is_seeded_and_poses_hold_still_on_a_paused_clock() {
        assert_eq!(Layout::new(5), Layout::new(5));
        assert_ne!(Layout::new(5), Layout::new(6));
        let layout = Layout::new(5);
        for spot in layout.shrimp {
            let (x, _) = shrimp_pose(&spot, 0.0, 1.0);
            assert_eq!(shrimp_pose(&spot, 0.0, 0.3), shrimp_pose(&spot, 0.0, 1.0));
            assert!((0.04..=0.96).contains(&x));
            let moved = (1..20).any(|t| shrimp_pose(&spot, f64::from(t), 1.0).0 != x);
            assert!(moved, "a running clock moves every shrimp");
        }
    }

    #[test]
    fn motion_gate_runs_only_when_playing_without_reduced_motion() {
        assert!(!Motion::is_moving(false, false));
        assert!(Motion::is_moving(false, true));
        assert!(!Motion::is_moving(true, false));
        assert!(!Motion::is_moving(true, true));
    }

    #[test]
    fn motion_freezes_on_pause_and_resumes_play_without_jumping() {
        let mut motion = Motion::default();
        // Paused frames hold the animation clock still even when motion is allowed.
        for now in [10.0, 25.0, 60.0] {
            motion.advance(now, Motion::is_moving(false, false));
            assert_eq!(motion.seconds(), 0.0);
        }
        // Starting Play sets the baseline on the first frame, then advances smoothly.
        motion.advance(60.5, Motion::is_moving(false, true));
        assert_eq!(motion.seconds(), 0.0, "starting play does not jump");
        motion.advance(60.55, Motion::is_moving(false, true));
        assert!((motion.seconds() - 0.05).abs() < 1e-6);
        motion.advance(60.60, Motion::is_moving(false, true));
        assert!((motion.seconds() - 0.10).abs() < 1e-6);

        // Pausing holds the clock still across long gaps.
        for now in [60.65, 120.0, 300.0] {
            motion.advance(now, Motion::is_moving(false, false));
            assert!((motion.seconds() - 0.10).abs() < 1e-6);
        }
        // Resuming Play continues from the paused position without jumping.
        motion.advance(300.2, Motion::is_moving(false, true));
        assert!(
            (motion.seconds() - 0.10).abs() < 1e-6,
            "resuming play does not jump"
        );
        motion.advance(300.25, Motion::is_moving(false, true));
        assert!((motion.seconds() - 0.15).abs() < 1e-6);

        // Enabling Reduce motion while playing freezes motion too.
        motion.advance(305.0, Motion::is_moving(true, true));
        assert!((motion.seconds() - 0.15).abs() < 1e-6);
        motion.advance(310.0, Motion::is_moving(false, true));
        assert!((motion.seconds() - 0.15).abs() < 1e-6);
        motion.advance(310.1, Motion::is_moving(false, true));
        assert!((motion.seconds() - 0.25).abs() < 1e-6);
    }

    #[test]
    fn motion_runs_only_while_moving_and_never_jumps() {
        let mut motion = Motion::default();
        motion.advance(100.0, true);
        assert_eq!(
            motion.seconds(),
            0.0,
            "the first frame only starts the clock"
        );
        motion.advance(100.5, true);
        assert_eq!(
            motion.seconds(),
            0.25,
            "a long frame moves at most a quarter second"
        );
        motion.advance(100.6, true);
        assert!((motion.seconds() - 0.35).abs() < 1e-4);
        motion.advance(500.0, false);
        motion.advance(900.0, false);
        assert!((motion.seconds() - 0.35).abs() < 1e-4, "held while still");
        motion.advance(900.1, true);
        assert!(
            (motion.seconds() - 0.35).abs() < 1e-4,
            "resumes without a jump"
        );
    }

    #[test]
    fn shrimp_and_ripple_move_smoothly_past_the_old_wrap_point() {
        let spot = Layout::new(5).shrimp[0];
        let mut motion = Motion {
            seconds: 9_999.999,
            last: Some(0.0),
        };
        let shrimp_before = shrimp_pose(&spot, motion.seconds(), 1.0).0;
        let ripple_before = surface_ripple(motion.seconds(), 0.5);
        motion.advance(0.002, true);
        assert!(motion.seconds() > 10_000.0);
        assert!((shrimp_pose(&spot, motion.seconds(), 1.0).0 - shrimp_before).abs() < 0.001);
        assert!((surface_ripple(motion.seconds(), 0.5) - ripple_before).abs() < 0.005);
    }

    #[test]
    fn description_reads_the_scene() {
        let mut tank = tank();
        let text = describe(&scene_of(tank.state()), tank.snapshot());
        assert!(text.starts_with("Day 0, 00:00, lights off."), "{text}");
        assert!(text.contains("10 shrimp: 10 adults."), "{text}");
        for _ in 0..12 {
            tank.step_hour().unwrap();
        }
        let scene = Scene::new(&tank);
        let text = describe(&scene, tank.snapshot());
        assert!(text.contains("lights on"), "{text}");
        assert!(
            text.contains("Stem plants healthy") || text.contains("Rosette plants"),
            "{text}"
        );

        let mut view = tank.snapshot().clone();
        view.total_shrimp_count = 0;
        let mut quiet = scene.clone();
        let plant = |size| Plant {
            guild: PlantGuild::FastStem,
            size,
            health: 0.9,
        };
        quiet.plants = vec![plant(0.42)];
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Stem plants healthy, biomass at 42% of the crowding level."),
            "{text}"
        );
        quiet.plants = vec![plant(1.0)];
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Stem plants healthy, biomass at or above the crowding level."),
            "{text}"
        );
        quiet.glass_algae = 0.42;
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at 42% of its modeled capacity."),
            "{text}"
        );
        quiet.glass_algae = 0.999;
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at 99% of its modeled capacity."),
            "{text}"
        );
        quiet.glass_algae = 1.0;
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at or above its modeled capacity."),
            "{text}"
        );
        quiet.stress = vec![Stress::LowOxygen];
        quiet.dead = vec![Dead { opacity: 1.0 }; MAX_DRAWN_DEAD as usize];
        quiet.recent_deaths = 11;
        let text = describe(&quiet, &view);
        assert!(
            text.contains("No shrimp. Water would stress shrimp: low oxygen."),
            "{text}"
        );
        assert!(
            text.contains("11 shrimp died in the last two days."),
            "{text}"
        );
    }
}
