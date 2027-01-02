//! Readings, their usual ranges and the one-line verdict, as the page shows them.

use serde_json::{json, Value};
use tank_core::{
    systems::{
        chemistry::{co2_sat_mg_c_per_l, tracked_molecular_co2_mg_c},
        shrimp::water_mismatch,
    },
    EventSeverity, HabitatKind, SimEvent, TankSnapshot, TankState,
};

use crate::{
    app::hour_text,
    compare::{Comparison, Metric, Side, LETTERS},
    history::Reading,
    model::{PastHour, Tank},
    scene::{green, Scene, Stress, UNSUITABLE_WATER},
};

/// A scale for one reading and the part of it that suits the shrimp in the tank.
struct Band {
    scale: [f64; 2],
    good: [f64; 2],
    /// At or beyond this the reading needs action even before the model counts stress.
    severe: f64,
}

type BandOf = fn(&TankState, &TankSnapshot) -> Band;

struct Row {
    label: &'static str,
    decimals: usize,
    unit: &'static str,
    /// `None` reads as "Off".
    value: fn(&TankSnapshot) -> Option<f64>,
    note: &'static str,
    band: Option<(BandOf, &'static [Stress])>,
}

const fn row(
    label: &'static str,
    decimals: usize,
    unit: &'static str,
    value: fn(&TankSnapshot) -> Option<f64>,
    note: &'static str,
) -> Row {
    Row {
        label,
        decimals,
        unit,
        value,
        note,
        band: None,
    }
}

impl Row {
    const fn band(mut self, band: BandOf, stress: &'static [Stress]) -> Self {
        self.band = Some((band, stress));
        self
    }
}

const NEVER: f64 = f64::INFINITY;

fn temperature(state: &TankState, _: &TankSnapshot) -> Band {
    let params = &state.shrimp_params;
    Band {
        scale: [14.0, 34.0],
        good: [params.optimal_temp_min_c, params.optimal_temp_max_c],
        severe: NEVER,
    }
}

fn ph(state: &TankState, _: &TankSnapshot) -> Band {
    Band {
        scale: [5.0, 9.0],
        good: state.shrimp_params.wanted_ph_and_kh()[0],
        severe: NEVER,
    }
}

fn kh(state: &TankState, _: &TankSnapshot) -> Band {
    Band {
        scale: [0.0, 12.0],
        good: state.shrimp_params.wanted_ph_and_kh()[1],
        severe: NEVER,
    }
}

fn gh(state: &TankState, _: &TankSnapshot) -> Band {
    let params = &state.shrimp_params;
    Band {
        scale: [0.0, 16.0],
        good: [params.gh_min_d, params.gh_max_d],
        severe: NEVER,
    }
}

/// Up to the TAN that either slows breeding or, at this pH and temperature,
/// frees enough ammonia to stress shrimp.
fn tan(state: &TankState, view: &TankSnapshot) -> Band {
    let params = &state.shrimp_params;
    let breeding = params.tan_repro_threshold_mg_n_per_l;
    // Without any TAN its free share is not known, and nothing stresses.
    let stressing = if view.tan_mg_n_per_l > 0.0 {
        let free_share = view.nh3_mg_n_per_l / view.tan_mg_n_per_l;
        params.nh3_stress_threshold_mg_n_per_l / free_share
    } else {
        f64::INFINITY
    };
    Band {
        scale: [0.0, 2.0 * breeding],
        good: [0.0, breeding.min(stressing)],
        severe: params.tan_repro_full_suppression_mg_n_per_l,
    }
}

fn nh3(state: &TankState, _: &TankSnapshot) -> Band {
    let stressing = state.shrimp_params.nh3_stress_threshold_mg_n_per_l;
    Band {
        scale: [0.0, 3.0 * stressing],
        good: [0.0, stressing],
        severe: NEVER,
    }
}

fn nitrite(state: &TankState, _: &TankSnapshot) -> Band {
    let params = &state.shrimp_params;
    Band {
        scale: [0.0, 2.0 * params.no2_repro_threshold_mg_n_per_l],
        good: [0.0, params.no2_repro_threshold_mg_n_per_l],
        severe: params.no2_repro_full_suppression_mg_n_per_l,
    }
}

fn oxygen(state: &TankState, _: &TankSnapshot) -> Band {
    Band {
        scale: [0.0, 12.0],
        good: [
            state.shrimp_params.condition_do_reference_mg_l,
            f64::INFINITY,
        ],
        severe: NEVER,
    }
}

const TEMPERATURE: Row = row(
    "Temperature",
    1,
    "°C",
    |s| Some(s.water_temp_c),
    "Warm water speeds growth but holds less oxygen.",
)
.band(temperature, &[Stress::Heat, Stress::Cold]);
const PH: Row = row(
    "pH",
    2,
    "",
    |s| Some(s.ph),
    "Rises as plants take up CO₂. A steady value matters more than an exact one.",
)
.band(ph, &[Stress::Water]);
const TAN: Row = row(
    "TAN",
    3,
    "mg N/L",
    |s| Some(s.tan_mg_n_per_l),
    "Total ammonia from food and shrimp. Filter bacteria and plants remove it.",
)
.band(tan, &[Stress::Ammonia]);
const OXYGEN: Row = row(
    "Dissolved oxygen",
    2,
    "mg/L",
    |s| Some(s.do_mg_l),
    "Rises while plants are lit and falls at night.",
)
.band(oxygen, &[Stress::LowOxygen]);

const KH: Row = row(
    "KH (alkalinity)",
    1,
    "°dKH",
    |s| Some(s.kh_d),
    "Keeps pH from dropping.",
)
.band(kh, &[Stress::Water]);
const GH: Row = row(
    "GH (Ca+Mg)",
    1,
    "°dGH",
    |s| Some(s.gh_d),
    "Minerals shrimp need to build a new shell.",
)
.band(gh, &[]);

/// The four readings always in view, with short names.
const VITALS: [(&str, usize, &str, Row); 4] = [
    ("Temp", 1, "°C", TEMPERATURE),
    ("pH", 1, "", PH),
    ("TAN", 2, TAN.unit, TAN),
    ("Oxygen", 1, "mg/L", OXYGEN),
];

const WATER: &[Row] = &[
    TEMPERATURE,
    PH,
    TAN,
    row(
        "Free NH3-N",
        4,
        "mg NH3-N/L",
        |s| Some(s.nh3_mg_n_per_l),
        "The toxic part of TAN. It grows with pH and temperature.",
    )
    .band(nh3, &[Stress::Ammonia]),
    row(
        "Nitrite",
        3,
        "mg N/L",
        |s| Some(s.nitrite_mg_n_per_l),
        "Appears while the filter is still maturing.",
    )
    .band(nitrite, &[Stress::Nitrite]),
    row(
        "Nitrate",
        3,
        "mg N/L",
        |s| Some(s.nitrate_mg_n_per_l),
        "Plant food. Water changes lower it.",
    ),
    OXYGEN,
    KH,
    GH,
    row(
        "Est. TDS (7-ion)",
        0,
        "mg/L",
        |s| Some(s.estimated_tds_7_ion_mg_per_l),
        "",
    ),
    row(
        "Ambient temperature",
        1,
        "°C",
        |s| Some(s.ambient_temp_c),
        "",
    ),
    row("Water volume", 1, "L", |s| Some(s.water_volume_l), ""),
];

const SHRIMP: &[Row] = &[
    row(
        "Total shrimp",
        0,
        "",
        |s| Some(s.total_shrimp_count.into()),
        "",
    ),
    row("Adults", 0, "", |s| Some(s.adult_shrimp_count.into()), ""),
    row("Sub-adults", 0, "", |s| Some(s.sub_adult_count.into()), ""),
    row(
        "Juveniles",
        0,
        "",
        |s| Some(s.juveniles_count.into()),
        "With the hatchlings, which are hardly seen under 5 mm.",
    ),
    row(
        "Berried females",
        0,
        "",
        |s| Some(s.berried_females_count.into()),
        "Females carrying eggs under the tail.",
    ),
    row(
        "Condition index",
        2,
        "",
        |s| Some(s.shrimp_condition_index),
        "1 is well fed and unstressed.",
    ),
    row(
        "Molt stress index",
        2,
        "",
        |s| Some(s.shrimp_molt_stress_index),
        "High values make molts fail.",
    ),
    row(
        "Molts last night",
        0,
        "",
        |s| Some(s.shrimp_molted_last_night.into()),
        "Shrimp that shed their shell. The empty shell is clear and can stay in the tank.",
    ),
];

const PLANTS: &[Row] = &[
    row(
        "Total plant biomass",
        2,
        "g",
        |s| Some(s.total_plant_biomass_g),
        "",
    ),
    row(
        "Stem plants",
        2,
        "g",
        |s| Some(s.fast_stem_biomass_g),
        "The tall groups at the back. They feed from the water.",
    ),
    row(
        "Rosette plants",
        2,
        "g",
        |s| Some(s.root_feeding_rosette_biomass_g),
        "The broad leaves and the lawn. They feed from the soil.",
    ),
    row(
        "Moss",
        2,
        "g",
        |s| Some(s.moss_biomass_g),
        "The cushions on stones and wood. They feed from the water.",
    ),
    row(
        "Suspended algae",
        2,
        "g",
        |s| Some(s.suspended_algae_biomass_g),
        "Tints the water green.",
    ),
    row(
        "Periphyton",
        2,
        "g",
        |s| Some(s.periphyton_biomass_g),
        "The film on glass and stone that shrimp graze.",
    ),
    row(
        "Algae nuisance index",
        2,
        "",
        |s| Some(s.algae_nuisance_index),
        "",
    ),
];

const EQUIPMENT: &[Row] = &[
    row("Photoperiod", 1, "h", |s| Some(s.photoperiod_hours), ""),
    row(
        "Light intensity",
        2,
        "",
        |s| Some(s.light_intensity_index),
        "",
    ),
    row(
        "Heater",
        1,
        "°C",
        |s| s.heater_enabled.then_some(s.heater_setpoint_c),
        "",
    ),
    row(
        "Aeration",
        2,
        "",
        |s| s.aeration_enabled.then_some(s.aeration_intensity),
        "",
    ),
    row(
        "Film on the water",
        2,
        "g/m²",
        |s| Some(s.surface_film_g_per_m2),
        "Microbes and organics gather where the surface is calm. More flow, air or a water change breaks it up.",
    ),
    row(
        "Filter cleanliness",
        2,
        "",
        |s| Some(s.filter_cleanliness_index),
        "Falls as the filter clogs, and the flow with it.",
    ),
];

pub(crate) fn number(value: Option<f64>, decimals: usize) -> String {
    let Some(value) = value else {
        return "Off".into();
    };
    let text = format!("{value:.decimals$}");
    match text.strip_prefix('-') {
        Some(digits) if is_zero(digits) => digits.into(),
        Some(digits) => format!("−{digits}"),
        None => text,
    }
}

fn is_zero(digits: &str) -> bool {
    digits.chars().all(|c| c == '0' || c == '.')
}

/// A signed difference that reads as 0 when it rounds to zero.
fn difference(a: Option<f64>, b: Option<f64>, decimals: usize) -> String {
    let (Some(a), Some(b)) = (a, b) else {
        return "—".into();
    };
    let text = format!("{:+.decimals$}", b - a);
    if is_zero(&text[1..]) {
        "0".into()
    } else {
        text.replace('-', "−")
    }
}

/// How a reading stands: in its usual range, outside it, or stressing shrimp now.
fn grade(value: f64, band: &Band, causes: &[Stress], stress: &[Stress]) -> &'static str {
    let outside = value < band.good[0] || value > band.good[1];
    // pH and KH share one cause, so only the one outside its range is to blame.
    let blamed = |cause: &Stress| stress.contains(cause) && (outside || *cause != Stress::Water);
    if value >= band.severe || causes.iter().any(blamed) {
        "act"
    } else if outside {
        "watch"
    } else {
        "ok"
    }
}

