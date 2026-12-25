use std::fmt::Write;

use serde::Serialize;
use tank_core::engine::tracked_tick_budget_residuals;
use tank_core::{PlayerAction, TankSnapshot, TankState, TickBudgetRecord};

/// Nitrite below which a tank has cleared it, the level the start-up comparison reads falls at.
const CLEAR_OF_NITRITE_MG_N_PER_L: f64 = 0.2;

macro_rules! metrics {
    ($( $variant:ident => $key:literal ),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, Serialize)]
        pub(super) enum Metric {
            $(#[serde(rename = $key)] $variant),+
        }

        impl Metric {
            pub(super) fn key(self) -> &'static str {
                match self { $(Self::$variant => $key),+ }
            }
        }
    };
}

metrics! {
    PeakTan => "peak_tan_mg_n_per_l",
    PeakNitrite => "peak_nitrite_mg_n_per_l",
    NitriteClearance => "nitrite_clearance_day",
    FinalNitrate => "final_nitrate_mg_n_per_l",
    NitrateExposure => "nitrate_exposure_mg_n_day_per_l",
    NitriteExposure => "nitrite_exposure_mg_n_day_per_l",
    MinDo => "min_do_mg_per_l",
    PhRange => "ph_range",
    MinPh => "min_ph",
    MaxPh => "max_ph",
    FinalPh => "final_ph",
    MinCo2 => "min_co2_mg_c_per_l",
    MaxCo2 => "max_co2_mg_c_per_l",
    FinalCo2 => "final_co2_mg_c_per_l",
    Adults => "final_adult_shrimp_count",
    SubAdults => "final_sub_adult_shrimp_count",
    Juveniles => "final_juvenile_shrimp_count",
    Survival => "shrimp_survival_fraction",
    PeakOsmoticStress => "peak_osmotic_stress_index",
    PeakMoltStress => "peak_molt_stress_index",
    Plants => "final_plant_biomass_g",
    Algae => "final_algae_biomass_g",
    Alkalinity => "final_alkalinity_meq_per_l",
    Residual => "max_budget_residual_mg",
    ClampDebt => "do_clamp_debt_mg_o2",
}

#[derive(Default, Serialize)]
pub(super) struct Diagnostics {
    pub max_abs_nitrogen_residual_mg_n: f64,
    pub max_abs_carbon_residual_mg_c: f64,
    pub max_abs_phosphorus_residual_mg_p: f64,
    pub max_abs_oxygen_residual_mg_o2: f64,
    pub do_clamp_debt_mg_o2: f64,
    pub shrimp_entrants: u64,
    pub shrimp_removed: u64,
    pub shrimp_hatched: u64,
    pub replay_checkpoints_passed: usize,
}

impl Diagnostics {
    pub(super) fn observe_tick(&mut self, tick: &TickBudgetRecord) {
        let residuals = tracked_tick_budget_residuals(tick);
        self.max_abs_nitrogen_residual_mg_n = self
            .max_abs_nitrogen_residual_mg_n
            .max(residuals.nitrogen_mg.abs());
        self.max_abs_carbon_residual_mg_c = self
            .max_abs_carbon_residual_mg_c
            .max(residuals.carbon_mg.abs());
        self.max_abs_phosphorus_residual_mg_p = self
            .max_abs_phosphorus_residual_mg_p
            .max(residuals.phosphorus_mg.abs());
        self.max_abs_oxygen_residual_mg_o2 = self
            .max_abs_oxygen_residual_mg_o2
            .max(residuals.oxygen_mg.abs());
        for entry in &tick.entries {
            if let Some(debt) = entry.metric("clamp:do_floor_debt") {
                self.do_clamp_debt_mg_o2 += debt.value.abs();
            }
            if let Some(hatch) = entry.metric("reproduction:juveniles_hatched") {
                self.shrimp_hatched += hatch.value as u64;
            }
        }
    }

    pub(super) fn observe_action(&mut self, action: &PlayerAction) {
        match action {
            PlayerAction::AddShrimp { count } => self.shrimp_entrants += u64::from(*count),
            PlayerAction::RemoveShrimp { count } => self.shrimp_removed += u64::from(*count),
            _ => {}
        }
    }

    fn max_residual(&self) -> f64 {
        self.max_abs_nitrogen_residual_mg_n
            .max(self.max_abs_carbon_residual_mg_c)
            .max(self.max_abs_phosphorus_residual_mg_p)
            .max(self.max_abs_oxygen_residual_mg_o2)
    }
}

pub(super) struct Observations {
    peak_tan: f64,
    peak_nitrite: f64,
    peak_osmotic_stress: f64,
    peak_molt_stress: f64,
    min_do: f64,
    min_ph: f64,
    max_ph: f64,
    min_co2: f64,
    max_co2: f64,
    nitrite_clearance_hour: Option<u32>,
    nitrate_hour_sum: f64,
    nitrite_hour_sum: f64,
}

impl Default for Observations {
    fn default() -> Self {
        Self {
            peak_tan: 0.0,
            peak_nitrite: 0.0,
            peak_osmotic_stress: 0.0,
            peak_molt_stress: 0.0,
            min_do: f64::INFINITY,
            min_ph: f64::INFINITY,
            max_ph: f64::NEG_INFINITY,
            min_co2: f64::INFINITY,
            max_co2: f64::NEG_INFINITY,
            nitrite_clearance_hour: None,
            nitrate_hour_sum: 0.0,
            nitrite_hour_sum: 0.0,
        }
    }
}

