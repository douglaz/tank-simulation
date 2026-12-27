//! How plants and algae share the carbon of a step while it runs down.
//!
//! In strong light they take the free CO₂ of the water in minutes, and then live on what the air, the
//! breath of the tank and bicarbonate give back. So growth by the CO₂ at the start of an hour, and an end
//! where nothing is left, would give the hour to whoever takes most at the start.
//!
//! All draw on one number, the dissolved inorganic carbon (DIC): at a given alkalinity it sets free CO₂,
//! bicarbonate and pH. It is followed in steps that are exact for a rate linear in DIC. Each solves for its
//! own mean, so it holds where growth keeps CO₂ near nothing and never carries gas past its balance with the air.

use super::chemistry::{Buffer, Headroom};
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
    pub respired_mg_c: f64,
    /// Fixed photosynthesis, which only repays respiration, as long as there is carbon for it.
    pub fixed_mg_c: f64,
    /// Share of a lack of CO₂ that the air would make up in the step at a constant rate.
    pub k_la: f64,
    /// Free CO₂ in balance with the air, mg C/L.
    pub saturation_mg_c_per_l: f64,
}

/// What a step does to the water beside growth, and what it leaves to growth.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Plan {
    pub from_air_mg_c: f64,
    /// The part of the fixed photosynthesis that there was carbon for.
    pub fixed_mg_c: f64,
    pub headroom: Headroom,
}

/// The mean DIC of a `step` in which it changes at `change`, which falls as DIC rises. It starts at `dic` with
/// the change `now` and its `slope`.
///
/// The step moves DIC by its length times the change at the mean. The mean lies on that way where it would
/// for a change linear in DIC: in the middle of a short step, near the end of a long one.
fn mean_dic(dic: f64, now: f64, slope: f64, step: f64, change: impl Fn(f64) -> f64) -> f64 {
    let decay = -slope * step;
    let way = if decay < 1e-3 {
        0.5
    } else {
        -(-decay).exp_m1().recip() - decay.recip()
    };
    let beyond = |mean: f64| mean - dic - way * step * change(mean);
    let [mut low, mut high] = if now < 0.0 {
        [0.0, dic]
    } else {
        [dic, dic + way * step * now]
    };
    let mut mean = dic + way * step * now / (1.0 + way * decay);
    let [mut last, mut last_gap] = [dic, -way * step * now];
    // Halving alone would end in this many.
    for _ in 0..60 {
        if !(low..=high).contains(&mean) {
            mean = 0.5 * (low + high);
        }
        let gap = beyond(mean);
        if gap.abs() < 1e-5 + 1e-9 * dic {
            return mean;
        }
        if gap > 0.0 {
            high = mean;
        } else {
            low = mean;
        }
        let next = mean - gap * (mean - last) / (gap - last_gap);
        [last, last_gap] = [mean, gap];
        mean = next;
    }
    0.5 * (low + high)
}