/// One reading of `tank`, graded by what its own shrimp need.
fn cell(row: &Row, tank: &Tank, stress: &[Stress], decimals: usize) -> Value {
    let view = tank.snapshot();
    let value = (row.value)(view);
    let mut cell = json!({ "text": number(value, decimals) });
    if let (Some((band, causes)), Some(value)) = (row.band, value) {
        let band = band(tank.state(), view);
        let [low, high] = band.scale;
        let place = |x: f64| ((x - low) / (high - low)).clamp(0.0, 1.0);
        cell["grade"] = grade(value, &band, causes, stress).into();
        cell["at"] = place(value).into();
        cell["good"] = json!(band.good.map(place));
        let [from, to] = band.good.map(|x| number(Some(x), 1).replace(".0", ""));
        cell["wanted"] = if band.good[0] <= 0.0 {
            format!("up to {to}")
        } else if band.good[1].is_infinite() {
            format!("from {from}")
        } else {
            format!("{from}–{to}")
        }
        .into();
    }
    cell
}

/// The readings of one panel, as rows with a cell per tank.
pub(crate) fn rows_of(panel: &str, tanks: &[(&Tank, &Scene)]) -> Value {
    let rows = match panel {
        "water" => WATER,
        "shrimp" => SHRIMP,
        "plants" => PLANTS,
        "tank" => EQUIPMENT,
        _ => &[],
    };
    rows.iter()
        .map(|row| {
            let mut line = json!({
                "label": row.label,
                "unit": row.unit,
                "note": row.note,
                "cells": tanks
                    .iter()
                    .map(|(tank, scene)| cell(row, tank, &scene.stress, row.decimals))
                    .collect::<Vec<_>>(),
            });
            if let [(a, _), (b, _)] = tanks {
                let [a, b] = [a, b].map(|tank| (row.value)(tank.snapshot()));
                line["difference"] = difference(a, b, row.decimals).into();
            }
            line
        })
        .collect()
}