impl Observations {
    pub(super) fn observe(&mut self, hour: u32, snapshot: &TankSnapshot) {
        self.peak_tan = self.peak_tan.max(snapshot.tan_mg_n_per_l);
        self.peak_osmotic_stress = self
            .peak_osmotic_stress
            .max(snapshot.shrimp_osmotic_stress_index);
        self.peak_molt_stress = self.peak_molt_stress.max(snapshot.shrimp_molt_stress_index);
        self.min_do = self.min_do.min(snapshot.do_mg_l);
        self.min_ph = self.min_ph.min(snapshot.ph);
        self.max_ph = self.max_ph.max(snapshot.ph);
        let co2 = co2_mg_c_per_l(snapshot);
        self.min_co2 = self.min_co2.min(co2);
        self.max_co2 = self.max_co2.max(co2);
        // Water changes dilute nitrite below any threshold on its way up, so count from its peak.
        let nitrite = snapshot.nitrite_mg_n_per_l;
        if nitrite > self.peak_nitrite {
            self.peak_nitrite = nitrite;
            self.nitrite_clearance_hour = None;
        } else if self.peak_nitrite >= CLEAR_OF_NITRITE_MG_N_PER_L
            && nitrite < CLEAR_OF_NITRITE_MG_N_PER_L
        {
            self.nitrite_clearance_hour.get_or_insert(hour);
        }
        if hour > 0 {
            self.nitrate_hour_sum += snapshot.nitrate_mg_n_per_l;
            self.nitrite_hour_sum += snapshot.nitrite_mg_n_per_l;
        }
    }

    pub(super) fn metric(
        &self,
        metric: Metric,
        snapshot: &TankSnapshot,
        state: &TankState,
        diagnostics: &Diagnostics,
    ) -> Option<f64> {
        Some(match metric {
            Metric::PeakTan => self.peak_tan,
            Metric::PeakNitrite => self.peak_nitrite,
            Metric::NitriteClearance => f64::from(self.nitrite_clearance_hour?) / 24.0,
            Metric::FinalNitrate => snapshot.nitrate_mg_n_per_l,
            Metric::NitrateExposure => self.nitrate_hour_sum / 24.0,
            Metric::NitriteExposure => self.nitrite_hour_sum / 24.0,
            Metric::MinDo => self.min_do,
            Metric::PhRange => self.max_ph - self.min_ph,
            Metric::MinPh => self.min_ph,
            Metric::MaxPh => self.max_ph,
            Metric::FinalPh => snapshot.ph,
            Metric::MinCo2 => self.min_co2,
            Metric::MaxCo2 => self.max_co2,
            Metric::FinalCo2 => co2_mg_c_per_l(snapshot),
            Metric::Adults => snapshot.adult_shrimp_count.into(),
            Metric::SubAdults => snapshot.sub_adult_count.into(),
            Metric::Juveniles => snapshot.juveniles_count.into(),
            Metric::Survival => {
                let entrants = diagnostics.shrimp_entrants + diagnostics.shrimp_hatched;
                if entrants == 0 {
                    return None;
                }
                (u64::from(snapshot.total_shrimp_count) + diagnostics.shrimp_removed) as f64
                    / entrants as f64
            }
            Metric::PeakOsmoticStress => self.peak_osmotic_stress,
            Metric::PeakMoltStress => self.peak_molt_stress,
            Metric::Plants => snapshot.total_plant_biomass_g,
            Metric::Algae => snapshot.suspended_algae_biomass_g + snapshot.periphyton_biomass_g,
            Metric::Alkalinity => state.water.alkalinity_meq_total / snapshot.water_volume_l,
            Metric::Residual => diagnostics.max_residual(),
            Metric::ClampDebt => diagnostics.do_clamp_debt_mg_o2,
        })
    }
}

/// Molecular CO₂ from the carbonate solution that gives the snapshot pH.
fn co2_mg_c_per_l(snapshot: &TankSnapshot) -> f64 {
    snapshot.co2_aq_mmol_per_l * 12.0
}

pub(super) const CSV_HEADER: &str = "hour,tan_mg_n_per_l,nitrite_mg_n_per_l,nitrate_mg_n_per_l,do_mg_per_l,ph,co2_mg_c_per_l,water_temperature_c,alkalinity_meq_per_l,adults_count,sub_adults_count,juveniles_count,plants_g,suspended_algae_g,periphyton_g\n";

pub(super) fn sample(csv: &mut String, hour: u32, point: &TankSnapshot, state: &TankState) {
    writeln!(
        csv,
        "{hour},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        point.tan_mg_n_per_l,
        point.nitrite_mg_n_per_l,
        point.nitrate_mg_n_per_l,
        point.do_mg_l,
        point.ph,
        co2_mg_c_per_l(point),
        point.water_temp_c,
        state.water.alkalinity_meq_total / point.water_volume_l,
        point.adult_shrimp_count,
        point.sub_adult_count,
        point.juveniles_count,
        point.total_plant_biomass_g,
        point.suspended_algae_biomass_g,
        point.periphyton_biomass_g,
    )
    .unwrap();
}
