//! What the tank drawing shows, derived from simulation state.
//!
//! A [`Scene`] is a pure function of the engine state, its latest snapshot and
//! the deaths the browser has seen, so it is testable without a browser. The
//! page draws it and picks every position with its own generator; nothing here
//! touches the engine's random stream.

use std::borrow::Cow;

use serde::{Serialize, Serializer};
use tank_core::{
    carriers_among, find_habitat,
    systems::shrimp::{
        water_mismatch, COLD_STRESS_MARGIN_C, HEAT_STRESS_ONSET_C, LOW_DO_STRESS_MG_PER_L,
        NITRITE_STRESS_HAZARD_MG_N_PER_L,
    },
    systems::surface_film::film_g_per_m2,
    GlassCells, GlassPatch, HabitatKind, PlantGuild, PlayerAction, StageCohort, SubstrateKind,
    TankSnapshot, TankState, Toll,
};

use crate::{
    model::{again, Cue, Deaths, Tank},
    quick::{Equipment, HOUR_S},
};

/// At most this many living shrimp are drawn one by one.
pub const MAX_DRAWN_SHRIMP: u32 = 112;
/// Small tanks and large species keep the original sample limit.
pub(crate) const BASE_DRAWN_SHRIMP: u32 = 60;
/// Keep the original sample on floors up to the 45 × 24 cm Warm Room.
const SMALL_FLOOR_CM2: f64 = 1080.0;
/// Extra floor of the 60 × 30 cm Medium Planted, the reference tank for the larger sample.
const EXTRA_FLOOR_CM2: f64 = 720.0;
/// Full-size adult sample on the reference floor, selected in the sight trials.
const REFERENCE_SAMPLE: f64 = 83.0;
/// Adult Neocaridina length used for the Medium Planted measurements.
const REFERENCE_LENGTH_CM: f64 = 2.725;
/// Lengths in cm between which a young shrimp comes into sight. Estimates of the sizes in a colony count those above
/// 5 mm, for hardly anybody sees smaller ones. It is a slope, so that a brood comes into sight over some days.
const IN_SIGHT_CM: [f64; 2] = [0.4, 0.5];
/// What a hatchling counts against a shrimp in sight, where not all can be drawn. A choice for the drawing.
const HATCHLING: f64 = 0.05;
/// Most dead shrimp drawn at once.
pub const MAX_DRAWN_DEAD: u32 = 6;
/// Most empty shells drawn at once, those that are easiest to see.
pub const MAX_DRAWN_SHELLS: usize = 12;
/// Length from which a shrimp's shell is drawn, as a share of a grown one's: 7 to 11 mm in a cherry shrimp. Shells of
/// smaller ones are a few pixels of clear film. A choice for the drawing.
const SHOWN_SHELL: f32 = 0.35;
/// Said once in a tank.
pub(crate) const SHELL_SAID: &str =
    "The clear, hollow one is an empty shell, not a dead shrimp. It may stay in.";
/// Simulated hours a dead shrimp stays visible while it fades.
pub const DEATH_CUE_HOURS: u64 = 48;
/// Simulated hours sinking food or a fresh-water swirl stays visible after care.
pub const CARE_CUE_HOURS: u64 = 6;

/// Hardscape surface, as a share of the floor, from which a tank is drawn strewn with rocks.
const ROCKY_SHARE: f64 = 0.25;

/// Shares of what grows on a surface that the engine lets shrimp eat, from its
/// `shrimp_periphyton_accessibility` and `shrimp_feeding`: all on glass and hardscape, less on
/// leaves, on the bed by how well its grains can be grazed, and a part of the fine detritus.
const LEAF_ACCESS: f64 = 0.45;
const BED_ACCESS: [f64; 2] = [0.4, 0.6];
const DETRITUS_ACCESS: f64 = 0.2;
/// Upper halves of close-packed round grains against the floor below them, π/√3. The engine
/// spreads what grows in the bed over every grain in it, and shrimp walk on the top ones only.
const GRAIN_TOPS: f64 = 1.8;
/// Food too thin for a shrimp to stop at, g/m². A choice for the drawing.
const BARE_G_PER_M2: f64 = 0.03;

/// The film on the water, g/m², from which it dulls the shine enough to say so.
const SHOWN_FILM: f32 = 0.05;
/// The film, g/m², from which now and then a shrimp grazes it, enough to say so.
const TELLING_FILM: f32 = 0.2;
/// What ends it goes with its name.
const FILM_SAID: &str =
    "A thin film lies on the calm water. More flow, air or a water change breaks it up.";
/// How much more than its average grows where most does on the glass: `growth` in `www/tank/kit.js`.
const MOST_GROWTH_ON_GLASS: f64 = 2.8;
/// Share of the periphyton capacity from which algae on a surface show as green.
const GREEN: f32 = 0.05;
/// Algae and biofilm, g/m², that make more than a thin film. A choice for the words.
const THICK_FILM_G_PER_M2: f64 = 1.0;

/// A shrimp stress the model is accumulating right now, by its own thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stress {
    Ammonia,
    Nitrite,
    LowOxygen,
    Heat,
    Cold,
    Water,
}

/// How far outside a species' pH and KH counts as a stress to act on, of the engine's 0 to 1.
pub(crate) const UNSUITABLE_WATER: f64 = 0.25;

impl Serialize for Stress {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

impl Stress {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ammonia => "free ammonia",
            Self::Nitrite => "nitrite",
            Self::LowOxygen => "low oxygen",
            Self::Heat => "heat",
            Self::Cold => "cold",
            Self::Water => "unsuitable pH or KH",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Plant {
    pub guild: PlantGuild,
    /// Biomass as a share of the biomass at which the model's crowding index
    /// reaches 1, capped at 1. The drawing scales the plant by it, so 1 fills
    /// the water column.
    pub size: f32,
    /// The guild's health index, 0 to 1.
    pub health: f32,
}

/// What a shrimp finds to graze, dry grams of algae, biofilm and detritus within its reach per m²
/// of each kind of surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Food {
    /// Each pane, then stones and wood, in the order of [`HabitatKind::HARD`].
    pub hard: [f32; 5],
    pub leaves: f32,
    pub bed: f32,
    /// Under the water's surface, an estimate of the drawing.
    pub film: f32,
    /// Where there is less, nobody stops.
    pub bare: f32,
}

/// Cells of a pane that carry the same growth.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Patch {
    pub cells: GlassCells,
    /// As [`Scene::algae`] and [`Scene::glass`] have it for a whole pane, and [`Food::hard`].
    pub algae: f32,
    pub words: &'static str,
    pub food: f32,
}

/// Living shrimp by stage as drawn, capped at [`MAX_DRAWN_SHRIMP`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Shrimp {
    pub adults: u32,
    /// Drawn adults shown as females. The model does not track sex, so this is
    /// half of them, or every berried one when those are more.
    pub females: u32,
    pub sub_adults: u32,
    pub juveniles: u32,
    /// Drawn adults that carry eggs.
    pub berried: u32,
    /// Living shrimp beyond the drawing cap.
    pub hidden: u32,
}

struct ShrimpDrawing {
    bought: u32,
    cap: u32,
}

impl Shrimp {
    pub fn drawn(&self) -> u32 {
        self.adults + self.sub_adults + self.juveniles
    }
}

/// A dead shrimp on the substrate and how visible it still is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Dead {
    pub opacity: f32,
}