/// Set what each producer takes in the step, and return the rest of the plan.
///
/// Growth stops where pH reaches the end of the bicarbonate taper. From there on it takes what comes in.
/// The nitrogen that comes with the carbon moves that end, since ammonium takes alkalinity along and
/// nitrate leaves some.
pub(crate) fn share_carbon(
    state: &TankState,
    takers: &mut [&mut Taker],
    background: Background,
) -> Plan {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return Plan::default();
    }
    let mut buffer = Buffer::of(state);
    let end_per_alkalinity = buffer.end_per_alkalinity();
    let steady = (background.respired_mg_c - background.fixed_mg_c) / volume_l;
    let from_air = |co2: f64| background.k_la * (background.saturation_mg_c_per_l - co2);
    let mut parts = vec![0.0; takers.len()];
    let mut dic = state.water.dissolved_inorganic_carbon_mg_c_total / volume_l;
    let mut tan = state.water.ammonia_total_mg_n_total / volume_l;
    let [mut air, mut unfixed, mut grown] = [0.0; 3];
    let mut left = 1.0;
    while left > 0.0 {
        let end = end_per_alkalinity * buffer.alkalinity;
        let above_end = dic > end * (1.0 + 1e-6);
        let growth = |[co2, bicarbonate]: [f64; 2]| {
            let rates = takers.iter().map(|taker| taker.rate(co2, bicarbonate));
            rates.sum::<f64>() / volume_l
        };
        // How fast all of these together change a given DIC, and its free CO₂.
        let change = |dic: f64| {
            let carbon = buffer.carbon(dic);
            let grown = if above_end { growth(carbon) } else { 0.0 };
            (steady + from_air(carbon[0]) - grown, carbon[0])
        };
        let (now, co2) = change(dic);
        let at_end = !above_end && dic >= end * (1.0 - 1e-6);
        let (step, mean) = if at_end && (0.0..=growth(buffer.carbon(dic))).contains(&now) {
            // Growth takes what comes in.
            (left, dic)
        } else {
            let ahead = 1e-4 * dic.max(SCARCE_MG_C_PER_L);
            let (then, co2_then) = change(dic + ahead);
            // Less carbon never speeds up what takes it.
            let slope = ((then - now) / ahead).min(-1e-9);
            let most = LARGEST_CHANGE * (co2 + SCARCE_MG_C_PER_L);
            let mut allowed = most * ahead / (co2_then - co2).max(f64::MIN_POSITIVE);
            if above_end && now < 0.0 {
                allowed = allowed.min(LARGEST_CHANGE * (dic - end));
            } else if !above_end && now > 0.0 {
                // Growth sets in at the end.
                allowed = allowed.min((end - dic).max(0.0));
            }
            // How far DIC would move until it stands still.
            let whole = (now / slope).abs();
            let mut step = if whole <= allowed {
                left
            } else {
                ((-allowed / whole).ln_1p() / slope).clamp(SHORTEST.min(left), left)
            };
            loop {
                let mean = mean_dic(dic, now, slope, step, |dic| change(dic).0);
                let moved = (change((dic + step * change(mean).0).max(0.0)).1 - co2).abs();
                // CO₂ answers more to DIC the more of it there is, so a rise may go further than its start tells.
                if moved <= 1.5 * most || step <= SHORTEST {
                    break (step, mean);
                }
                step = (step * (most / moved).max(0.1)).max(SHORTEST);
            }
        };
        let [co2, bicarbonate] = buffer.carbon(mean);
        let gained = step * from_air(co2);
        let without = dic + step * steady + gained;
        // Ammonium goes in only with alkalinity.
        let usable_tan = tan.min(buffer.alkalinity / CARBON_PER_NITROGEN);
        let [mut wanted, mut nitrogen, mut ammonium] = [0.0; 3];
        for (part, taker) in parts.iter_mut().zip(takers.iter()) {
            *part = step * taker.rate(co2, bicarbonate) / volume_l;
            wanted += *part;
            nitrogen += *part * taker.nitrogen;
            ammonium += *part * taker.nitrogen * taker.most_from_tan;
        }
        // Growth goes towards the end by its carbon and the charge of its nitrogen, as if all of that were nitrate,
        // less what ammonium takes back. A part of the growth takes the same part of the ammonium that it
        // wants, until none is left.
        let per_nitrogen = end_per_alkalinity * CARBON_PER_NITROGEN;
        let as_nitrate = wanted + per_nitrogen * nitrogen;
        let room = (without - end).max(0.0);
        let mut share = room / (as_nitrate - 2.0 * per_nitrogen * ammonium).max(f64::MIN_POSITIVE);
        if share * ammonium > usable_tan {
            share = (room + 2.0 * per_nitrogen * usable_tan) / as_nitrate;
        }
        let share = share.min(1.0);
        let from_tan = (share * ammonium).min(usable_tan);
        let charge = CARBON_PER_NITROGEN * (share * nitrogen - 2.0 * from_tan);
        for (part, taker) in parts.iter().zip(takers.iter_mut()) {
            taker.taken_mg_c += share * part * volume_l;
        }
        dic = (without - share * wanted).max(0.0);
        buffer.alkalinity = (buffer.alkalinity + charge).max(0.0);
        tan -= from_tan;
        air += gained;
        unfixed += (-without).max(0.0);
        grown += share * wanted + end_per_alkalinity * charge;
        left -= step;
    }
    // The fixed photosynthesis may run on past the end, which takes nothing from what grew before.
    let ahead = (dic - end_per_alkalinity * buffer.alkalinity).max(0.0);
    Plan {
        from_air_mg_c: air * volume_l,
        fixed_mg_c: (background.fixed_mg_c - unfixed * volume_l).max(0.0),
        headroom: buffer.headroom((grown + ahead) * volume_l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::{
        algae_growth::{step_hourly_algae, Pace},
        chemistry::{apply_hourly_chemistry, background, solve_carbonate_equilibrium, Headroom},
        plant_growth::{
            bicarbonate_ph_taper, step_hourly_plants, Canopy, BICARBONATE_PH_COMPENSATION,
        },
    };
    use crate::{
        algae_carbon_mg, plant_carbon_mg, total_nitrogen_mg, total_phosphorus_mg, PlantGuild,
        SimSeed,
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
        // Those of the bed last for the hour.
        for layer in &mut state.substrate_layers {
            layer.nutrient_store_mg_n_total = 100.0;
            layer.nutrient_store_mg_p_total = 100.0;
        }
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

    /// Carbon in stems, rosettes, drifting and attached algae, mg.
    fn grown(state: &TankState) -> [f64; 4] {
        let plants = |guild| {
            let of_guild = state.plant_guilds.iter().filter(|p| p.guild == guild);
            plant_carbon_mg(of_guild.map(|p| p.biomass_g).sum())
        };
        [
            plants(PlantGuild::FastStem),
            plants(PlantGuild::RootFeedingRosette),
            algae_carbon_mg(state.algae.suspended_biomass_g),
            algae_carbon_mg(state.algae.periphyton_biomass_g),
        ]
    }

    /// The hour of the engine in `steps`: what each has taken, and the highest pH after a step.
    fn hour(state: &mut TankState, steps: u32, plants_first: bool) -> ([f64; 4], f64) {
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
            if !plants_first {
                takers.reverse();
            }
            let background = background(state, 1.0, part);
            let plan = share_carbon(state, &mut takers, background);
            let given = plan.from_air_mg_c + background.respired_mg_c - plan.fixed_mg_c;
            state.water.dissolved_inorganic_carbon_mg_c_total += given;
            let mut headroom = plan.headroom;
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
            let lost = held + given - carbon(state);
            assert!(lost.abs() < 1e-9, "{lost} mg C is lost");
            highest = highest.max(state.water.ph);
        }
        let after = grown(state);
        ([0, 1, 2, 3].map(|i| after[i] - before[i]), highest)
    }

    #[test]
    fn the_carbon_of_a_buffer_is_that_of_the_solver() {
        // The last one is near its balance with the air.
        let waters = [(20.0, 0.01), (20.0, 1.2), (20.0, 1.68), (20.0, 1.72)];
        for (dic, alkalinity) in waters.into_iter().chain([(0.25, 0.0)]) {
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
            let start = tank(dic, alkalinity, [2.0, 40.0, 20.0]);
            let mut turned = start.clone();
            turned.plant_guilds.reverse();
            let fine = hour(&mut start.clone(), 60, true).0;
            for (steps, plants_first, tank) in [
                (60, false, &start),
                (1, true, &start),
                (1, false, &start),
                (1, true, &turned),
                (1, false, &turned),
            ] {
                let taken = hour(&mut tank.clone(), steps, plants_first).0;
                for (taken, fine) in taken.into_iter().zip(fine) {
                    assert!(
                        (taken / fine - 1.0).abs() < 0.02,
                        "DIC {dic}, {steps} steps, plants first {plants_first}: {taken} or {fine} mg C"
                    );
                }
            }
        }
    }

    /// Under a strong air pump, where CO₂ hardly answers to DIC at first and then steeply, and where next to
    /// no carbon is dissolved.
    #[test]
    fn a_whole_hour_ends_where_many_short_ones_do() {
        for (dic, alkalinity, k_la, full) in [
            (1.45, 0.127, 4.5, 0.0),
            (4.4, 0.385, 4.5, 0.0),
            (5.6, 0.487, 2.9, 0.1),
            (0.83, 0.073, 50.0, 0.1),
            (0.04, 0.011, 2.2, 2.0),
            (0.92, 0.052, 1.1, 150.0),
        ] {
            let run = |steps: u32| {
                let part = f64::from(steps).recip();
                let mut state = tank(dic, alkalinity, [0.0; 3]);
                let volume_l = state.water_volume_l();
                let [mut air, mut grown] = [0.0; 2];
                for _ in 0..steps {
                    let mut taker = Taker {
                        full_mg_c: part * full * volume_l,
                        nutrients: 1.0,
                        half_saturation_mg_c_per_l: 0.2,
                        bicarbonate: 0.25,
                        ..Taker::default()
                    };
                    let background = Background {
                        k_la: part * k_la,
                        saturation_mg_c_per_l: 0.275,
                        ..Background::default()
                    };
                    let gained = share_carbon(&state, &mut [&mut taker], background).from_air_mg_c;
                    state.water.dissolved_inorganic_carbon_mg_c_total += gained - taker.taken_mg_c;
                    air += gained / volume_l;
                    grown += taker.taken_mg_c / volume_l;
                }
                [air, grown]
            };
            for (once, fine) in run(1).into_iter().zip(run(2000)) {
                assert!(
                    (once - fine).abs() < 0.02 + 0.05 * fine.abs(),
                    "DIC {dic}, alkalinity {alkalinity}: {once} or {fine} mg C/L"
                );
            }
        }
    }

    /// The light outside growth takes what carbon is left, or runs past the end of the taper.
    #[test]
    fn what_is_planned_is_what_grows() {
        for (dic, alkalinity, rate) in [(0.5, 0.02, 0.5), (6.0, 0.45, 0.1)] {
            let mut state = tank(dic, alkalinity, [2.0, 400.0, 200.0]);
            let params = &mut state.process_params;
            params.photosynthesis_dic_rate_mg_c_per_g_per_hour = rate;
            let before: f64 = grown(&state).iter().sum();
            let mut canopy = Canopy::of(&state, 0.125);
            let mut pace = Pace::of(&state, 0.125);
            let mut takers = canopy.takers();
            takers.extend(pace.takers());
            let mut plan = share_carbon(&state, &mut takers, background(&state, 1.0, 1.0));
            let planned: f64 = takers.iter().map(|taker| taker.taken_mg_c).sum();
            apply_hourly_chemistry(&mut state, 1.0, Some(plan));
            step_hourly_plants(&mut state, &canopy, false, &mut plan.headroom, |_, _| {});
            step_hourly_algae(&mut state, pace, false, &mut plan.headroom);
            let grown = grown(&state).iter().sum::<f64>() - before;
            let same = planned > 0.1 && (grown - planned).abs() < 1e-9;
            assert!(same, "DIC {dic}: {planned} mg C planned, {grown} grown");
        }
    }

    /// Growth that carbon cuts short still takes all of the little ammonium there is.
    #[test]
    fn growth_ends_at_the_taper_also_where_ammonium_is_short() {
        for tan in [0.0, 0.5, 2.0] {
            let mut state = tank(20.0, 1.68, [tan, 400.0, 200.0]);
            let params = &mut state.process_params;
            params.plant_max_growth_rate_fast_stem_per_day *= 10.0;
            params.algae_max_growth_rate_per_day *= 10.0;
            let ph = hour(&mut state, 1, true).1;
            let gap = ph - BICARBONATE_PH_COMPENSATION;
            assert!(
                gap.abs() < 1e-6,
                "{tan} mg N of ammonium: {gap} from the end"
            );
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