/// The species in `tank`: its names, what a beginner must know, and what it wants of the water
/// next to what it has.
pub(crate) fn species(tank: &Tank) -> Value {
    let params = &tank.state().shrimp_params;
    let mut notes = Vec::new();
    if params.saltwater_development {
        notes.push(
            "Its young need salt water and will not survive here, so the colony cannot grow.",
        );
    }
    if params.optimal_temp_min_c >= 26.0 {
        notes.push("It needs warm water all year.");
    }
    if params.kh_max_d <= 4.0 {
        notes.push("It needs soft water: plain tap water harms it.");
    }
    // Half of the degrees in which heat takes all condition lead to the condition that kills. Where a source has shrimp
    // live in the heat without eggs, they do up to the temperature at which none is laid.
    let mut deadly_c = params.optimal_temp_max_c + 0.5 * params.temp_condition_high_divisor_c;
    if params.no_hatch_from_c.is_some() {
        deadly_c = deadly_c.min(params.high_temp_repro_penalty_full_c);
    }
    let warm_c = tank.snapshot().water_temp_c;
    if warm_c > deadly_c {
        notes.push("Water this warm kills it.");
    } else if params
        .no_hatch_from_c
        .is_some_and(|from_c| warm_c >= from_c)
    {
        notes.push(if params.high_temp_repro_shoulder.is_some() {
            "It lives in water this warm, but eggs laid in it do not hatch, so the colony cannot last."
        } else {
            "It lives in water this warm, but no eggs hatch in it, so the colony cannot last."
        });
    }
    let wants: Vec<Value> = [TEMPERATURE, PH]
        .iter()
        .chain(WATER.iter().filter(|row| row.label.starts_with(['K', 'G'])))
        .map(|row| {
            let mut cell = cell(row, tank, &[], row.decimals.min(1));
            cell["label"] = row.label.split(" (").next().into();
            cell["unit"] = row.unit.into();
            cell
        })
        .collect();
    json!({
        "id": params.species_id,
        "name": params.species_name,
        "notes": notes,
        "wants": wants,
    })
}

pub(crate) fn vitals(tank: &Tank, scene: &Scene) -> Value {
    VITALS
        .iter()
        .map(|(label, decimals, unit, row)| {
            let mut cell = cell(row, tank, &scene.stress, *decimals);
            cell["label"] = (*label).into();
            cell["unit"] = (*unit).into();
            cell
        })
        .collect()
}

/// Where plants cover less of the bed than this, together with the share that algae have of their
/// capacity on the greenest surface, they do not explain a high pH.
const PLANTED: f32 = 0.05;

/// What to say of a pH that is high only because lit plants and algae take up carbon.
const BY_DAY: &str = "Plants and algae are raising the pH.";
const AFTER_DARK: &str = "Plants and algae raised the pH by day.";
const COMES_BACK: &str = "The pH was in range before the light last came on and needs no action.";
/// For shrimp with a pH limit in a tank whose last night did not run here, as after a load.
const UNKNOWN: [&str; 2] = [
    "The pH is high now.",
    "Plants and algae raise the pH by day. This time tomorrow it will show whether the pH comes back into range.",
];
const HARMLESS: &str = "A high pH is normal under light, harms no shrimp here and needs no action.";
/// For shrimp on which the model gives pH no effect, while the water holds at least the CO₂
/// that room air gives it: in balance with the air, KH alone would hold the pH this high.
const HELD_BY_KH: [&str; 2] = [
    "A high pH is normal here.",
    "KH holds the pH of this water up. These shrimp bear it, and it needs no action.",
];