/// An empty shell that a shrimp shed.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shell {
    /// Tells it from the others in this tank for as long as it lies there.
    pub key: String,
    /// The stage that shed it, as `www/tank/herd.js` calls it.
    pub stage: &'static str,
    /// As in [`Scene::lengths`].
    pub length: f32,
    /// The share of it that nobody ate and that has not fallen apart.
    pub left: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scene {
    /// Tells the page's own generator where to place things in this tank.
    pub layout_seed: u32,
    /// Tank length, width and height, cm.
    pub size_cm: [f32; 3],
    pub fill_cm: f32,
    /// The top layer, which sets the bed's colour and grain.
    pub substrate: Option<SubstrateKind>,
    /// Combined depth of the substrate layers, cm.
    pub substrate_cm: f32,
    /// Whether rock takes up so much of the tank that it is a lake bed, not a planted tank.
    pub rocky: bool,
    /// Seconds since day 0, 00:00 at which the tank looks like this. The lamp follows it to the minute.
    #[serde(skip)]
    pub clock_s: f64,
    pub lights_on: bool,
    /// Whether the light comes on at any hour of the day.
    pub has_day: bool,
    /// Light intensity index, 0 to 1.
    pub light: f32,
    /// Opacity of the haze seen through the tank's width, 0 to 1.
    pub murk: f32,
    /// Haze colour from the shares of algae, dissolved organics and detritus.
    pub murk_rgb: [u8; 3],
    /// Fraction of the periphyton capacity in use, 0 to 1, on each pane and on stones and wood, in
    /// the order of [`HabitatKind::HARD`].
    pub algae: [f32; 5],
    /// How overgrown each pane is, in words for its algae and biofilm together.
    pub glass: [&'static str; 4],
    /// How the growth lies on each pane that was cleaned in part, or nothing for an even one.
    pub patches: [Vec<Patch>; 4],
    pub food: Food,
    pub plants: Vec<Plant>,
    /// Filter outflow, 1 for the usual flow and at most 1.5, or `None` when the filter is off.
    pub filter: Option<f32>,
    /// Aeration intensity 0 to 1, or `None` when aeration is off.
    pub aeration: Option<f32>,
    pub shrimp: Shrimp,
    /// Body lengths of the adults, sub-adults and juveniles drawn, as shares of a grown one's, the longest first.
    pub lengths: [Vec<f32>; 3],
    /// Shrimp bought since the tank was opened, with those that wait for the hour and without those taken out within
    /// theirs. The drawing tells new ones by it.
    pub bought: u32,
    pub dead: Vec<Dead>,
    pub shells: Vec<Shell>,
    /// How many of the living are under 5 mm.
    #[serde(skip)]
    pub hatchlings: u32,
    /// Who died within the last [`DEATH_CUE_HOURS`], drawn or not, and the hatchlings that did.
    #[serde(skip)]
    pub died: Toll,
    #[serde(skip)]
    pub hatchlings_died: Toll,
    pub stress: Vec<Stress>,
    /// Shrimp turn pale and slow while the model accumulates any stress.
    pub sluggish: bool,
    /// Remaining visibility of food sinking after a feed, 0 to 1.
    pub fed: f32,
    /// Remaining visibility of the swirl after a water change, 0 to 1.
    pub water_changed: f32,
    /// For the latest feed, water change and wipe of the glass, the hour whose reading shows it and how many that hour has,
    /// given or still waiting. The drawing tells new ones by these.
    pub given: [Cue; 3],
}

impl Scene {
    pub(crate) fn preview(tank: &Tank, sample_cap: u32) -> Self {
        Self::with_sample(tank, &[], tank.hour() as f64 * HOUR_S, sample_cap)
    }

    pub fn new(tank: &Tank) -> Self {
        Self::preview(tank, MAX_DRAWN_SHRIMP)
    }

    pub fn with_care(tank: &Tank, care: &[PlayerAction], clock_s: f64) -> Self {
        Self::with_sample(tank, care, clock_s, MAX_DRAWN_SHRIMP)
    }

    /// The tank as it looks at `clock_s`, in the hour under way, once the keeper has
    /// given `care`, which the engine applies with that hour. Only what a hand changes at once differs:
    /// food, new water, shrimp, light, air and clean glass.
    pub(crate) fn with_sample(
        tank: &Tank,
        care: &[PlayerAction],
        clock_s: f64,
        sample_cap: u32,
    ) -> Self {
        let mut state = Cow::Borrowed(tank.state());
        for action in care {
            if let PlayerAction::CleanGlass {
                pane,
                fraction,
                part,
            } = action
            {
                state.to_mut().clean_glass(*pane, part, *fraction);
            }
        }
        let bought = newcomers(tank.state().animal.adult.count, care);
        let mut scene = Self::from_state(
            &state,
            &expected(tank, care),
            ShrimpDrawing {
                bought,
                cap: sample_cap,
            },
            &tank.equipment_after(care),
            tank.deaths(),
            tank.seed().0,
            clock_s,
        );
        let cues = tank.care_cues();
        scene.fed = care_visibility(cues.fed.0, tank.hour());
        scene.water_changed = care_visibility(cues.water_changed.0, tank.hour());
        scene.given = [cues.fed, cues.water_changed, cues.wiped];
        scene.bought = tank.bought().saturating_add(bought);
        let next = |given| again(given, tank.hour() + 1);
        for action in care {
            match action {
                PlayerAction::Feed { grams } if *grams > 0.0 => {
                    scene.fed = 1.0;
                    scene.given[0] = next(scene.given[0]);
                }
                PlayerAction::WaterChangePercent { percent, .. } if *percent > 0.0 => {
                    scene.water_changed = 1.0;
                    scene.given[1] = next(scene.given[1]);
                }
                PlayerAction::CleanGlass { fraction, .. } if *fraction > 0.0 => {
                    scene.given[2] = next(scene.given[2]);
                }
                _ => {}
            }
        }
        scene
    }

    /// Who died in the last two days. Of hatchlings only if hunger, water or a failed molt took some.
    pub(crate) fn deaths_said(&self) -> Option<String> {
        let (died, mut hatchlings) = (self.died.all(), self.hatchlings_died.all());
        if self.hatchlings_died.avoidable() == 0 {
            hatchlings = 0;
        }
        let who = match (died, hatchlings) {
            (0, 0) => return None,
            (_, 0) => format!("{died} shrimp"),
            (0, _) => hatchlings_said(hatchlings),
            _ => format!("{died} shrimp and {}", hatchlings_said(hatchlings)),
        };
        let hunger = match self.died.hunger + self.hatchlings_died.hunger {
            0 => "",
            _ if died + hatchlings == 1 => ", of hunger",
            _ => ", some of hunger",
        };
        Some(format!("{who} died in the last two days{hunger}."))
    }

    pub(crate) fn usual_deaths_said(&self) -> Option<String> {
        let usual = self.died.usual;
        (usual > 0).then(|| format!("{usual} shrimp died lately of age or chance."))
    }

    /// The hatchlings that were lost as some are in every tank, and many in a full one.
    pub(crate) fn losses_said(&self) -> Option<String> {
        let Toll { usual, .. } = self.hatchlings_died;
        if usual == 0 || self.hatchlings_died.avoidable() > 0 {
            return None;
        }
        let were = if usual == 1 { "was" } else { "were" };
        let when = if self.died.all() > 0 {
            "too"
        } else {
            "in the last two days"
        };
        Some(format!(
            "{} {were} lost {when}, which is usual.",
            hatchlings_said(usual)
        ))
    }

    fn from_state(
        state: &TankState,
        view: &TankSnapshot,
        ShrimpDrawing { bought, cap }: ShrimpDrawing,
        equipment: &Equipment,
        deaths: &[Deaths],
        seed: u64,
        clock_s: f64,
    ) -> Self {
        let geometry = &state.geometry;
        let hour = u64::from(view.day) * 24 + u64::from(view.hour);
        let substrate_depth: f64 = state
            .substrate_layers
            .iter()
            .map(|layer| layer.depth_cm.max(0.0))
            .sum();
        let (murk, murk_rgb) = haze(state);
        let stress = stress(state, view);
        let params = &state.shrimp_params;
        let grown_cm =
            tank_data::shrimp_length_cm(&params.species_id).unwrap_or(REFERENCE_LENGTH_CM);
        let limit = sample_limit(state, grown_cm, cap);
        let chance = chances(view, state, grown_cm, limit);
        let shrimp = shrimp(view, state, limit, &chance);
        let filter = equipment.turnovers_per_hour().map(|turnover| {
            (turnover / 10.0).clamp(0.0, 1.5) as f32
                * unit(state.hardware.filter.cleanliness_index).max(0.15)
        });
        Self {
            layout_seed: (seed ^ (seed >> 32)) as u32,
            size_cm: [geometry.length_cm, geometry.width_cm, geometry.height_cm]
                .map(|cm| cm as f32),
            fill_cm: geometry.fill_height_cm as f32,
            substrate: state.substrate_layers.first().map(|layer| layer.kind),
            substrate_cm: substrate_depth as f32,
            rocky: geometry.hardscape_area_cm2
                > ROCKY_SHARE * geometry.length_cm * geometry.width_cm,
            clock_s,
            lights_on: equipment.lit_at(clock_s),
            has_day: equipment.light_on(),
            light: unit(equipment.light_intensity()),
            murk,
            murk_rgb,
            algae: HabitatKind::HARD.map(|kind| green(state, kind)),
            glass: std::array::from_fn(|pane| {
                overgrown(state, grown(state, HabitatKind::HARD[pane]))
            }),
            patches: std::array::from_fn(|pane| patches(state, HabitatKind::HARD[pane])),
            food: food(state),
            plants: plants(state),
            filter,
            aeration: equipment.air_on().then(|| unit(equipment.air_intensity())),
            shrimp,
            lengths: [
                (
                    &state.animal.adult,
                    params.mature_mass_g,
                    [view.adult_shrimp_count, bought],
                    shrimp.adults,
                ),
                (
                    &state.animal.sub_adult,
                    params.sub_adult_mass_g,
                    [state.animal.sub_adult.count, 0],
                    shrimp.sub_adults,
                ),
                (
                    &state.animal.juvenile,
                    params.juvenile_mass_g,
                    [state.animal.juvenile.count, 0],
                    shrimp.juveniles,
                ),
            ]
            .map(|(stage, from_g, counts, drawn)| {
                lengths(stage, [from_g, params.adult_mass_g], counts, drawn, &chance)
            }),
            bought: 0,
            dead: dead(deaths, hour),
            shells: shells(state),
            hatchlings: state.animal.hatchlings(params),
            died: recent(deaths, hour).map(|deaths| deaths.shrimp).sum(),
            hatchlings_died: recent(deaths, hour).map(|deaths| deaths.hatchlings).sum(),
            sluggish: !stress.is_empty(),
            stress,
            fed: 0.0,
            water_changed: 0.0,
            given: [(None, 0); 3],
        }
    }
}

/// The latest reading with the shrimp that `care` adds or takes out.
pub fn expected(tank: &Tank, care: &[PlayerAction]) -> TankSnapshot {
    let mut view = tank.snapshot().clone();
    for action in care {
        if let PlayerAction::RemoveShrimp { count } = action {
            let adults = view.adult_shrimp_count;
            view.berried_females_count -=
                carriers_among(view.berried_females_count, (*count).min(adults), adults);
        }
        for count in [&mut view.adult_shrimp_count, &mut view.total_shrimp_count] {
            *count = match action {
                PlayerAction::AddShrimp { count: more } => count.saturating_add(*more),
                PlayerAction::RemoveShrimp { count: fewer } => count.saturating_sub(*fewer),
                _ => *count,
            };
        }
    }
    view
}

/// How many of the adults are new once queued `care` has run in its order. Of those that a keeper takes out the engine
/// first counts the share of the older ones, so rounding falls to the new.
pub(crate) fn newcomers(mut adults: u32, care: &[PlayerAction]) -> u32 {
    let mut new = 0u32;
    for action in care {
        match action {
            PlayerAction::AddShrimp { count } => {
                new = new.saturating_add(*count);
                adults = adults.saturating_add(*count);
            }
            PlayerAction::RemoveShrimp { count } => {
                let gone = (*count).min(adults);
                new -= gone - carriers_among(adults - new, gone, adults);
                adults -= gone;
            }
            _ => {}
        }
    }
    new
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
            params.detritus_extinction_coeff_per_cm_per_g_l * state.drifting_crumbs_g() / volume_l,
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

/// Dry grams of algae and of biofilm on each m² of a kind of surface.
fn grown(state: &TankState, kind: HabitatKind) -> [f64; 2] {
    let area_m2 = find_habitat(&state.habitat_registry, kind)
        .map_or(0.0, |habitat| habitat.colonizable_area_cm2 / 10_000.0);
    [
        &state.algae.periphyton_by_habitat,
        &state.microbe.decomposer_by_habitat,
    ]
    .map(|pools| match pools.get(&kind) {
        Some(biomass_g) if area_m2 > 0.0 => biomass_g / area_m2,
        _ => 0.0,
    })
}

/// Share of the periphyton capacity that `algae` use.
fn used(state: &TankState, algae: f64) -> f32 {
    let capacity = state.process_params.periphyton_capacity_g_per_m2;
    if capacity > 0.0 {
        unit(algae / capacity)
    } else {
        0.0
    }
}

pub(crate) fn green(state: &TankState, kind: HabitatKind) -> f32 {
    used(state, grown(state, kind)[0])
}

fn patches(state: &TankState, kind: HabitatKind) -> Vec<Patch> {
    let [algae, biofilm] = grown(state, kind);
    let patch = |patch: &GlassPatch| {
        let grown = [patch.algae * algae, patch.biofilm * biofilm];
        Patch {
            cells: *patch.cells(),
            algae: used(state, grown[0]),
            words: overgrown(state, grown),
            food: finite(grown.iter().sum()),
        }
    };
    let patches = state.glass_patches.get(&kind);
    patches.into_iter().flatten().map(patch).collect()
}

fn overgrown(state: &TankState, grown: [f64; 2]) -> &'static str {
    let grams: f64 = grown.iter().sum();
    if grams * MOST_GROWTH_ON_GLASS <= BARE_G_PER_M2 {
        "clean"
    } else if used(state, grown[0]) >= GREEN {
        match grams / state.process_params.periphyton_capacity_g_per_m2 {
            share if share < 0.2 => "light green",
            share if share < 0.6 => "green",
            _ => "thick green",
        }
    } else if grams < THICK_FILM_G_PER_M2 {
        "thin film"
    } else {
        "thick film"
    }
}

/// Food per area of each kind of surface.
fn food(state: &TankState) -> Food {
    let grown = |kind| grown(state, kind).iter().sum::<f64>();
    let hard = HabitatKind::HARD.map(grown);
    let grains = if state.substrate_depth_cm() > 0.0 {
        let access = BED_ACCESS[0]
            + BED_ACCESS[1] * state.avg_substrate_index(|layer| layer.grazing_surface_index);
        GRAIN_TOPS * access.clamp(0.0, 1.0) * grown(HabitatKind::SubstrateSurface)
    } else {
        // A bare floor, which the engine does not count, is as untouched as the stones on it.
        hard[4]
    };
    let detritus = DETRITUS_ACCESS * state.detritus.fine_detritus_g_total()
        / state.geometry.footprint_area_m2().max(f64::MIN_POSITIVE);
    Food {
        hard: hard.map(finite),
        leaves: finite(LEAF_ACCESS * grown(HabitatKind::PlantSurfaces)),
        bed: finite(grains + detritus),
        film: finite(film_g_per_m2(state)),
        bare: BARE_G_PER_M2 as f32,
    }
}

fn finite(value: f64) -> f32 {
    if value.is_finite() {
        value.max(0.0) as f32
    } else {
        0.0
    }
}

/// Each guild's size is its share of the biomass at which the model's
/// crowding index reaches 1, that of moss its share of a full cover of the
/// stones and wood. Guilds with no biomass are not drawn.
fn plants(state: &TankState) -> Vec<Plant> {
    let full_g = state.geometry.footprint_area_m2()
        * state
            .process_params
            .plant_crowding_biomass_g_per_m2
            .max(1.0);
    [
        (PlantGuild::FastStem, full_g),
        (PlantGuild::RootFeedingRosette, full_g),
        (PlantGuild::Moss, state.full_moss_g()),
    ]
    .into_iter()
    .filter_map(|(guild, full_g)| {
        let (biomass, health_weight) = state
            .plant_guilds
            .iter()
            .filter(|plant| plant.guild == guild && plant.biomass_g > 0.0)
            .fold((0.0, 0.0), |(biomass, health_weight), plant| {
                (
                    biomass + plant.biomass_g,
                    health_weight + plant.biomass_g * f64::from(unit(plant.health_index)),
                )
            });
        (biomass > 0.0).then(|| Plant {
            guild,
            size: unit(biomass / full_g.max(f64::MIN_POSITIVE)),
            health: unit(health_weight / biomass),
        })
    })
    .collect()
}

/// More of a colony fits over spare floor when its adults take up less space.
fn sample_limit(state: &TankState, grown_cm: f64, cap: u32) -> u32 {
    let extra_floor = state.geometry.footprint_area_cm2() - SMALL_FLOOR_CM2;
    if cap == BASE_DRAWN_SHRIMP || extra_floor <= 0.0 {
        return BASE_DRAWN_SHRIMP;
    }
    let adult = &state.animal.adult;
    let params = &state.shrimp_params;
    let footprint: f64 = young(adult, adult.count)
        .map(|(count, stored_g)| {
            let length = ((params.mature_mass_g + stored_g) / params.adult_mass_g).cbrt();
            count * length.min(1.0).powi(2)
        })
        .sum();
    let adult_area = if adult.count == 0 {
        1.0
    } else {
        (footprint / f64::from(adult.count)).max(0.6)
    };
    let base = f64::from(BASE_DRAWN_SHRIMP);
    let extra_space = extra_floor / EXTRA_FLOOR_CM2 * (REFERENCE_LENGTH_CM / grown_cm).powi(2);
    (base + extra_space * (REFERENCE_SAMPLE / adult_area - base))
        .round()
        .min(f64::from(cap)) as u32
}

/// The chance of a living shrimp to be one of those drawn, by its mass in g: so that of the drawn about as many are
/// young, medium and large as of all in sight. Adults and sub-adults count in full, for in every species they are longer.
fn chances(
    view: &TankSnapshot,
    state: &TankState,
    grown_cm: f64,
    limit: u32,
) -> impl Fn(f64) -> f64 {
    let params = &state.shrimp_params;
    let (grown_g, hatched_g) = (params.adult_mass_g, params.juvenile_mass_g);
    let older = f64::from(view.adult_shrimp_count) + f64::from(view.sub_adult_count);
    let crowded = limit > BASE_DRAWN_SHRIMP
        && grown_cm >= 2.0
        && older + f64::from(view.juveniles_count) > f64::from(BASE_DRAWN_SHRIMP);
    let worth = move |mass_g: f64| {
        let [from, to] = IN_SIGHT_CM;
        let length_cm = grown_cm * (mass_g / grown_g).cbrt();
        let seen = ((length_cm - from) / (to - from)).clamp(HATCHLING, 1.0);
        // On a whole-tank view a small body is harder to make out. More of the
        // juveniles past hatchling size get drawing places when there is room.
        let juvenile =
            ((length_cm - to) / 0.25).clamp(0.0, 1.0) * ((1.65 - length_cm) / 0.35).clamp(0.0, 1.0);
        seen * if crowded { 1.0 + juvenile } else { 1.0 }
    };
    let mut groups: Vec<_> = young(&state.animal.juvenile, view.juveniles_count)
        .map(|(count, stored_g)| (count, worth(hatched_g + stored_g)))
        .collect();
    groups.push((older, 1.0));
    groups.sort_by(|a, b| b.1.total_cmp(&a.1));
    // Of those that count most all are drawn, as long as the places last for them.
    let mut room = f64::from(limit);
    let mut rest: f64 = groups.iter().map(|(count, worth)| count * worth).sum();
    let mut rate = f64::INFINITY;
    for (count, worth) in groups {
        if count > 0.0 && room * worth < rest {
            rate = room / rest;
            break;
        }
        room -= count;
        rest -= count * worth;
    }
    move |mass_g| (rate * worth(mass_g)).min(1.0)
}

/// The broods of a stage of `all`, as their number and what each of them has stored. Those in no brood have just come.
fn young(stage: &StageCohort, all: u32) -> impl Iterator<Item = (f64, f64)> + '_ {
    let known: u64 = stage.ages.iter().map(|brood| u64::from(brood.count)).sum();
    let broods = stage.ages.iter();
    broods
        .map(|brood| (f64::from(brood.count), brood.stored_g))
        .chain([(u64::from(all).saturating_sub(known) as f64, 0.0)])
}

