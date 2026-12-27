//! How plants and algae share the carbon of a step while it runs down.
//!
//! In strong light they take the free CO₂ of the water in minutes, and then live on what the air, the
//! breath of the tank and bicarbonate give back. So growth by the CO₂ at the start of an hour, and an end
//! where nothing is left, would give the hour to whoever takes most at the start.
//!
//! All draw on one number, the dissolved inorganic carbon (DIC): at a given alkalinity it sets free CO₂,
//! bicarbonate and pH. Its rate of change is followed with exponential steps, which are exact for a rate
//! that is linear in DIC and stay stable where growth holds CO₂ near nothing.

use super::chemistry::Buffer;
use crate::types::TankState;

/// The most by which free CO₂ may change in one step, as a share of it and [`SCARCE_MG_C_PER_L`].
const LARGEST_CHANGE: f64 = 0.5;
/// Free CO₂ at which most growth slows down, mg C/L.
const SCARCE_MG_C_PER_L: f64 = 0.1;
/// No step is shorter than this share of the whole.
const SHORTEST: f64 = 1.0 / 64.0;

/// Weight of the carbon that an alkalinity holds as bicarbonate, for that of nitrogen with its charge.
const CARBON_PER_NITROGEN: f64 = 12.0 / crate::MG_N_PER_MEQ_AMMONIA;

/// A producer that draws on the carbon of the water.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Taker {
    /// Carbon that it would take in the step if neither nutrients nor carbon were short, mg C.
    pub full_mg_c: f64,
    /// Share of that which nutrients allow.
    pub nutrients: f64,
    /// Carbon, as CO₂, at which it grows at half its rate, mg C/L.
    pub half_saturation_mg_c_per_l: f64,
    /// What bicarbonate is worth to it beside CO₂, below the pH at which its use tapers off.
    pub bicarbonate: f64,
    /// Nitrogen that it draws from the water with a mg of carbon, mg.
    pub nitrogen: f64,
    /// The most of it that is ammonium.
    pub most_from_tan: f64,
    /// What it takes in the step, mg C. None at the start.
    pub taken_mg_c: f64,
}

impl Taker {
    fn rate(&self, co2: f64, bicarbonate: f64) -> f64 {
        let carbon = co2 + self.bicarbonate * bicarbonate;
        let enough = carbon / (carbon + self.half_saturation_mg_c_per_l);
        self.full_mg_c * self.nutrients.min(enough)
    }
}

/// What else gives or takes carbon during the step.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Background {
    /// Respiration less the growth that only repays it, mg C.
    pub steady_mg_c: f64,
    /// Share of a lack of CO₂ that the air would make up in the step at a constant rate.
    pub k_la: f64,
    /// Free CO₂ in balance with the air, mg C/L.
    pub saturation_mg_c_per_l: f64,
}

