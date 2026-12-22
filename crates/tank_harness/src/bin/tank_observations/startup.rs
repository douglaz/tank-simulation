use super::super::{Case, Observations, Predictions, Row, NITROGEN, SEED, STARTUP};
use super::{checked_rows, write_metric, Point};
use std::{error::Error, fmt::Write, path::Path};
use tank_harness::observations::Variable;

const M6: &str = "d004592d996a3c277d631bc86aa4dc93f36ccf09";
const NAMES: [&str; 4] = ["Engine", "M6", "Persistence", "Grid winner"];

#[derive(Clone, Copy)]
struct Rates {
    aob_max: f64,
    nitrite_k: f64,
}

impl Rates {
    fn run(self, case: Case, data: &Observations, grams: f64) -> Result<Vec<Row>, Box<dyn Error>> {
        let mut state = case.initial_state(data)?;
        state.process_params.aob_vmax_mg_n_per_g_per_hour = self.aob_max;
        state.process_params.nob_k_nitrite_mg_n_per_l = self.nitrite_k;
        case.simulate(data, state, grams)
    }
}

fn score(data: &Observations, rows: &[Row]) -> Result<f64, Box<dyn Error>> {
    let mut total = 0.0;
    for (channel, metric) in NITROGEN.iter().enumerate() {
        let mut count = 0;
        let mut sum = 0.0;
        for (index, row) in rows.iter().enumerate().skip(1) {
            if let Some(value) = data.value(index, metric.variable) {
                sum += (value - row.values[channel]).abs();
                count += 1;
            }
        }
        if count == 0 {
            return Err(format!("no numeric follow-up for {}", metric.label).into());
        }
        let scale = if metric.variable == Variable::Nitrate {
            10.0
        } else {
            1.0
        };
        total += sum / f64::from(count) / scale;
    }
    Ok(total)
}

fn fit(output: &mut String, directory: &Path) -> Result<Rates, Box<dyn Error>> {
    let one = Case::One.load_startup(directory)?;
    let two = Case::Two.load_startup(directory)?;
    writeln!(output, "\n## Calibration sensitivity\n")?;
    writeln!(
        output,
        "| AOB maximum (mg N/g/h) | NOB K (mg N/L) | Aquarium 1 | Aquarium 2 | Mean score |"
    )?;
    writeln!(output, "|---:|---:|---:|---:|---:|")?;
    let mut best = None;
    for aob_max in [250.0, 200.0, 300.0] {
        for nitrite_k in [0.5, 0.35, 0.2] {
            let rates = Rates { aob_max, nitrite_k };
            let first = score(&one, &rates.run(Case::One, &one, 0.1)?)?;
            let second = score(&two, &rates.run(Case::Two, &two, 0.1)?)?;
            let mean = (first + second) / 2.0;
            writeln!(
                output,
                "| {aob_max} | {nitrite_k} | {first:.5} | {second:.5} | {mean:.5} |"
            )?;
            if best.is_none_or(|(minimum, _)| mean < minimum) {
                best = Some((mean, rates));
            }
        }
    }
    let (_, winner) = best.expect("nonempty calibration grid");
    writeln!(
        output,
        "\nGrid winner on aquariums 1 and 2 only, {} mg N/g/h and {} mg N/L.",
        winner.aob_max, winner.nitrite_k
    )?;
    Ok(winner)
}

fn fall(points: &[Point<4>], value: impl Fn(&Point<4>) -> Option<f64>) -> String {
    points
        .windows(2)
        .find_map(|pair| {
            (value(&pair[0])? >= 0.2 && value(&pair[1])? < 0.2)
                .then(|| (pair[1].minute / 60).to_string())
        })
        .unwrap_or_else(|| "—".into())
}