fn shrimp(
    view: &TankSnapshot,
    state: &TankState,
    limit: u32,
    chance: impl Fn(f64) -> f64,
) -> Shrimp {
    let params = &state.shrimp_params;
    let counts = [
        view.adult_shrimp_count,
        view.sub_adult_count,
        view.juveniles_count,
    ];
    let total = counts.iter().copied().fold(0u32, u32::saturating_add);
    let share = chance(params.adult_mass_g);
    let drawn = total.min(limit);
    // Rounded one after the other, so that they make up the whole.
    let upto = |older: f64| ((older * share).round() as u32).min(drawn);
    let adults = upto(f64::from(counts[0]));
    let grown = upto(f64::from(counts[0]) + f64::from(counts[1]));
    let (sub_adults, juveniles) = (grown - adults, drawn - grown);
    let berried = if view.berried_females_count == 0 || adults == 0 {
        0
    } else {
        let share = u64::from(view.berried_females_count.min(view.adult_shrimp_count))
            * u64::from(adults)
            / u64::from(view.adult_shrimp_count);
        (share as u32).clamp(1, adults)
    };
    Shrimp {
        adults,
        females: adults.div_ceil(2).max(berried),
        sub_adults,
        juveniles,
        berried,
        hidden: total - (adults + sub_adults + juveniles),
    }
}