/// Set what each producer takes in the step. Returns the carbon that the water gains from the air.
///
/// Growth stops where pH reaches the end of the bicarbonate taper. From there on it takes what comes in.
/// The nitrogen that comes with the carbon moves that end, since ammonium takes alkalinity along and
/// nitrate leaves some.
pub(crate) fn share_carbon(
    state: &TankState,
    takers: &mut [&mut Taker],
    background: Background,
) -> f64 {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return 0.0;
    }
    let mut buffer = Buffer::of(state);
    let end_per_alkalinity = buffer.end_per_alkalinity();
    let steady = background.steady_mg_c / volume_l;
    let from_air = |co2: f64| background.k_la * (background.saturation_mg_c_per_l - co2);
    let mut parts = vec![0.0; takers.len()];
    let mut dic = state.water.dissolved_inorganic_carbon_mg_c_total / volume_l;
    let mut tan = state.water.ammonia_total_mg_n_total / volume_l;
    let mut air = 0.0;
    let mut left = 1.0;
    while left > 0.0 {
        let end = end_per_alkalinity * buffer.alkalinity;
        let change = |dic: f64| {
            let [co2, bicarbonate] = buffer.carbon(dic);
            let rates = takers.iter().map(|taker| taker.rate(co2, bicarbonate));
            let change = steady + from_air(co2) - rates.sum::<f64>() / volume_l;
            (change, co2)
        };
        let (now, co2) = change(dic);
        let (step, mean) = if now <= 0.0 && dic <= end * (1.0 + 1e-6) {
            // Nothing is left but what comes in.
            (left, dic)
        } else {
            let ahead = 1e-4 * dic.max(SCARCE_MG_C_PER_L);
            let (then, co2_then) = change(dic + ahead);
            // Less carbon never speeds up what takes it.
            let slope = ((then - now) / ahead).min(-1e-9);
            let mut allowed = LARGEST_CHANGE * (co2 + SCARCE_MG_C_PER_L) * ahead
                / (co2_then - co2).max(f64::MIN_POSITIVE);
            if now < 0.0 {
                allowed = allowed.min(LARGEST_CHANGE * (dic - end));
            }
            // How far DIC would move until it stands still.
            let whole = (now / slope).abs();
            let step = if whole <= allowed {
                left
            } else {
                ((-allowed / whole).ln_1p() / slope).clamp(SHORTEST.min(left), left)
            };
            let decay = slope * step;
            // The mean of DIC over the step.
            let mean = if decay > -1e-3 {
                dic + 0.5 * step * now
            } else {
                dic + now / slope * (decay.exp_m1() / decay - 1.0)
            };
            (step, mean.max(0.0))
        };
        let [co2, bicarbonate] = buffer.carbon(mean);
        let gained = step * from_air(co2);
        let without = dic + step * steady + gained;
        let [mut wanted, mut charge, mut tan_left] = [0.0, 0.0, tan];
        for (part, taker) in parts.iter_mut().zip(takers.iter()) {
            *part = step * taker.rate(co2, bicarbonate) / volume_l;
            wanted += *part;
            let nitrogen = *part * taker.nitrogen;
            let ammonium = (nitrogen * taker.most_from_tan).min(tan_left);
            tan_left -= ammonium;
            charge += CARBON_PER_NITROGEN * (nitrogen - 2.0 * ammonium);
        }
        // How far growth goes towards the end.
        let approach = (wanted + end_per_alkalinity * charge).max(f64::MIN_POSITIVE);
        let share = ((without - end).max(0.0) / approach).min(1.0);
        for (part, taker) in parts.iter().zip(takers.iter_mut()) {
            taker.taken_mg_c += share * part * volume_l;
        }
        dic = (without - share * wanted).max(0.0);
        buffer.alkalinity = (buffer.alkalinity + share * charge).max(0.0);
        tan += share * (tan_left - tan);
        air += gained;
        left -= step;
    }
    air * volume_l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::{
        algae_growth::{step_hourly_algae, Pace},
        chemistry::{background, solve_carbonate_equilibrium, Headroom},
        plant_growth::{
            bicarbonate_ph_taper, step_hourly_plants, Canopy, BICARBONATE_PH_COMPENSATION,
        },
    };
    use crate::{
        algae_carbon_mg, plant_carbon_mg, total_nitrogen_mg, total_phosphorus_mg, SimSeed,
    };

    /// Plants and algae in a water, with DIC in mg C/L, alkalinity in meq/L and nutrients in mg.
    fn tank(dic: f64, alkalinity: f64, [tan, nitrate, phosphate]: [f64; 3]) -> TankState {
        let mut state = TankState::new(SimSeed(42));
        let volume_l = state.water_volume_l();
        let water = &mut state.water;
        water.dissolved_inorganic_carbon_mg_c_total = dic * volume_l;
        water.alkalinity_meq_total = alkalinity * volume_l;
        water.ammonia_total_mg_n_total = tan;
        water.nitrate_mg_n_total = nitrate;
        water.phosphate_mg_p_total = phosphate;
        for plant in &mut state.plant_guilds {
            plant.biomass_g = 10.0;
        }
        let crowding = state.derived_plant_crowding_index();
        for plant in &mut state.plant_guilds {
            plant.crowding_index = crowding;
        }
        state.algae.set_periphyton_total(1.0);
        state.algae.suspended_biomass_g = 1.0;
        state
    }

    /// Carbon in plants, drifting and attached algae, mg.
    fn grown(state: &TankState) -> [f64; 3] {
        [
            plant_carbon_mg(state.plant_guilds.iter().map(|p| p.biomass_g).sum()),
            algae_carbon_mg(state.algae.suspended_biomass_g),
            algae_carbon_mg(state.algae.periphyton_biomass_g),
        ]
    }

    /// The hour of the engine in `steps`: what each has taken, and the highest pH after a step.
    fn hour(state: &mut TankState, steps: u32, plants_first: bool) -> ([f64; 3], f64) {
        let part = f64::from(steps).recip();
        let before = grown(state);
        let mut highest = 0.0_f64;
        for _ in 0..steps {
            let carbon = |state: &TankState| {
                state.water.dissolved_inorganic_carbon_mg_c_total + grown(state).iter().sum::<f64>()
            };
            let held = carbon(state);
            let mut canopy = Canopy::of(state, part);
            let mut pace = Pace::of(state, part);
            let mut takers = canopy.takers();
            takers.extend(pace.takers());
            let background = background(state, 1.0, part);
            let air = share_carbon(state, &mut takers, background);
            state.water.dissolved_inorganic_carbon_mg_c_total += air + background.steady_mg_c;
            let mut headroom = Headroom::of(state);
            let plants = |state: &mut TankState, headroom: &mut Headroom| {
                step_hourly_plants(state, &canopy, false, headroom, |_, _| {});
            };
            if plants_first {
                plants(state, &mut headroom);
                step_hourly_algae(state, pace, false, &mut headroom);
            } else {
                step_hourly_algae(state, pace, false, &mut headroom);
                plants(state, &mut headroom);
            }
            let lost = held + air + background.steady_mg_c - carbon(state);
            assert!(lost.abs() < 1e-9, "{lost} mg C is lost");
            highest = highest.max(state.water.ph);
        }
        let after = grown(state);
        ([0, 1, 2].map(|i| after[i] - before[i]), highest)
    }

    #[test]
    fn the_carbon_of_a_buffer_is_that_of_the_solver() {
        for (dic, alkalinity) in [(20.0, 0.01), (20.0, 1.2), (20.0, 1.68), (20.0, 1.72)] {
            let state = tank(dic, alkalinity, [0.0; 3]);
            let temperature_c = state.water.temperature_c;
            let solved = solve_carbonate_equilibrium(dic, alkalinity, temperature_c, 1.0);
            let taper = bicarbonate_ph_taper(solved.ph);
            let expected = [solved.co2_aq_mmol_per_l, taper * solved.hco3_mmol_per_l];
            for (carbon, mmol) in Buffer::of(&state).carbon(dic).into_iter().zip(expected) {
                assert!(
                    (carbon - 12.0 * mmol).abs() < 1e-6,
                    "{carbon}, pH {}",
                    solved.ph
                );
            }
        }
    }

    #[test]
    fn an_hour_is_shared_as_in_sixty_steps_whoever_runs_first() {
        // Free CO₂ lasts for minutes. pH stays below the taper, runs into it and starts near its end.
        for (dic, alkalinity) in [(20.0, 1.55), (6.0, 0.47), (20.0, 1.65), (40.0, 3.4)] {
            let mut start = tank(dic, alkalinity, [2.0, 40.0, 20.0]);
            // Nutrients last for the hour.
            for layer in &mut start.substrate_layers {
                layer.nutrient_store_mg_n_total = 100.0;
                layer.nutrient_store_mg_p_total = 100.0;
            }
            let run = |steps, first| hour(&mut start.clone(), steps, first).0;
            let fine = run(60, true);
            for (steps, first) in [(60, false), (1, true), (1, false)] {
                let taken = run(steps, first);
                for (taken, fine) in taken.into_iter().zip(fine) {
                    assert!(
                        (taken / fine - 1.0).abs() < 0.02,
                        "DIC {dic}, {steps} steps, plants first {first}: {taken} or {fine} mg C"
                    );
                }
            }
        }
    }

    #[test]
    fn growth_stops_at_the_end_of_the_taper_and_closes_its_budgets() {
        // Plenty of nitrate or ammonium, then nitrogen and phosphorus that run out within the hour.
        for nutrients in [
            [0.0, 400.0, 200.0],
            [40.0, 0.0, 200.0],
            [0.1, 0.2, 200.0],
            [0.0, 400.0, 0.02],
        ] {
            for (dic, alkalinity) in [(20.0, 1.68), (20.0, 1.2), (6.0, 0.47)] {
                for first in [true, false] {
                    let mut state = tank(dic, alkalinity, nutrients);
                    // So fast that they do run out, and nothing in the bed.
                    let params = &mut state.process_params;
                    params.plant_max_growth_rate_fast_stem_per_day *= 10.0;
                    params.plant_max_growth_rate_root_rosette_per_day *= 10.0;
                    params.algae_max_growth_rate_per_day *= 10.0;
                    params.periphyton_max_growth_rate_per_day *= 10.0;
                    for layer in &mut state.substrate_layers {
                        layer.nutrient_store_mg_n_total = 0.0;
                        layer.nutrient_store_mg_p_total = 0.0;
                    }
                    let totals =
                        |state: &TankState| [total_nitrogen_mg(state), total_phosphorus_mg(state)];
                    let before = totals(&state);
                    let (taken, ph) = hour(&mut state, 1, first);
                    let case = format!("{nutrients:?}, DIC {dic}, plants first {first}: {taken:?}");
                    assert!(taken.iter().sum::<f64>() > 0.0, "{case}");
                    assert!(ph <= BICARBONATE_PH_COMPENSATION + 1e-9, "{case}, pH {ph}");
                    for (before, after) in before.into_iter().zip(totals(&state)) {
                        assert!((after / before - 1.0).abs() < 1e-12, "{case}");
                    }
                }
            }
        }
    }
}
