use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, error::Error, fmt::Write, path::Path};
use tank_core::{
    systems::chemistry::resolve_carbonate_state, PlayerAction, SimSeed, SubstrateKind,
    TankSnapshot, TankState, WaterState,
};
use tank_harness::{
    observations::{Observations, Reading, Variable},
    HarnessRun,
};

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

pub(super) fn report(directory: &Path, historical: &Predictions) -> Result<String, Box<dyn Error>> {
    if historical.engine_revision != PRE_M5 {
        return Err(format!(
            "expected pre-M5 engine revision {PRE_M5}, got {}",
            historical.engine_revision
        )
        .into());
    }
    let mut output = format!(
        "# Empirical comparison\n\n\
         [Frozen evaluation](empirical-evaluation.md) · [Sources and licenses](../../data/observations/README.md)\n\n\
         The stock engine, pre-M5 revision `{PRE_M5}` and persistence share the initial\n\
         conditions. The first sample is used for initialization and excluded from scoring.\n\
         Seed {}. Persistence repeats the initial value.\n\n\
         Aquarium concentrations are digitized estimates. Technical triplicate SD was plotted\n\
         by the authors (about ±3 mg N/L for nitrate at week 11). Weekly sampling limits\n\
         peak timing. RAS DO is colorimetric with unreported concentration accuracy, ±2 min\n\
         sample timing and up to 30 min engine alignment. Error statistics describe these\n\
         individual tanks under the documented proxies. \"n.d.\" marks a nondetect, with\n\
         its detection limit when available. A dash marks a missing observation or\n\
         undefined peak timing.\n",
        SEED.0,
    );
    for case in CASES {
        let data = case.load(directory)?;
        let current = case.predict(&data)?;
        let previous = historical
            .cases
            .get(case.id())
            .ok_or_else(|| format!("historical predictions missing {}", case.id()))?;
        if previous.len() != current.len()
            || previous.iter().zip(&current).any(|(old, new)| {
                old.minute != new.minute
                    || old.values.len() != new.values.len()
                    || old
                        .values
                        .iter()
                        .any(|value| !value.is_finite() || *value < 0.0)
            })
        {
            return Err(format!(
                "historical predictions do not match the sampling grid and channels for {}",
                case.id()
            )
            .into());
        }
        let title = match case {
            Case::Aquarium => "McKnight et al. (2025), freshwater aquarium 3",
            Case::Ras => "Ortega Fernández et al. (2026), goldfish RAS",
        };
        writeln!(output, "\n## {title}")?;
        if matches!(case, Case::Aquarium) && data.value(0, Variable::Nitrite).is_none() {
            writeln!(
                output,
                "\nThe models use an assumed initial nitrite of \
                 {INITIAL_AQUARIUM_NITRITE_MG_N_L:.0} mg N/L because the post-fish reading \
                 has no numeric measurement."
            )?;
        }
        for (channel, metric) in case.metrics().iter().enumerate() {
            let initial = case.initial(&data, metric.variable)?;
            let points: Vec<_> = current
                .iter()
                .zip(previous)
                .enumerate()
                .map(|(index, (new, old))| Point {
                    minute: new.minute,
                    observed: data.reading(index, metric.variable),
                    predictions: [new.values[channel], old.values[channel], initial],
                })
                .collect();
            write_metric(&mut output, *metric, &points)?;
        }
    }
    Ok(output)
}

struct Point {
    minute: u32,
    observed: Option<Reading>,
    predictions: [f64; 3],
}

impl Point {
    fn measured(&self) -> Option<f64> {
        self.observed.and_then(Reading::measured)
    }
}

