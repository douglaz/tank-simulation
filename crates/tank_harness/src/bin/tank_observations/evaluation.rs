use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, error::Error, path::Path};
use tank_core::{
    systems::chemistry::resolve_carbonate_state, PlayerAction, SimSeed, SubstrateKind,
    TankSnapshot, TankState, WaterState,
};
use tank_harness::{
    observations::{Observations, Variable},
    HarnessRun,
};

#[path = "report.rs"]
mod report;

pub(super) use report::report;

const SEED: SimSeed = SimSeed(6001);
const PRE_M5: &str = "8c78f4a5da5b31d9c06201b6f0e698280012e001";
const INITIAL_AQUARIUM_NITRITE_MG_N_L: f64 = 0.0;
const CASES: [Case; 2] = [Case::Aquarium, Case::Ras];

#[derive(Clone, Copy)]
enum Case {
    Aquarium,
    Ras,
}

#[derive(Clone, Copy)]
struct Metric {
    variable: Variable,
    label: &'static str,
    flat_tolerance: f64,
}

impl Metric {
    fn prediction(self, snapshot: &TankSnapshot) -> f64 {
        match self.variable {
            Variable::Tan => snapshot.tan_mg_n_per_l,
            Variable::Nitrite => snapshot.nitrite_mg_n_per_l,
            Variable::Nitrate => snapshot.nitrate_mg_n_per_l,
            Variable::Oxygen => snapshot.do_mg_l,
            _ => unreachable!("only frozen evaluation channels are scored"),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Row {
    minute: u32,
    values: Vec<f64>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Predictions {
    engine_revision: String,
    cases: BTreeMap<String, Vec<Row>>,
}

impl Case {
    fn id(self) -> &'static str {
        match self {
            Self::Aquarium => "mcknight-aquarium-3",
            Self::Ras => "ortega-goldfish-ras",
        }
    }

    fn metrics(self) -> &'static [Metric] {
        const AQUARIUM: &[Metric] = &[
            Metric {
                variable: Variable::Tan,
                label: "TAN (mg N/L)",
                flat_tolerance: 0.01,
            },
            Metric {
                variable: Variable::Nitrite,
                label: "Nitrite (mg N/L)",
                flat_tolerance: 0.01,
            },
            Metric {
                variable: Variable::Nitrate,
                label: "Nitrate (mg N/L)",
                flat_tolerance: 0.1,
            },
        ];
        const RAS: &[Metric] = &[Metric {
            variable: Variable::Oxygen,
            label: "DO (mg/L)",
            flat_tolerance: 0.1,
        }];
        match self {
            Self::Aquarium => AQUARIUM,
            Self::Ras => RAS,
        }
    }

    fn load(self, directory: &Path) -> Result<Observations, Box<dyn Error>> {
        let data = Observations::load(&directory.join(format!("{}.toml", self.id())))?;
        let limit = match self {
            // Aquarium 3 spans 85 calendar days in McKnight thesis Table 3.2.
            Self::Aquarium => 85 * 24 * 60,
            Self::Ras => 48 * 60,
        };
        if data
            .samples()
            .last()
            .is_some_and(|sample| sample.minute() > limit)
        {
            return Err(format!("{} exceeds its evaluation window", self.id()).into());
        }
        Ok(data)
    }

    fn initial(self, data: &Observations, variable: Variable) -> Result<f64, Box<dyn Error>> {
        if matches!(self, Self::Aquarium) && variable == Variable::Nitrite {
            return Ok(data
                .value(0, variable)
                .unwrap_or(INITIAL_AQUARIUM_NITRITE_MG_N_L));
        }
        data.value(0, variable)
            .ok_or_else(|| format!("{} minute zero requires {variable:?}", self.id()).into())
    }

    fn initial_state(self, data: &Observations) -> Result<TankState, Box<dyn Error>> {
        let (mut state, temperature) = match self {
            Self::Aquarium => {
                let (_, mut state) = tank_scenarios::cycling_fixture_pair(SEED);
                state.geometry.length_cm = 60.0;
                state.geometry.width_cm = 32.0;
                state.geometry.fill_height_cm =
                    2.0 + 75_700.0 / state.geometry.footprint_area_cm2();
                state.geometry.height_cm = 45.0;
                state.geometry.open_top = false;
                let gravel = &mut state.substrate_layers[0];
                gravel.kind = SubstrateKind::InertGravel;
                gravel.depth_cm = 2.0;
                gravel.o2_penetration_depth_cm = gravel.depth_cm;
                gravel.porosity = gravel.kind.default_porosity();
                gravel.colonizable_area_factor = gravel.kind.default_colonizable_area_factor();
                gravel.colonizable_area_cm2 =
                    gravel.derived_colonizable_area_cm2(state.geometry.footprint_area_cm2());
                state.hardware.filter.flow_lph = 568.0;
                (state, 24.0)
            }
            Self::Ras => {
                let mut state = TankState::new(SEED);
                state.geometry.length_cm = 30.0;
                state.geometry.fill_height_cm = 26.0;
                state.geometry.height_cm = 30.0;
                state.substrate_layers.clear();
                (state, self.initial(data, Variable::Temperature)?)
            }
        };
        state.meta.scenario_id = Some(self.id().into());
        state.plant_guilds.clear();
        state.hardware.light.enabled = false;
        state.hardware.aeration.enabled = false;
        let volume = state.water_volume_l();
        state.water = WaterState::default_for_volume_l(volume);
        state.water.temperature_c = temperature;
        state.environment.ambient_temp_c = temperature;
        match self {
            Self::Aquarium => {
                state.water.ammonia_total_mg_n_total = self.initial(data, Variable::Tan)? * volume;
                state.water.nitrite_mg_n_total = self.initial(data, Variable::Nitrite)? * volume;
                state.water.nitrate_mg_n_total = self.initial(data, Variable::Nitrate)? * volume;
            }
            Self::Ras => {
                state.water.dissolved_oxygen_mg_total =
                    self.initial(data, Variable::Oxygen)? * volume;
            }
        }
        resolve_carbonate_state(&mut state.water, volume);
        state.reseed_stability_tracker();
        state.refresh_habitat_registry();
        tank_core::invariants::validate_invariants(&state)?;
        Ok(state)
    }

    fn predict(self, data: &Observations) -> Result<Vec<Row>, Box<dyn Error>> {
        let state = self.initial_state(data)?;
        let mut run = HarnessRun::from_state(SEED, self.id(), state);
        let mut hour = 0;
        let mut rows = Vec::with_capacity(data.samples().len());
        for sample in data.samples() {
            let minute = sample.minute();
            let target = aligned_hour(minute);
            while hour < target {
                if matches!(self, Self::Aquarium) && hour % 24 == 0 {
                    run.apply_action(PlayerAction::Feed { grams: 0.1 })?;
                }
                run.step_hours(1)?;
                hour += 1;
            }
            let snapshot = run.snapshot();
            let values = self
                .metrics()
                .iter()
                .map(|metric| metric.prediction(&snapshot))
                .collect();
            rows.push(Row { minute, values });
        }
        Ok(rows)
    }
}

fn aligned_hour(minute: u32) -> u32 {
    // Round to the nearest tick, including when two observations share a tick.
    minute / 60 + u32::from(minute % 60 >= 30)
}

pub(super) fn predict(
    directory: &Path,
    engine_revision: &str,
) -> Result<Predictions, Box<dyn Error>> {
    if engine_revision.len() != 40
        || !engine_revision
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("engine revision must be a full lowercase Git commit ID".into());
    }
    let cases = CASES
        .into_iter()
        .map(|case| Ok((case.id().into(), case.predict(&case.load(directory)?)?)))
        .collect::<Result<_, Box<dyn Error>>>()?;
    Ok(Predictions {
        engine_revision: engine_revision.into(),
        cases,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_keeps_source_minutes_and_rounds_half_forward() {
        assert_eq!(aligned_hour(29), 0);
        assert_eq!(aligned_hour(30), 1);
        assert_eq!(aligned_hour(89), 1);
        assert_eq!(aligned_hour(90), 2);
    }

    #[test]
    fn shipped_cases_seed_observed_values_and_advance() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/observations");
        for case in CASES {
            let data = case.load(&directory).unwrap();
            let predictions = case.predict(&data).unwrap();
            for (index, metric) in case.metrics().iter().enumerate() {
                let initial = case.initial(&data, metric.variable).unwrap();
                assert!((predictions[0].values[index] - initial).abs() < 1e-12);
                assert!(predictions
                    .iter()
                    .skip(1)
                    .any(|row| (row.values[index] - initial).abs() > 1e-6));
            }
        }
    }

    #[test]
    fn aquarium_uses_gravel_colonization_area() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/observations");
        let data = Case::Aquarium.load(&directory).unwrap();
        let state = Case::Aquarium.initial_state(&data).unwrap();
        let gravel = &state.substrate_layers[0];
        assert!((gravel.colonizable_area_cm2 - 2304.0).abs() < 1e-9);
    }
}