/// The water readings to check. When pH is the only one, it is high and that is
/// normal for this tank, what to say of it instead. In the last 24 hours, a shrimp
/// with a pH limit must have had water within it in the dark, and none that stresses it.
fn outside(tank: &Tank, scene: &Scene) -> (Vec<&'static str>, Option<[&'static str; 2]>) {
    let (state, view) = (tank.state(), tank.snapshot());
    let outside: Vec<&str> = WATER
        .iter()
        .filter(|row| {
            let value = (row.value)(view);
            row.band.zip(value).is_some_and(|((band, causes), value)| {
                grade(value, &band(state, view), causes, &scene.stress) != "ok"
            })
        })
        .map(|row| row.label)
        .collect();
    // As the readings knew it, and not as a tap has just set it.
    let lamp = tank.equipment();
    let [low, top] = ph(state, view).good;
    let high = outside == [PH.label] && !scene.stress.contains(&Stress::Water) && view.ph > top;
    let plants: f32 = scene.plants.iter().map(|plant| plant.size).sum();
    let algae = HabitatKind::HARD
        .map(|kind| green(state, kind))
        .into_iter()
        .fold(0.0_f32, f32::max);
    let raised = high && lamp.light_on() && plants + algae >= PLANTED;
    let mismatch = |ph, kh_d| water_mismatch(ph, kh_d, &state.shrimp_params);
    let no_limit = mismatch(view.ph, view.kh_d) == 0.0;
    let co2 = tracked_molecular_co2_mg_c(state) / state.water_volume_l();
    if high && no_limit && co2 >= co2_sat_mg_c_per_l(view.water_temp_c) {
        return (Vec::new(), Some(HELD_BY_KH));
    }
    let day = tank.last_day();
    let bearable = |hour: &PastHour| mismatch(hour.ph, hour.kh_d) <= UNSUITABLE_WATER;
    if !raised || !(no_limit || day.iter().all(bearable)) {
        return (outside, None);
    }
    // The night ends where the next hour is lit, or where the lamp came on in the one under way.
    let next = day.iter().skip(1).map(|hour| hour.lit);
    let came_back = day
        .iter()
        .zip(next.chain([lamp.lit_at(scene.clock_s)]))
        .filter(|(hour, lit)| !hour.lit && *lit)
        .last()
        .map(|(hour, _)| (low..=top).contains(&hour.ph));
    match came_back {
        _ if no_limit => {}
        Some(true) => {}
        None if day.len() < 24 => return (Vec::new(), Some(UNKNOWN)),
        _ => return (outside, None),
    }
    let said = [
        if lamp.lit_at(scene.clock_s) {
            BY_DAY
        } else {
            AFTER_DARK
        },
        if no_limit { HARMLESS } else { COMES_BACK },
    ];
    (Vec::new(), Some(said))
}

/// Share of what the front pane can hold from which its algae are worth a word: about half of the
/// grown red cherry shrimp still stand out on a wide screen, and four in ten on a phone.
pub(crate) const HIDING: f32 = 0.3;
/// More than algae lose at midnight, when a day's grazing counts. By the next noon they are back.
const OVERNIGHT: f32 = 0.05;

fn hidden(tank: &Tank, front: f32) -> bool {
    let wiped = front < green(tank.state(), HabitatKind::FrontGlass);
    front >= HIDING || !wiped && front >= HIDING - OVERNIGHT && tank.hid_lately()
}

/// Whether so many died that a keeper must look for the cause: a tenth of the shrimp, more than one old one among few, or
/// a tenth of the hatchlings by something else than their usual lot, two where hardly any are left. These shares are
/// choices.
fn dying(scene: &Scene, living: u32) -> bool {
    let many = |dead: u32, of: u32, least| dead >= least && dead.saturating_mul(10) >= of;
    let (shrimp, hatchlings) = (scene.died, scene.hatchlings_died);
    let least = if shrimp.avoidable() > 0 { 1 } else { 2 };
    let harmed = hatchlings.avoidable();
    let few = if harmed > scene.hatchlings { 2 } else { 3 };
    many(shrimp.all(), living.saturating_sub(scene.hatchlings), least)
        || many(harmed, scene.hatchlings, few)
}

/// The state of the tank in a few words, then what stands out.
pub(crate) fn headline(tank: &Tank, scene: &Scene) -> [String; 2] {
    let view = tank.snapshot();
    // As drawn, with any that were just added.
    let living = scene.shrimp.drawn() + scene.shrimp.hidden;
    let list = |names: Vec<&str>| match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    if !scene.stress.is_empty() {
        let causes = list(scene.stress.iter().map(|stress| stress.label()).collect());
        return if living > 0 {
            ["Needs care now.".into(), format!("Stress from {causes}.")]
        } else {
            [
                "Not safe for shrimp yet.".into(),
                format!("They would suffer from {causes}."),
            ]
        };
    }
    let deaths = scene.deaths_said();
    if dying(scene, living) {
        return ["Shrimp are dying.".into(), deaths.unwrap_or_default()];
    }
    if scene.plants.iter().any(|plant| plant.health < 0.4) {
        return ["Plants are failing.".into(), "Plant health is low.".into()];
    }
    let (outside, high_ph) = outside(tank, scene);
    let harmful_losses = scene.died.avoidable() > 0 || scene.hatchlings_died.avoidable() > 0;
    let visible = living.saturating_sub(scene.hatchlings);
    let usual_losses_stand_out =
        scene.died.usual > 0 && scene.died.usual.saturating_mul(10) >= visible;
    let title = if !outside.is_empty() {
        "Check water readings."
    } else if harmful_losses || usual_losses_stand_out {
        "Recent shrimp deaths."
    } else if let Some([title, _]) = high_ph {
        title
    } else {
        "Water readings in range."
    };
    let algae_hide = hidden(tank, scene.algae[0]);
    let mut detail = Vec::from_iter(if harmful_losses {
        deaths
    } else {
        scene.usual_deaths_said()
    });
    // Only where nothing else is to be said of the tank.
    if outside.is_empty() && high_ph.is_none() && !algae_hide {
        detail.extend(scene.losses_said());
    }
    if living == 0 {
        detail.push("No shrimp in the tank.".into());
    } else if view.berried_females_count > 0 {
        let count = view.berried_females_count;
        detail.push(format!(
            "{count} shrimp {} eggs.",
            if count == 1 { "carries" } else { "carry" }
        ));
    }
    if !outside.is_empty() {
        detail.push(format!("Out of range: {}.", list(outside)));
    }
    if let Some([_, why]) = high_ph {
        detail.push(why.into());
    }
    if algae_hide {
        detail.push("Algae hide the tank. Clean the front with the Glass button.".into());
    }
    [title.into(), detail.join(" ")]
}