/// Lengths of `drawn` shrimp picked from the `all` of a stage that begins at the body `from_g`, each by its `chance`.
/// Full-grown ones were `bought` for it, and the others are as those of the stage. A body of the same shape is as long
/// as the cube root of its mass.
fn lengths(
    stage: &StageCohort,
    [from_g, adult_g]: [f64; 2],
    [all, bought]: [u32; 2],
    drawn: u32,
    chance: impl Fn(f64) -> f64,
) -> Vec<f32> {
    // Of the others only their number is known, so each brood counts by its share of them.
    let here = f64::from(stage.count.max(1));
    let others = f64::from(all.saturating_sub(bought));
    let mut broods: Vec<_> = young(stage, stage.count.max(1))
        .map(|(count, stored_g)| (stored_g, count * others * chance(from_g + stored_g)))
        .collect();
    broods.push((adult_g - from_g, f64::from(bought) * here * chance(adult_g)));
    broods.sort_by(|a, b| b.0.total_cmp(&a.0));
    let whole: f64 = broods.iter().map(|(_, weight)| weight).sum();
    (0..drawn)
        .map(|i| {
            let mut place = (f64::from(i) + 0.5) * whole / f64::from(drawn);
            let brood = broods.iter().find(|(_, weight)| {
                place -= weight;
                place < 0.0
            });
            let stored_g = brood.map_or(0.0, |brood| brood.0);
            unit(((from_g + stored_g) / adult_g).cbrt())
        })
        .collect()
}