fn write_metric(
    output: &mut String,
    metric: Metric,
    points: &[Point],
) -> Result<(), Box<dyn Error>> {
    let held_out = &points[1..];
    let scored: Vec<_> = held_out
        .iter()
        .filter_map(|row| row.measured().map(|value| (row, value)))
        .collect();
    if scored.is_empty() {
        return Err(format!("no held-out observations for {}", metric.label).into());
    }
    writeln!(output, "\n### {}\n", metric.label)?;
    writeln!(
        output,
        "| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |"
    )?;
    writeln!(output, "|---|---:|---:|---:|---:|---:|")?;
    let observed_peak = peak(scored.iter().map(|(row, value)| (row.minute, *value)));
    for (index, name) in ["Engine", "Pre-M5", "Persistence"].into_iter().enumerate() {
        let residuals = scored
            .iter()
            .map(|(row, value)| row.predictions[index] - value);
        let n = scored.len();
        let mae = residuals.clone().map(f64::abs).sum::<f64>() / n as f64;
        let bias = residuals.sum::<f64>() / n as f64;
        let predicted_peak = peak(
            scored
                .iter()
                .map(|(row, _)| (row.minute, row.predictions[index])),
        );
        let timing = match (predicted_peak, observed_peak) {
            (Some(predicted), Some(observed)) => format!(
                "{:+.2}",
                (f64::from(predicted) - f64::from(observed)) / 60.0
            ),
            _ => "—".into(),
        };
        let (agree, pairs) = directions(held_out, index, metric.flat_tolerance);
        writeln!(
            output,
            "| {name} | {n} | {mae:.3} | {bias:+.3} | {timing} | {agree}/{pairs} |"
        )?;
    }
    writeln!(
        output,
        "\n| Elapsed minutes | Engine hour | Observed | Engine | Pre-M5 | Persistence |"
    )?;
    writeln!(output, "|---:|---:|---:|---:|---:|---:|")?;
    for row in points {
        let [engine, previous, persistence] = row.predictions;
        let observed = match row.observed {
            Some(Reading::Measured(value)) => format!("{value:.3}"),
            Some(Reading::Nondetect { nondetect }) => nondetect
                .limit
                .map_or_else(|| "n.d.".into(), |limit| format!("n.d. (<{limit})")),
            None => "—".into(),
        };
        writeln!(
            output,
            "| {} | {} | {observed} | {engine:.3} | {previous:.3} | {persistence:.3} |",
            row.minute,
            aligned_hour(row.minute)
        )?;
    }
    Ok(())
}

fn peak(mut values: impl Iterator<Item = (u32, f64)>) -> Option<u32> {
    let (mut best_time, first) = values.next()?;
    let mut best = first;
    let mut varied = false;
    for (time, value) in values {
        varied |= value != first;
        if value > best {
            best = value;
            best_time = time;
        }
    }
    varied.then_some(best_time)
}

fn directions(rows: &[Point], channel: usize, tolerance: f64) -> (usize, usize) {
    let direction = |before: f64, after: f64| {
        // Compare at the documented resolution, accounting for binary rounding.
        let delta = after - before;
        if delta.abs() <= tolerance + f64::EPSILON * before.abs().max(after.abs()) {
            0.0
        } else {
            delta.signum()
        }
    };
    let mut agree = 0;
    let mut pairs = 0;
    for pair in rows.windows(2) {
        if let (Some(before), Some(after)) = (pair[0].measured(), pair[1].measured()) {
            let observed = direction(before, after);
            if observed != 0.0 {
                pairs += 1;
                let predicted =
                    direction(pair[0].predictions[channel], pair[1].predictions[channel]);
                agree += usize::from(predicted == observed);
            }
        }
    }
    (agree, pairs)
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
    fn peak_uses_first_tie_and_omits_flat_series() {
        assert_eq!(
            peak([(0, 1.0), (60, 4.0), (120, 4.0)].into_iter()),
            Some(60)
        );
        assert_eq!(peak([(0, 4.0), (60, 4.0)].into_iter()), None);
        assert_eq!(peak([(60, 0.39)].into_iter()), None);
    }

    #[test]
    fn report_rejects_predictions_from_a_different_engine_revision() {
        let historical = Predictions {
            engine_revision: "0000000000000000000000000000000000000001".into(),
            cases: BTreeMap::new(),
        };
        let error = report(Path::new("."), &historical).unwrap_err().to_string();
        assert_eq!(
            error,
            format!(
                "expected pre-M5 engine revision {PRE_M5}, got {}",
                historical.engine_revision
            )
        );
    }

    #[test]
    fn direction_skips_missing_neighbors_and_changes_at_resolution() {
        let points: Vec<_> = [
            (Some(2.0), 2.0),
            (Some(2.1), 1.9),
            (None, 3.0),
            (Some(1.0), 2.0),
            (Some(3.0), 3.0),
            (Some(1.0), 3.0),
        ]
        .into_iter()
        .map(|(observed, prediction)| Point {
            minute: 0,
            observed: observed.map(Reading::Measured),
            predictions: [prediction; 3],
        })
        .collect();
        assert_eq!(directions(&points, 0, 0.1), (1, 2));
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