pub(crate) fn summary(comparison: &Comparison) -> Value {
    Metric::ALL
        .iter()
        .map(|&metric| {
            let (id, label, unit, decimals) = metric.info();
            let values = comparison
                .sides()
                .each_ref()
                .map(|side| side.metric(metric));
            let text =
                |value: Option<f64>| value.map_or("—".into(), |v| number(Some(v), decimals));
            json!({
                "id": id,
                "label": label,
                "unit": unit,
                "cells": values.map(|value| json!({ "text": text(value) })),
                "difference": difference(values[0], values[1], decimals),
            })
        })
        .collect()
}

/// A single tank's whole log, or both sides' since their comparison started.
/// Newest first; within one hour, A before B and each side in log order.
pub(crate) fn events(tanks: &[(&str, &Tank)], comparison: Option<&Comparison>) -> Vec<Value> {
    let hour = |event: &SimEvent| u64::from(event.day) * 24 + u64::from(event.hour);
    let line = |tag: &str, event: &SimEvent| {
        json!({
            "side": tag,
            "clock": hour_text(hour(event)),
            "severity": match event.severity {
                EventSeverity::Info => "Info",
                EventSeverity::Warning => "Warning",
                EventSeverity::Critical => "Critical",
            },
            "text": event.summary,
        })
    };
    let Some(comparison) = comparison else {
        let log = tanks[0].1.events();
        return log.iter().rev().map(|event| line("", event)).collect();
    };
    let mut tagged: Vec<_> = comparison
        .sides()
        .iter()
        .enumerate()
        .flat_map(|(index, side)| {
            side.events_since(comparison.start_hour())
                .map(move |event| (index, event))
        })
        .collect();
    tagged.sort_by_key(|(_, event)| std::cmp::Reverse(hour(event)));
    tagged
        .into_iter()
        .map(|(index, event)| {
            let name = &comparison.sides()[index].name;
            let letter = LETTERS[index];
            if name == letter {
                line(letter, event)
            } else {
                line(&format!("{letter} · {name}"), event)
            }
        })
        .collect()
}

/// When a side's care ran, in days.
pub(crate) fn markers(side: &Side) -> Vec<f64> {
    let markers = side.markers().iter();
    markers
        .map(|marker| short(marker.hour as f64 / 24.0))
        .collect()
}