fn hatchlings_said(count: u32) -> String {
    format!("{count} hatchling{}", if count == 1 { "" } else { "s" })
}

fn recent(deaths: &[Deaths], hour: u64) -> impl DoubleEndedIterator<Item = &Deaths> {
    deaths
        .iter()
        .filter(move |deaths| hour >= deaths.hour && hour - deaths.hour < DEATH_CUE_HOURS)
}

/// The bodies on the bed. Nobody sees those of hatchlings.
fn dead(deaths: &[Deaths], hour: u64) -> Vec<Dead> {
    let mut dead: Vec<Dead> = recent(deaths, hour)
        .rev()
        .flat_map(|deaths| {
            let opacity = fade(hour - deaths.hour, DEATH_CUE_HOURS);
            std::iter::repeat_n(Dead { opacity }, deaths.shrimp.all() as usize)
        })
        .take(MAX_DRAWN_DEAD as usize)
        .collect();
    dead.reverse();
    dead
}

/// The shells that are drawn, the easiest to see first.
fn shells(state: &TankState) -> Vec<Shell> {
    let stages = ["adult", "subAdult", "juvenile"];
    let mut shells: Vec<_> = (stages.into_iter().zip(state.animal.shells()))
        .flat_map(|(stage, lots)| lots.iter().map(move |lot| (stage, lot)))
        .flat_map(|(stage, lot)| {
            let grown = lot.body_g / state.shrimp_params.adult_mass_g;
            let night = i64::from(state.environment.day) - i64::from(lot.days);
            let shell = move |n| Shell {
                key: format!("{stage} {night} {n}"),
                stage,
                length: unit(grown.cbrt()),
                left: unit(lot.left),
            };
            (0..lot.count.min(MAX_DRAWN_SHELLS as u32)).map(shell)
        })
        .filter(|shell| shell.length >= SHOWN_SHELL)
        .collect();
    shells.sort_by(|a, b| (b.length * b.left).total_cmp(&(a.length * a.left)));
    shells.truncate(MAX_DRAWN_SHELLS);
    shells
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
        (
            water_mismatch(view.ph, view.kh_d, params) > UNSUITABLE_WATER,
            Stress::Water,
        ),
    ]
    .into_iter()
    .filter_map(|(active, stress)| active.then_some(stress))
    .collect()
}