pub(crate) fn startup_report(
    directory: &Path,
    historical: &Predictions,
) -> Result<String, Box<dyn Error>> {
    if historical.engine_revision != M6 {
        return Err(format!("expected M6 engine revision {M6}").into());
    }
    let mut output = format!(
        "# Nitrogen start-up comparison\n\n\
        [Frozen evaluation](nitrogen-startup-evaluation.md) · [Diagnosis](../NITROGEN_STARTUP.md) · [Sources and licenses](../../data/observations/README.md)\n\n\
        McKnight et al. (2025), freshwater fish tanks, seed {}. M6 revision\n\
        `{M6}`. Persistence repeats the first reading.\n\
        Exclude initialization and nondetects (n.d.) from errors. Start nitrite\n\
        at zero where undetected. A dash means missing or undefined. Sampled\n\
        falls below 0.2 mg N/L require adjacent numeric values, including the\n\
        initial sample. Score sums TAN and nitrite MAE divided by 1 mg N/L\n\
        and nitrate MAE divided by 10 mg N/L. Lower scores are better.\n\n\
        Aquarium 3 was seen in M6 and held out of fitting. Roughly weekly\n\
        samples can miss peaks. Marker overlap and technical variation limit\n\
        precision (week 11 aquarium 3 nitrate SD about 3 mg N/L). Unknown\n\
        feed, plant uptake and inoculation limit transfer to shrimp tanks.\n", SEED.0
    );
    let winner = fit(&mut output, directory)?;
    for case in STARTUP {
        let data = case.load_startup(directory)?;
        let previous = checked_rows(historical, case, &data)?;
        let current = case.predict(&data)?;
        let candidate = winner.run(case, &data, 0.1)?;
        let persistence: Vec<_> = current
            .iter()
            .map(|row| Row {
                minute: row.minute,
                values: current[0].values.clone(),
            })
            .collect();
        let role = match case {
            Case::One => "Aquarium 1 · calibration",
            Case::Two => "Aquarium 2 · calibration",
            Case::Three => "Aquarium 3 · held out",
            Case::Ras => unreachable!(),
        };
        writeln!(output, "\n## {role}\n")?;
        writeln!(
            output,
            "Engine score {:.5}, M6 {:.5}, persistence {:.5}, grid winner {:.5}.",
            score(&data, &current)?,
            score(&data, previous)?,
            score(&data, &persistence)?,
            score(&data, &candidate)?
        )?;
        for (channel, metric) in case.metrics().iter().enumerate() {
            let initial = case.initial(&data, metric.variable)?;
            let points: Vec<_> = current
                .iter()
                .enumerate()
                .map(|(i, row)| Point {
                    minute: row.minute,
                    observed: data.reading(i, metric.variable),
                    predictions: [
                        row.values[channel],
                        previous[i].values[channel],
                        initial,
                        candidate[i].values[channel],
                    ],
                })
                .collect();
            write_metric(&mut output, *metric, &points, NAMES)?;
            if metric.variable != Variable::Nitrate {
                write!(
                    output,
                    "\nFirst sampled fall below 0.2 mg N/L (elapsed h), observed {}",
                    fall(&points, Point::measured)
                )?;
                for (i, name) in NAMES.iter().enumerate() {
                    write!(
                        output,
                        ", {name} {}",
                        fall(&points, |p| Some(p.predictions[i]))
                    )?;
                }
                writeln!(output, ".")?;
            }
        }
        let baseline = Rates {
            aob_max: 250.0,
            nitrite_k: 0.5,
        };
        writeln!(output, "\n### Feed uncertainty at M6 rates\n")?;
        writeln!(output, "| Feed (g/d) | Sampled TAN maximum | Sampled nitrite maximum | Last nitrate (mg N/L) |")?;
        writeln!(output, "|---:|---:|---:|---:|")?;
        for grams in [0.05, 0.1, 0.2] {
            let rows = baseline.run(case, &data, grams)?;
            let maximum = |channel: usize| {
                rows[1..]
                    .iter()
                    .map(|r| r.values[channel])
                    .fold(0.0, f64::max)
            };
            writeln!(
                output,
                "| {grams} | {:.3} | {:.3} | {:.3} |",
                maximum(0),
                maximum(1),
                rows.last().expect("validated nonempty series").values[2]
            )?;
        }
        writeln!(
            output,
            "\nMaxima include all follow-up times, even when observations were censored (mg N/L)."
        )?;
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_harness::observations::Reading;

    #[test]
    fn falls_require_adjacent_numbers_and_include_initialization() {
        let points: Vec<_> = [Some(0.2), None, Some(0.1), Some(0.2), Some(0.19)]
            .into_iter()
            .enumerate()
            .map(|(i, v)| Point {
                minute: i as u32 * 60,
                observed: v.map(Reading::Measured),
                predictions: [0.0; 4],
            })
            .collect();
        assert_eq!(fall(&points[..3], Point::measured), "—");
        assert_eq!(fall(&points, Point::measured), "4");
        assert_eq!(fall(&points[3..], Point::measured), "4");
    }

    #[test]
    fn persistence_score_excludes_initial_and_censored_values() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/observations");
        let data = Case::One.load(&dir).unwrap();
        let rows: Vec<_> = data
            .samples()
            .iter()
            .map(|s| Row {
                minute: s.minute(),
                values: vec![0.22, 0.0, 2.7],
            })
            .collect();
        let expected = 0.16 + (0.43 + 0.499) / 2.0 + (0.9 + 0.1 + 0.3) / 30.0;
        assert!((score(&data, &rows).unwrap() - expected).abs() < 1e-12);
    }
}