type Series = (&'static str, fn(&Reading) -> f64);

/// The charts to choose from: ID, title, unit and lines.
pub(crate) const CHARTS: [(&str, &str, &str, &[Series]); 6] = [
    (
        "shrimp",
        "Shrimp",
        "",
        &[
            ("Total", |r| r.shrimp),
            ("Adults", |r| r.stages[0]),
            ("Young and hatchlings", |r| r.stages[1] + r.stages[2]),
        ],
    ),
    (
        "nitrogen",
        "Nitrogen",
        "mg N/L",
        &[
            ("TAN", |r| r.nitrogen[0]),
            ("Nitrite", |r| r.nitrogen[1]),
            ("Nitrate", |r| r.nitrogen[2]),
        ],
    ),
    ("ph", "pH", "", &[("pH", |r| r.ph)]),
    (
        "temperature",
        "Temperature",
        "°C",
        &[("Temperature", |r| r.temperature)],
    ),
    ("oxygen", "Oxygen", "mg/L", &[("Oxygen", |r| r.do_mg_l)]),
    (
        "growth",
        "Plants and algae",
        "g",
        &[("Plants", |r| r.plants_g), ("Algae", |r| r.algae_g)],
    ),
];

/// One chart's lines for each named tank: days, then a list of values per line.
pub(crate) fn chart(id: &str, tanks: &[(&str, &Tank)]) -> Value {
    let (id, title, unit, series) = CHARTS
        .iter()
        .find(|chart| chart.0 == id)
        .unwrap_or(&CHARTS[0]);
    json!({
        "id": id,
        "title": title,
        "unit": unit,
        "series": series.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "sides": tanks
            .iter()
            .map(|(name, tank)| {
                let points: Vec<&Reading> = tank.history().points().collect();
                json!({
                    "name": name,
                    "days": points.iter().map(|p| short(p.hour as f64 / 24.0)).collect::<Vec<_>>(),
                    "lines": series
                        .iter()
                        .map(|(_, value)| points.iter().map(|p| short(value(p))).collect::<Vec<_>>())
                        .collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    })
}

/// Enough digits to draw with, few enough to send every frame.
fn short(value: f64) -> f64 {
    (value * 1e4).round() / 1e4
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{GlassPane, PlayerAction, SimSeed};
    use tank_scenarios::StartupSubstratePreset;

    fn tank(scenario: &str) -> Tank {
        let options = tank_scenarios::startup_defaults_for_scenario(scenario).unwrap();
        Tank::start(scenario, SimSeed(7), options).unwrap()
    }

    /// The same tank with algae on this share of the front pane.
    fn with_front(tank: &Tank, share: f32) -> Tank {
        let mut save: Value = serde_json::from_str(&tank.save().unwrap()).unwrap();
        let algae = &mut save["state"]["algae"];
        let old = algae["periphyton_by_habitat"]["FrontGlass"]
            .as_f64()
            .unwrap();
        let new = old * f64::from(share / green(tank.state(), HabitatKind::FrontGlass));
        algae["periphyton_by_habitat"]["FrontGlass"] = new.into();
        algae["periphyton_biomass_g"] =
            (algae["periphyton_biomass_g"].as_f64().unwrap() + new - old).into();
        Tank::load(&save.to_string()).unwrap()
    }

    #[test]
    fn numbers_and_differences_never_show_a_negative_zero() {
        assert_eq!(number(Some(-0.004), 2), "0.00");
        assert_eq!(number(Some(-1.25), 1), "−1.2");
        assert_eq!(number(None, 1), "Off");
        assert_eq!(difference(Some(1.0), Some(1.004), 2), "0");
        assert_eq!(difference(Some(2.0), Some(1.5), 1), "−0.5");
        assert_eq!(difference(None, Some(1.5), 1), "—");
    }

    #[test]
    fn a_reading_acts_only_when_the_model_counts_stress_or_it_is_severe() {
        let tank = tank("medium_planted");
        let (state, mut view) = (tank.state(), tank.snapshot().clone());
        // A tenth of the ammonia is free, so TAN stresses shrimp at 0.2 mg N/L.
        (view.tan_mg_n_per_l, view.nh3_mg_n_per_l) = (0.1, 0.01);
        let band = tan(state, &view);
        assert!((band.good[1] - 0.2).abs() < 1e-9);
        let causes = [Stress::Ammonia];
        assert_eq!(grade(0.1, &band, &causes, &[]), "ok");
        assert_eq!(grade(0.25, &band, &causes, &[]), "watch");
        assert_eq!(grade(0.25, &band, &causes, &[Stress::Ammonia]), "act");
        assert_eq!(grade(0.1, &band, &causes, &[Stress::Heat]), "ok");
        assert_eq!(grade(3.0, &band, &causes, &[]), "act");
        // Water stress marks only the reading outside its range.
        let water = [Stress::Water];
        let band = Band {
            good: [3.0, 5.0],
            scale: [0.0, 12.0],
            severe: NEVER,
        };
        assert_eq!(grade(8.0, &band, &water, &water), "act");
        assert_eq!(grade(4.0, &band, &water, &water), "ok");
        // Without ammonia nothing is free, and the breeding limit stands.
        (view.tan_mg_n_per_l, view.nh3_mg_n_per_l) = (0.0, 0.0);
        assert_eq!(tan(state, &view).good[1], 1.0);
    }

    #[test]
    fn a_front_pane_that_hides_the_shrimp_asks_for_the_glass_button_until_it_is_wiped() {
        let told = |tank: &Tank, care: &[PlayerAction]| {
            let scene = Scene::with_care(tank, care, tank.hour() as f64 * 3600.0);
            headline(tank, &scene)[1].contains("with the Glass button.")
        };
        let wipe = |pane| PlayerAction::CleanGlass {
            pane,
            fraction: 0.1,
            part: tank_core::GlassPart::Whole,
        };
        let mut tank = with_front(&tank("medium_planted"), 0.31);
        assert!(told(&tank, &[]));
        assert!(!told(&with_front(&tank, 0.29), &[]));
        // A wipe that takes the pane just under the mark ends it at once, and for good.
        tank.step_hour().unwrap();
        assert!(told(&tank, &[wipe(GlassPane::Back)]));
        assert!(!told(&tank, &[wipe(GlassPane::Front)]));
        let mut wiped = tank.fork();
        wiped.queue(wipe(GlassPane::Front)).unwrap();
        wiped.step_hour().unwrap();
        assert!(!told(&wiped, &[]));
        // When the grazing of midnight does that, it asks on, also in a tank that was just loaded.
        while tank.hour() % 24 != 23 {
            tank.step_hour().unwrap();
        }
        let mut loaded = with_front(&tank, 0.301);
        for tank in [&mut tank, &mut loaded] {
            let under = (0..240).any(|_| {
                tank.step_hour().unwrap();
                green(tank.state(), HabitatKind::FrontGlass) < HIDING
            });
            assert!(under && told(tank, &[]));
        }
        assert_eq!(
            loaded.last_day().len(),
            1,
            "no hours made up before the load"
        );
    }

    #[test]
    fn the_headline_puts_stress_first() {
        let tank = tank("medium_planted");
        let mut scene = Scene::new(&tank);
        assert_eq!(headline(&tank, &scene)[0], "Water readings in range.");
        scene.died.usual = 2;
        assert_eq!(headline(&tank, &scene)[0], "Shrimp are dying.");
        let mut options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
        options.initial_adult_shrimp_count = Some(30);
        let colony = Tank::start("medium_planted", SimSeed(7), options).unwrap();
        let few = std::mem::replace(&mut scene.shrimp, Scene::new(&colony).shrimp);
        assert_eq!(
            headline(&colony, &scene),
            [
                "Water readings in range.".to_owned(),
                "2 shrimp died lately of age or chance.".into()
            ]
        );
        (scene.died.usual, scene.died.hunger) = (1, 1);
        let [title, detail] = headline(&colony, &scene);
        assert_eq!(title, "Recent shrimp deaths.");
        assert_eq!(
            detail,
            "2 shrimp died in the last two days, some of hunger."
        );
        scene.shrimp = few;
        scene.stress = vec![Stress::Ammonia, Stress::LowOxygen];
        assert_eq!(
            headline(&tank, &scene),
            [
                "Needs care now.".to_owned(),
                "Stress from free ammonia and low oxygen.".into()
            ]
        );
    }

    #[test]
    fn hatchlings_ring_the_alarm_only_when_something_harms_them() {
        let tank = tank("medium_planted");
        let mut scene = Scene::new(&tank);
        // Ten grown ones and forty hatchlings.
        (scene.shrimp.hidden, scene.hatchlings) = (40, 40);
        let mut said = |died: [u32; 2], hatchlings: [u32; 3]| {
            [scene.died.usual, scene.died.hunger] = died;
            let [usual, hunger, harm] = hatchlings;
            scene.hatchlings_died = tank_core::Toll {
                usual,
                hunger,
                harm,
            };
            headline(&tank, &scene).join(" ")
        };
        for (died, hatchlings, expected) in [
            ([0, 0], [34, 0, 0], "Water readings in range. 34 hatchlings were lost in the last two days, which is usual."),
            ([1, 0], [1, 0, 0], "Recent shrimp deaths. 1 shrimp died lately of age or chance. 1 hatchling was lost too, which is usual."),
            ([0, 1], [34, 0, 0], "Shrimp are dying. 1 shrimp died in the last two days, of hunger."),
            ([2, 0], [34, 0, 0], "Shrimp are dying. 2 shrimp died in the last two days."),
            ([0, 0], [34, 3, 0], "Recent shrimp deaths. 37 hatchlings died in the last two days, some of hunger."),
            ([1, 0], [30, 4, 0], "Shrimp are dying. 1 shrimp and 34 hatchlings died in the last two days, some of hunger."),
            ([0, 0], [0, 0, 4], "Shrimp are dying. 4 hatchlings died in the last two days."),
        ] {
            assert_eq!(said(died, hatchlings), expected);
        }
        // Two of the last three hatchlings.
        scene.hatchlings = 1;
        scene.hatchlings_died.harm = 2;
        assert_eq!(headline(&tank, &scene)[0], "Shrimp are dying.");
    }

    #[test]
    fn what_is_said_of_a_ph_names_it_under_any_title() {
        for why in [HARMLESS, COMES_BACK, UNKNOWN[1], HELD_BY_KH[1]] {
            assert!(why.contains("pH") && !why.contains("No action"), "{why}");
        }
    }

    #[test]
    fn a_planted_tank_is_not_asked_to_mend_its_midday_ph() {
        let mut tank = tank("medium_planted");
        while tank.snapshot().ph < 8.7 {
            tank.step_hour().unwrap();
        }
        let mut scene = Scene::new(&tank);
        let [title, detail] = headline(&tank, &scene);
        assert_eq!(title, BY_DAY);
        assert!(detail.contains("needs no action."), "{detail}");
        scene.plants.clear();
        assert_eq!(headline(&tank, &scene)[0], "Check water readings.");
        // A tap on the glass or the lamp changes the picture at once, and this line with the readings.
        let mossy = with_front(&tank, 0.1);
        let wipe = PlayerAction::CleanGlass {
            pane: GlassPane::Front,
            fraction: 1.0,
            part: tank_core::GlassPart::Whole,
        };
        scene = Scene::with_care(&mossy, &[wipe], scene.clock_s);
        scene.plants.clear();
        assert_eq!(scene.algae[0], 0.0);
        assert_eq!(headline(&mossy, &scene)[0], BY_DAY);
        let off = PlayerAction::ChangePhotoperiod { hours: 0.0 };
        scene = Scene::with_care(&tank, std::slice::from_ref(&off), scene.clock_s);
        assert!(!scene.lights_on);
        assert_eq!(headline(&tank, &scene)[0], BY_DAY);
        tank.queue(off).unwrap();
        tank.step_hour().unwrap();
        assert_eq!(
            headline(&tank, &Scene::new(&tank))[0],
            "Check water readings."
        );
    }

    /// Every headline of the first four days, with whether the lamp was on.
    fn four_days(scenario: &str, water: &str, species: &str) -> Vec<(bool, [String; 2])> {
        let mut options = tank_scenarios::startup_defaults_for_scenario(scenario).unwrap();
        options.shrimp_profile_id = Some(species.into());
        options.source_water_profile_id = Some(water.into());
        let mut tank = Tank::start(scenario, SimSeed(42), options).unwrap();
        (0..96)
            .map(|_| {
                tank.step_hour().unwrap();
                let scene = Scene::new(&tank);
                (scene.lights_on, headline(&tank, &scene))
            })
            .collect()
    }

    #[test]
    fn plants_do_not_excuse_a_ph_that_never_comes_back() {
        // KH 2.5 water holds pH near 7.7 all night, above the 7.5 that this shrimp bears, once the new water has lost the
        // CO₂ that it came with.
        let days = four_days("medium_planted", "soft_acidic", "caridina_cantonensis");
        let excused: Vec<_> = (0..days.len())
            .filter(|hour| days[*hour].1[1].contains("needs no action."))
            .collect();
        assert_eq!(
            excused,
            [7, 8],
            "only the first morning came after a night in range"
        );
    }

    #[test]
    fn an_hour_with_some_light_is_not_dark() {
        let mut tank = tank("medium_planted");
        // The lamp comes on at 06:45.
        let hours = 10.5;
        tank.queue(PlayerAction::ChangePhotoperiod { hours })
            .unwrap();
        for _ in 0..24 {
            tank.step_hour().unwrap();
        }
        let lit: Vec<bool> = tank.last_day().iter().map(|hour| hour.lit).collect();
        assert_eq!(
            lit,
            (0..24).map(|h| (6..18).contains(&h)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_ph_line_does_not_speak_of_day_at_night() {
        for species in ["neocaridina_davidi", "caridina_cf_babaulti"] {
            let day = &four_days("medium_planted", "moderate", species)[72..];
            let said = |lit, title: &str| {
                day.iter()
                    .any(|(on, [said, _])| *on == lit && said == title)
            };
            assert!(said(true, BY_DAY), "{species}");
            assert!(!said(false, BY_DAY), "{species}");
            assert!(!said(false, "Check water readings."), "{species}");
        }
    }

    #[test]
    fn a_loaded_tank_does_not_claim_to_know_the_last_night() {
        let mut options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
        options.shrimp_profile_id = Some("caridina_cf_babaulti".into());
        // The CO₂ of a soil brings the pH back within an hour of dark.
        options.substrate_preset = Some(StartupSubstratePreset::InertGravel);
        let mut tank = Tank::open("medium_planted", SimSeed(42), options).unwrap();
        let said = |tank: &Tank| headline(tank, &Scene::new(tank));
        // A new tank has had its night.
        for day in [0, 4] {
            while tank.hour() < day * 24 + 12 {
                tank.step_hour().unwrap();
            }
            assert_eq!(said(&tank)[0], BY_DAY, "day {day}");
        }
        let mut loaded = Tank::load(&tank.save().unwrap()).unwrap();
        let [title, detail] = said(&loaded);
        assert_eq!(title, UNKNOWN[0]);
        assert!(detail.ends_with(UNKNOWN[1]), "{detail}");
        for _ in 0..24 {
            loaded.step_hour().unwrap();
        }
        assert_eq!(said(&loaded)[0], BY_DAY);
        // After two hours of dark the pH is still high when the light comes on at 01:00.
        // Without any dark it takes the full day to tell.
        for (hours, known) in [(22.0, 13), (24.0, 24)] {
            let action = PlayerAction::ChangePhotoperiod { hours };
            loaded.queue(action).unwrap();
            for _ in 0..48 {
                loaded.step_hour().unwrap();
            }
            loaded = Tank::load(&loaded.save().unwrap()).unwrap();
            for hour in 0..=24 {
                let expected = [UNKNOWN[0], "Check water readings."][usize::from(hour >= known)];
                assert_eq!(said(&loaded)[0], expected, "{hours} h, after {hour} hours");
                if hour < 24 {
                    loaded.step_hour().unwrap();
                }
            }
        }
    }

    #[test]
    fn a_new_tank_opens_without_a_needless_water_warning() {
        let opened = |scenario: &str, species: Option<&str>| {
            let mut options = tank_scenarios::startup_defaults_for_scenario(scenario).unwrap();
            if species.is_some() {
                options.shrimp_profile_id = species.map(Into::into);
            }
            let tank = Tank::open(scenario, SimSeed(42), options).unwrap();
            headline(&tank, &Scene::new(&tank))
        };
        let [title, _] = opened("medium_planted", None);
        assert_eq!(title, "Water readings in range.");
        // After its first day the KH holds the pH up through the night.
        let mut held = tank("medium_planted");
        for _ in 0..30 {
            held.step_hour().unwrap();
        }
        assert_eq!(headline(&held, &Scene::new(&held))[0], HELD_BY_KH[0]);
        // Soft water and a hot room are worth a warning.
        for (scenario, reading) in [("nano_cycle", "GH"), ("warm_room", "Temperature")] {
            let [title, detail] = opened(scenario, None);
            assert_eq!(title, "Check water readings.");
            assert!(detail.contains(reading), "{detail}");
        }
        for id in tank_data::shrimp_ids() {
            let home = tank_scenarios::startup_tank_for_shrimp(id)
                .unwrap()
                .unwrap();
            let said = opened(home, Some(id));
            let calm = [HELD_BY_KH[0], "Water readings in range."];
            assert!(calm.contains(&said[0].as_str()), "{id} in {home}: {said:?}");
        }
    }

    #[test]
    fn a_keeper_reads_what_warm_water_does_to_cherry_shrimp() {
        for (temp_c, expected) in [
            (31.0, None),
            (32.0, Some("do not hatch")),
            (33.5, Some("kills")),
        ] {
            let options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
            let mut tank = Tank::open("medium_planted", SimSeed(42), options).unwrap();
            for action in [
                PlayerAction::ChangeAmbientTemperature { target_c: temp_c },
                PlayerAction::ChangeHeaterSetpoint { setpoint_c: temp_c },
            ] {
                tank.queue(action).unwrap();
            }
            for _ in 0..96 {
                tank.step_hour().unwrap();
            }
            let notes = species(&tank)["notes"].to_string();
            match expected {
                Some(text) => assert!(notes.contains(text), "{temp_c} °C: {notes}"),
                None => assert_eq!(notes, "[]", "{temp_c} °C"),
            }
        }
    }

    #[test]
    fn every_shrimp_spends_a_month_in_its_tank_without_a_water_warning() {
        let rows = [TEMPERATURE, PH, KH, GH];
        let warned = |id: &&&str| {
            let home = tank_scenarios::startup_tank_for_shrimp(id)
                .unwrap()
                .unwrap();
            let mut options = tank_scenarios::startup_defaults_for_scenario(home).unwrap();
            options.shrimp_profile_id = Some((**id).into());
            let mut tank = Tank::start(home, SimSeed(42), options).unwrap();
            let water = tank.opening_source().to_owned();
            let mut range = [[f64::MAX, f64::MIN]; 4];
            let mut warnings = Vec::new();
            for hour in 0..30 * 24 {
                if hour % 24 == 0 {
                    tank.queue(PlayerAction::Feed { grams: 0.02 }).unwrap();
                }
                if hour % (7 * 24) == 6 * 24 {
                    let change = PlayerAction::WaterChangePercent {
                        percent: 25.0,
                        source_profile_id: water.clone(),
                    };
                    tank.queue(change).unwrap();
                }
                tank.step_hour().unwrap();
                let scene = Scene::new(&tank);
                let (outside, _) = outside(&tank, &scene);
                warnings.extend(outside.iter().map(|label| (*label, hour)));
                warnings.extend(scene.stress.iter().map(|stress| (stress.label(), hour)));
                for (i, row) in rows.iter().enumerate() {
                    let value = (row.value)(tank.snapshot()).unwrap();
                    range[i] = [range[i][0].min(value), range[i][1].max(value)];
                }
            }
            println!("{id} | {home} | {range:.2?} | {warnings:?}");
            !warnings.is_empty()
        };
        let warned: Vec<_> = tank_data::shrimp_ids().iter().filter(warned).collect();
        assert!(warned.is_empty(), "{warned:?}");
    }
}