/// What a sighted keeper reads from the drawing, as sentences for speech.
pub fn describe(scene: &Scene, view: &TankSnapshot) -> String {
    let minutes = (scene.clock_s / 60.0) as u64;
    let mut parts = vec![format!(
        "Day {}, {:02}:{:02}, lights {}.",
        minutes / 1440,
        minutes / 60 % 24,
        minutes % 60,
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
        let (name, full) = match plant.guild {
            PlantGuild::FastStem => ("Stem plants", "the crowding level"),
            PlantGuild::RootFeedingRosette => ("Rosette plants", "the crowding level"),
            PlantGuild::Moss => ("Moss", "a full cover"),
        };
        let health = match plant.health {
            h if h >= 0.7 => "healthy",
            h if h >= 0.4 => "yellowing",
            _ => "dying",
        };
        parts.push(if plant.size >= 1.0 {
            format!("{name} {health}, biomass at or above {full}.")
        } else {
            format!(
                "{name} {health}, biomass at {:.0}% of {full}.",
                plant.size * 100.0
            )
        });
    }
    for (panes, words) in by_pane(&scene.glass) {
        parts.push(match panes {
            Some(panes) => format!("{}: {words}.", capitalized(&panes)),
            None => format!("Glass: {words}."),
        });
    }
    for (name, patches) in ["front", "back", "left", "right"]
        .iter()
        .zip(&scene.patches)
    {
        let mut shares: Vec<(&str, f64)> = Vec::new();
        for Patch { words, cells, .. } in patches {
            match shares.iter_mut().find(|(other, _)| other == words) {
                Some((_, share)) => *share += cells.share(),
                None => shares.push((words, cells.share())),
            }
        }
        if shares.len() > 1 {
            let told = |(words, share): &(&str, f64)| format!("{:.0}% {words}", share * 100.0);
            let told: Vec<_> = shares.iter().map(told).collect();
            parts.push(format!("Of the {name} pane {}.", told.join(", ")));
        }
    }
    let used: [f32; 4] = std::array::from_fn(|pane| (scene.algae[pane] * 100.0).floor());
    for (panes, percent) in by_pane(&used) {
        let on = panes.map_or(String::new(), |panes| format!(" on the {panes}"));
        if percent >= 100.0 {
            parts.push(format!(
                "Glass algae is at or above its modeled capacity{on}."
            ));
        } else if percent >= GREEN * 100.0 {
            parts.push(format!(
                "Glass algae is at {percent:.0}% of its modeled capacity{on}."
            ));
        }
    }
    if scene.food.film >= SHOWN_FILM {
        parts.push(FILM_SAID.into());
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
    if total > 0 {
        let Food { bed, film, .. } = scene.food;
        // None grazes a clean pane. Of the others only those as rich as the bed are worth telling.
        let grazed: [_; 4] = std::array::from_fn(|pane| match scene.glass[pane] {
            "clean" => Some(false),
            _ => (scene.food.hard[pane] >= bed).then_some(true),
        });
        for (panes, grazed) in by_pane(&grazed) {
            let (panes, are) = match panes {
                Some(panes) if panes.ends_with('s') => (panes, "are"),
                Some(panes) => (panes, "is"),
                None => ("glass".into(), "is"),
            };
            match grazed {
                Some(true) => {
                    parts.push(format!("Shrimp graze algae and biofilm on the {panes}."));
                }
                Some(false) => {
                    parts.push(format!(
                        "No shrimp graze on the {panes}, which {are} clean."
                    ));
                }
                None => {}
            }
        }
        if film >= TELLING_FILM {
            parts.push("Shrimp graze the film under the water's surface.".into());
        }
    }
    if !scene.stress.is_empty() {
        let causes: Vec<_> = scene.stress.iter().map(|stress| stress.label()).collect();
        parts.push(if total > 0 {
            format!("Shrimp sluggish, stressed by {}.", causes.join(", "))
        } else {
            format!("Water would stress shrimp: {}.", causes.join(", "))
        });
    }
    parts.extend(scene.deaths_said());
    parts.extend(scene.losses_said());
    match scene.shells.len() {
        0 => {}
        1 => parts.push("An empty shell lies in the tank.".into()),
        count => parts.push(format!("{count} empty shells lie in the tank.")),
    }
    if scene.fed > 0.0 {
        parts.push("Food sinking.".into());
    }
    if scene.water_changed > 0.0 {
        parts.push("Fresh water swirling in.".into());
    }
    parts.join(" ")
}

/// The panes with the same value together, such as "back and left panes", or `None` for all four.
fn by_pane<T: Copy + PartialEq>(values: &[T; 4]) -> Vec<(Option<String>, T)> {
    let mut groups: Vec<(Vec<&str>, T)> = Vec::new();
    for (name, &value) in ["front", "back", "left", "right"].into_iter().zip(values) {
        match groups.iter_mut().find(|(_, other)| *other == value) {
            Some((names, _)) => names.push(name),
            None => groups.push((vec![name], value)),
        }
    }
    let told = |names: Vec<&str>| match names.split_last() {
        Some((_, [])) => Some(format!("{} pane", names[0])),
        Some((last, more)) if names.len() < 4 => {
            Some(format!("{} and {last} panes", more.join(", ")))
        }
        _ => None,
    };
    groups
        .into_iter()
        .map(|(names, value)| (told(names), value))
        .collect()
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{AgeGroup, GlassPane, PlantGuildState, SimSeed, SimulationEngine};

    fn tank() -> crate::model::Tank {
        let options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
        crate::model::Tank::start("medium_planted", SimSeed(7), options).unwrap()
    }

    fn toll(usual: u32, hunger: u32) -> Toll {
        Toll {
            usual,
            hunger,
            harm: 0,
        }
    }

    fn scene_of(state: &TankState) -> Scene {
        let view = tank_core::Engine::from_parts(state.clone(), vec![]).snapshot();
        scene_of_view(state, &view)
    }

    fn scene_of_view(state: &TankState, view: &TankSnapshot) -> Scene {
        let clock_s = (f64::from(view.day) * 24.0 + f64::from(view.hour)) * HOUR_S;
        Scene::from_state(
            state,
            view,
            ShrimpDrawing {
                bought: 0,
                cap: MAX_DRAWN_SHRIMP,
            },
            &Equipment::new(state),
            &[],
            7,
            clock_s,
        )
    }

    #[test]
    fn plant_size_follows_biomass_up_to_the_crowding_scale() {
        let tank = tank();
        let mut state = tank.state().clone();
        let full_g = state.geometry.footprint_area_m2()
            * state.process_params.plant_crowding_biomass_g_per_m2;
        let plant = |guild, biomass_g, health_index| PlantGuildState {
            guild,
            biomass_g,
            tissue_mg_per_g: tank_core::FULL_PLANT_TISSUE,
            health_index,
            crowding_index: 0.0,
            habitat_index: 1.0,
            water_column_uptake_bias: None,
            substrate_uptake_bias: None,
        };
        state.plant_guilds = vec![
            plant(PlantGuild::RootFeedingRosette, 0.0, 1.0),
            plant(PlantGuild::FastStem, full_g / 4.0, 1.0),
        ];
        assert_eq!(
            plants(&state).len(),
            1,
            "a guild with no biomass is not drawn"
        );
        assert_eq!(plants(&state)[0].size, 0.25);
        state
            .plant_guilds
            .push(plant(PlantGuild::FastStem, 1.75 * full_g, 0.0));
        let grouped = plants(&state);
        assert_eq!(grouped.len(), 1);
        assert_eq!((grouped[0].size, grouped[0].health), (1.0, 0.125));
    }

    #[test]
    fn planted_tank_has_room_for_a_larger_sample() {
        let mut state = tank().state().clone();
        let mut view = tank().snapshot().clone();
        state.animal.adult.count = 160;
        view.adult_shrimp_count = 160;
        let drawn = |state: &TankState, cap| {
            let scene = Scene::from_state(
                state,
                &view,
                ShrimpDrawing { bought: 0, cap },
                &Equipment::new(state),
                &[],
                7,
                0.0,
            );
            assert_eq!(scene.shrimp.drawn() + scene.shrimp.hidden, 160);
            assert_eq!(scene.lengths[0].len(), scene.shrimp.drawn() as usize);
            scene.shrimp.drawn()
        };
        assert_eq!(drawn(&state, MAX_DRAWN_SHRIMP), MAX_DRAWN_SHRIMP);
        assert_eq!(drawn(&state, BASE_DRAWN_SHRIMP), BASE_DRAWN_SHRIMP);
        state.animal.adult.ages = vec![AgeGroup {
            count: 160,
            days: 90.0,
            stored_g: state.shrimp_params.adult_mass_g - state.shrimp_params.mature_mass_g,
            molts: 0.0,
        }];
        assert_eq!(drawn(&state, MAX_DRAWN_SHRIMP), REFERENCE_SAMPLE as u32);
        state.geometry.length_cm = 45.0;
        state.geometry.width_cm = 24.0;
        assert_eq!(drawn(&state, MAX_DRAWN_SHRIMP), BASE_DRAWN_SHRIMP);
    }

    #[test]
    fn shrimp_are_capped_with_the_rest_counted() {
        let mut state = tank().state().clone();
        state.geometry.length_cm = 30.0;
        let mut view = tank().snapshot().clone();
        let mut drawn = |[adults, sub_adults, juveniles]: [u32; 3], berried, grown: u32| {
            view.adult_shrimp_count = adults;
            view.sub_adult_count = sub_adults;
            view.juveniles_count = juveniles;
            view.berried_females_count = berried;
            let animal = &mut state.animal;
            (animal.adult.count, animal.sub_adult.count) = (adults, sub_adults);
            animal.juvenile.count = juveniles;
            animal.juvenile.ages = vec![AgeGroup {
                count: grown,
                days: 30.0,
                stored_g: 0.01,
                molts: 0.0,
            }];
            let scene = scene_of_view(&state, &view);
            let long = scene.lengths[2].iter().filter(|long| **long > 0.4).count();
            (scene.shrimp, long)
        };
        let mut places = |counts, grown| {
            let (shrimp, long) = drawn(counts, 0, grown);
            let all: u32 = counts.iter().copied().fold(0, u32::saturating_add);
            assert_eq!(shrimp.drawn(), all.min(BASE_DRAWN_SHRIMP));
            assert_eq!(shrimp.hidden, all - shrimp.drawn());
            ([shrimp.adults, shrimp.sub_adults, shrimp.juveniles], long)
        };
        assert_eq!(places([30, 20, 10], 4), ([30, 20, 10], 4));
        assert_eq!(places([61, 0, 0], 0), ([60, 0, 0], 0));
        // Of a large colony as many are young as of all that can be seen in it.
        assert_eq!(places([60, 90, 50], 50), ([18, 27, 15], 15));
        // Twenty hatchlings count as one of the others.
        assert_eq!(places([60, 90, 350], 50), ([17, 25, 18], 14));
        // All that can be seen in a young colony are drawn, and hatchlings take the places that are left.
        assert_eq!(places([12, 2, 124], 6), ([12, 2, 46], 6));
        assert_eq!(places([u32::MAX; 3], 0), ([29, 30, 1], 0));

        let mut eggs = |berried| {
            let shrimp = drawn([90, 0, 30], berried, 30).0;
            assert_eq!(shrimp.adults, 45);
            (shrimp.berried, shrimp.females)
        };
        assert_eq!(eggs(9), (4, 23), "9 of 90 adults berried is 4.5 of 45");
        assert_eq!(eggs(90), (45, 45));
        assert_eq!(eggs(1), (1, 23), "one berried female always shows");
    }

    #[test]
    fn shrimp_are_as_long_as_their_broods_have_grown() {
        let brood = |count, stored_g| AgeGroup {
            count,
            days: 0.0,
            stored_g,
            molts: 0.0,
        };
        let mut stage = StageCohort {
            count: 40,
            ages: vec![brood(30, 0.0), brood(10, 0.0598)],
            ..tank().state().animal.juvenile.clone()
        };
        let drawn =
            |stage: &StageCohort, drawn| lengths(stage, [0.0002, 0.12], [40, 0], drawn, |_| 1.0);
        // 60 mg of a grown 120 is 0.794 of its length, and a hatchling of 0.2 mg is 0.119.
        let near = |lengths: Vec<f32>, expected: &[f32]| {
            assert_eq!(lengths.len(), expected.len());
            for (length, expected) in lengths.iter().zip(expected) {
                assert!((length - expected).abs() < 1e-3, "{lengths:?}");
            }
        };
        near(drawn(&stage, 4), &[0.794, 0.119, 0.119, 0.119]);
        assert!(drawn(&stage, 40)[..10].iter().all(|length| *length > 0.7));
        // Store beyond the full body makes nobody longer.
        near(
            lengths(&stage, [0.1, 0.12], [40, 0], 4, |_| 1.0),
            &[1.0, 0.941, 0.941, 0.941],
        );
        // Those in no brood have just begun the stage.
        stage.ages.clear();
        near(drawn(&stage, 2), &[0.119, 0.119]);
        // Shrimp from the shop are full grown, also while they wait for the hour.
        let mut empty = tank().state().clone();
        empty.animal = Default::default();
        let empty = tank_core::SaveFile::new(empty, vec![]).to_json().unwrap();
        let empty = Tank::load(&empty).unwrap();
        let two = [
            PlayerAction::RemoveShrimp { count: 2 },
            PlayerAction::AddShrimp { count: 2 },
        ];
        near(
            Scene::with_care(&empty, &two[1..], 0.0).lengths[0].clone(),
            &[1.0; 2],
        );
        // As many may go as come: 2 of 4 that have just matured, at 0.747 of the length.
        let mut young = tank().state().clone();
        young.animal = Default::default();
        young.animal.adult.count = 4;
        let young = tank_core::SaveFile::new(young, vec![]).to_json().unwrap();
        let young = Tank::load(&young).unwrap();
        near(
            Scene::with_care(&young, &two, 0.0).lengths[0].clone(),
            &[1.0, 1.0, 0.747, 0.747],
        );
        // Who comes first may leave again: 2 of 6, and of them 1 of the 2.
        near(
            Scene::with_care(&young, &[two[1].clone(), two[0].clone()], 0.0).lengths[0].clone(),
            &[1.0, 0.747, 0.747, 0.747],
        );
        // So one has come, before the hour and after it.
        let mut stayed = young.fork();
        for care in two.iter().rev() {
            stayed.queue(care.clone()).unwrap();
        }
        assert_eq!(
            Scene::with_care(&young, &stayed.queued_actions(), 0.0).bought,
            1
        );
        stayed.step_hour().unwrap();
        assert_eq!(Scene::new(&stayed).bought, 1);
        // One of two goes, and it is the one that was there.
        let mut one = young.state().clone();
        one.animal.adult.count = 1;
        one.animal.adult.ages.clear();
        let one = tank_core::SaveFile::new(one, vec![]).to_json().unwrap();
        let one = Tank::load(&one).unwrap();
        let turn = [
            PlayerAction::AddShrimp { count: 1 },
            PlayerAction::RemoveShrimp { count: 1 },
        ];
        let lengths =
            |tank: &Tank, care: &[_]| Scene::with_care(tank, care, 0.0).lengths[0].clone();
        near(lengths(&one, &turn), &[1.0]);
        let mut after = one.fork();
        // The one that waits for the hour is the one that came with it.
        assert_eq!(Scene::with_care(&one, &turn, 0.0).bought, 1);
        for care in turn {
            after.queue(care).unwrap();
        }
        after.step_hour().unwrap();
        near(lengths(&after, &[]), &[1.0]);
        assert_eq!(Scene::new(&after).bought, 1);
    }

    #[test]
    fn only_deaths_of_hunger_are_called_so() {
        let mut state = tank().state().clone();
        let a_day_after_the_load = |state: &TankState| {
            let save = tank_core::SaveFile::new(state.clone(), vec![]);
            let mut tank = crate::model::Tank::load(&save.to_json().unwrap()).unwrap();
            for _ in 0..24 {
                tank.step_hour().unwrap();
            }
            let scene = Scene::new(&tank);
            (scene.died, scene.hatchlings_died)
        };
        state.process_params.shrimp_base_mortality_per_day = 0.4;
        let (grown, _) = a_day_after_the_load(&state);
        assert!(grown.usual > 0 && grown.avoidable() == 0, "{grown:?}");
        // Of many hatchlings without food for days only hunger takes some.
        state.process_params.shrimp_base_mortality_per_day = 0.0;
        state.animal.juvenile.count = 200;
        state.animal.fed = tank_core::Fed {
            found: 0.0,
            ..Default::default()
        };
        state.algae.set_periphyton_total(0.0);
        state.detritus.fine_detritus = Default::default();
        state.detritus.particulate_organics = Default::default();
        let (grown, hatchlings) = a_day_after_the_load(&state);
        assert_eq!(grown.all() + hatchlings.harm, 0);
        assert!(hatchlings.hunger > 0);
    }

    #[test]
    fn only_adults_that_stay_carry_eggs() {
        let mut save: serde_json::Value = serde_json::from_str(&tank().save().unwrap()).unwrap();
        save["state"]["animal"]["berried_females_count"] = 3.into();
        save["state"]["animal"]["egg_cohorts"] =
            serde_json::json!([{ "count": 3, "progress_days": 1.0, "eggs": 25 }]);
        let tank = Tank::load(&save.to_string()).unwrap();
        assert_eq!(expected(&tank, &[]).berried_females_count, 3);
        for (fewer, carry) in [(1, 3), (5, 1), (9, 0)] {
            let remove = PlayerAction::RemoveShrimp { count: fewer };
            let seen = expected(&tank, std::slice::from_ref(&remove));
            let mut after = tank.fork();
            after.queue(remove).unwrap();
            after.step_hour().unwrap();
            for view in [&seen, after.snapshot()] {
                assert_eq!(
                    (view.adult_shrimp_count, view.berried_females_count),
                    (10 - fewer, carry)
                );
            }
        }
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
        state.detritus.fine_detritus = Default::default();
        state.detritus.particulate_organics = Default::default();
        assert_eq!(scene_of(&state).murk, 0.0, "clear water has no haze");
        // A bloom at the model's threshold makes the water green and dense.
        state.algae.suspended_biomass_g =
            state.process_params.algae_bloom_threshold_g_per_l * state.water_volume_l();
        let bloom = scene_of(&state);
        assert!(bloom.murk > 0.8, "{}", bloom.murk);
        assert_eq!(bloom.murk_rgb, [92, 150, 58]);

        // Each pane shows its own algae, and says how much covers it, seen or not.
        let area_m2 = |kind| {
            let habitat = find_habitat(&state.habitat_registry, kind).unwrap();
            habitat.colonizable_area_cm2 / 10_000.0
        };
        let areas = HabitatKind::HARD.map(area_m2);
        for (i, [algae, film]) in [[0.0, 0.01], [0.0, 0.1], [3.0, 0.1], [12.0, 0.1], [0.3, 0.0]]
            .into_iter()
            .enumerate()
        {
            for (pools, grams) in [
                (&mut state.algae.periphyton_by_habitat, algae),
                (&mut state.microbe.decomposer_by_habitat, film),
            ] {
                pools.insert(HabitatKind::HARD[i], grams * areas[i]);
            }
        }
        let scene = scene_of(&state);
        for (shown, expected) in scene.algae.iter().zip([0.0, 0.0, 0.5, 1.0, 0.05]) {
            assert!((shown - expected).abs() < 1e-6, "{:?}", scene.algae);
        }
        assert_eq!(scene.glass, ["clean", "thin film", "green", "thick green"]);
        let text = describe(&scene, tank.snapshot());
        for said in [
            "Front pane: clean. Back pane: thin film. Left pane: green.",
            "Glass algae is at 50% of its modeled capacity on the left pane.",
            "Glass algae is at or above its modeled capacity on the right pane.",
            "No shrimp graze on the front pane, which is clean.",
        ] {
            assert!(text.contains(said), "{text}");
        }
    }

    #[test]
    fn the_picture_shows_a_wiped_pane_at_once_and_the_stones_as_they_were() {
        let tank = tank();
        let [before, after] = [vec![], vec![GlassPane::Left]].map(|panes| {
            let care = panes.into_iter().map(|pane| PlayerAction::CleanGlass {
                pane,
                fraction: 1.0,
                part: tank_core::GlassPart::Whole,
            });
            Scene::with_care(&tank, &care.collect::<Vec<_>>(), 0.0)
        });
        assert!(before.algae[2] > 0.02 && after.algae[2] == 0.0);
        assert_eq!((before.given[2].1, after.given[2].1), (0, 1));
        assert!((after.food.hard[2] - 0.01).abs() < 1e-6);
        for i in [0, 1, 3, 4] {
            assert_eq!(
                (before.algae[i], before.food.hard[i]),
                (after.algae[i], after.food.hard[i])
            );
        }
        assert_eq!(
            after.glass,
            ["thin film", "thin film", "clean", "thin film"]
        );
        assert!(
            before.food.hard[4] > 0.1,
            "stones the engine does not count"
        );
        assert!(after.food.bed > before.food.bed, "what came off settles");
    }

    #[test]
    fn food_and_the_film_on_the_water_follow_the_engine() {
        let mut state = tank().state().clone();
        let before = scene_of(&state).food;
        let algae = &mut state.algae.periphyton_by_habitat;
        *algae.get_mut(&HabitatKind::BackGlass).unwrap() += 1.0;
        let after = scene_of(&state).food;
        let area_m2 = find_habitat(&state.habitat_registry, HabitatKind::BackGlass)
            .unwrap()
            .colonizable_area_cm2 as f32
            / 10_000.0;
        assert!((after.hard[1] - before.hard[1] - 1.0 / area_m2).abs() < 1e-5);
        assert_eq!(after.hard[0], before.hard[0]);
        assert_eq!((after.leaves, after.bed), (before.leaves, before.bed));
        state.algae.periphyton_by_habitat.clear();
        state.microbe.decomposer_by_habitat.clear();
        state.detritus.fine_detritus = Default::default();
        state.detritus.particulate_organics = Default::default();
        let none = scene_of(&state).food;
        assert_eq!((none.hard, none.leaves, none.bed), ([0.0; 5], 0.0, 0.0));

        // The film is the engine's, whatever filter and air do in this hour.
        let said = |state: &TankState| {
            let scene = scene_of(state);
            let words = describe(&scene, &TankSnapshot::from_state(state));
            (scene.food.film, words.contains(FILM_SAID))
        };
        assert_eq!(said(&state), (0.0, false));
        state.microbe.surface_film_biomass_g = 0.3 * state.geometry.footprint_area_m2();
        state.hardware.aeration.enabled = true;
        state.hardware.aeration.intensity = 1.0;
        let (film, words) = said(&state);
        assert!((film - 0.3).abs() < 1e-6 && words);
    }

    #[test]
    fn deaths_fade_with_simulated_time() {
        let deaths = [
            Deaths {
                hour: 100,
                shrimp: toll(0, 2),
                hatchlings: toll(5, 0),
            },
            Deaths {
                hour: 140,
                shrimp: toll(9, 0),
                hatchlings: toll(7, 0),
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
        let scene = Scene::from_state(
            tank.state(),
            &view,
            ShrimpDrawing {
                bought: 0,
                cap: MAX_DRAWN_SHRIMP,
            },
            tank.equipment(),
            &deaths,
            7,
            0.0,
        );
        assert_eq!(scene.died, toll(9, 2), "the count is not capped");
        assert_eq!(scene.hatchlings_died, toll(12, 0));
    }

    #[test]
    fn shells_are_drawn_until_nothing_is_left_of_them() {
        let tank = tank();
        let mut state = tank.state().clone();
        let died = [Deaths {
            hour: 0,
            shrimp: toll(3, 0),
            hatchlings: toll(4, 0),
        }];
        let view = tank.snapshot();
        let scene = Scene::from_state(
            &state,
            view,
            ShrimpDrawing {
                bought: 0,
                cap: MAX_DRAWN_SHRIMP,
            },
            tank.equipment(),
            &died,
            7,
            0.0,
        );
        assert_eq!(
            (scene.dead.len(), scene.shells.len()),
            (3, 0),
            "only dead shrimp"
        );

        let adult_g = state.shrimp_params.adult_mass_g;
        let lot = |count, days, share: f64, left| tank_core::Shells {
            count,
            days,
            body_g: share.powi(3) * adult_g,
            shed: tank_core::OrganicMass::default(),
            left,
        };
        state.environment.day = 9;
        state.animal.adult.shells = vec![lot(1, 4, 1.0, 0.5), lot(2, 0, 0.9, 1.0)];
        state.animal.juvenile.shells = vec![lot(5, 0, 0.5, 1.0), lot(7, 0, 0.3, 1.0)];
        let shells = shells(&state);
        let told: Vec<_> = shells.iter().map(|shell| shell.key.as_str()).collect();
        assert_eq!(told[..3], ["adult 9 0", "adult 9 1", "adult 5 0"]);
        assert_eq!(shells.len(), 8, "those of the smallest are not drawn");
        assert!(shells[3..].iter().all(|shell| shell.stage == "juvenile"));
        assert!((shells[0].length - 0.9).abs() < 1e-6 && shells[2].left == 0.5);

        // A day later each still goes by the same name.
        state.environment.day += 1;
        for shells in [
            &mut state.animal.adult.shells,
            &mut state.animal.juvenile.shells,
        ] {
            shells.iter_mut().for_each(|lot| lot.days += 1);
        }
        assert!(super::shells(&state)
            .iter()
            .all(|shell| told.contains(&shell.key.as_str())));

        state.animal.juvenile.shells = vec![lot(400, 0, 0.5, 1.0)];
        let many = super::shells(&state);
        assert_eq!(many.len(), MAX_DRAWN_SHELLS);
        assert_eq!(many[0].stage, "adult", "the longest are seen best");
        let words = describe(&scene_of(&state), &TankSnapshot::from_state(&state));
        assert!(words.contains("12 empty shells"), "{words}");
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
            let hatched = native.step_hour_counted().unwrap().hatched;
            hatches += u32::from(hatched > 0);
            let died = tank
                .deaths()
                .last()
                .filter(|d| d.hour == tank.hour())
                .map_or(0, |d| d.shrimp.all() + d.hatchlings.all());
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
                assert!(loaded.deaths().is_empty());
                loaded.step_hour().unwrap();
                assert!(loaded.deaths().is_empty());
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
        quiet.algae = [0.42; 5];
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at 42% of its modeled capacity."),
            "{text}"
        );
        quiet.algae = [0.999; 5];
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at 99% of its modeled capacity."),
            "{text}"
        );
        quiet.algae = [1.0; 5];
        let text = describe(&quiet, &view);
        assert!(
            text.contains("Glass algae is at or above its modeled capacity."),
            "{text}"
        );
        for (hard, film, shrimp, said) in [
            (0.0, 0.0, 9, "No shrimp graze on the glass, which is clean."),
            (0.5, 0.0, 9, "Shrimp graze algae and biofilm on the glass."),
            (
                0.1,
                0.5,
                9,
                "Shrimp graze the film under the water's surface.",
            ),
            (0.5, 0.5, 0, "No shrimp."),
        ] {
            quiet.glass = [if hard > 0.0 { "thin film" } else { "clean" }; 4];
            (quiet.food.hard, quiet.food.bed, quiet.food.film) = ([hard; 5], 0.3, film);
            view.total_shrimp_count = shrimp;
            let text = describe(&quiet, &view);
            assert!(text.contains(said), "{text}");
            assert_eq!(
                text.matches("graze").count(),
                usize::from(shrimp > 0),
                "{text}"
            );
        }
        quiet.stress = vec![Stress::LowOxygen];
        quiet.dead = vec![Dead { opacity: 1.0 }; MAX_DRAWN_DEAD as usize];
        quiet.died = toll(11, 0);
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
