use std::{error::Error, fmt::Write, path::Path};
use tank_harness::observations::{Reading, Variable};

use super::{
    aligned_hour, Case, Metric, Predictions, CASES, INITIAL_AQUARIUM_NITRITE_MG_N_L, PRE_M5, SEED,
};

pub(crate) fn report(directory: &Path, historical: &Predictions) -> Result<String, Box<dyn Error>> {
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
        let previous = checked_rows(historical, case, &data)?;
        let current = case.predict(&data)?;
        let title = match case {
            Case::One | Case::Two => unreachable!(),
            Case::Three => "McKnight et al. (2025), freshwater aquarium 3",
            Case::Ras => "Ortega Fernández et al. (2026), goldfish RAS",
        };
        writeln!(output, "\n## {title}")?;
        if matches!(case, Case::Three) && data.value(0, Variable::Nitrite).is_none() {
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
            write_metric(
                &mut output,
                *metric,
                &points,
                ["Engine", "Pre-M5", "Persistence"],
            )?;
        }
    }
    Ok(output)
}

#[path = "startup.rs"]
mod startup;
pub(crate) use startup::startup_report;

fn checked_rows<'a>(
    historical: &'a Predictions,
    case: Case,
    data: &super::Observations,
) -> Result<&'a [super::Row], Box<dyn Error>> {
    let previous = historical
        .cases
        .get(case.id())
        .ok_or_else(|| format!("historical predictions missing {}", case.id()))?;
    if previous.len() != data.samples().len()
        || previous.iter().zip(data.samples()).any(|(old, sample)| {
            old.minute != sample.minute()
                || old.values.len() != case.metrics().len()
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
    Ok(previous)
}

struct Point<const N: usize> {
    minute: u32,
    observed: Option<Reading>,
    predictions: [f64; N],
}

impl<const N: usize> Point<N> {
    fn measured(&self) -> Option<f64> {
        self.observed.and_then(Reading::measured)
    }
}

fn write_metric<const N: usize>(
    output: &mut String,
    metric: Metric,
    points: &[Point<N>],
    names: [&str; N],
) -> Result<(), Box<dyn Error>> {
    let follow_up = &points[1..];
    let scored: Vec<_> = follow_up
        .iter()
        .filter_map(|row| row.measured().map(|value| (row, value)))
        .collect();
    if scored.is_empty() {
        return Err(format!("no numeric follow-up observations for {}", metric.label).into());
    }
    writeln!(output, "\n### {}\n", metric.label)?;
    writeln!(
        output,
        "| Model | n | MAE | Bias | Peak timing error (h) | Direction agreement |"
    )?;
    writeln!(output, "|---|---:|---:|---:|---:|---:|")?;
    let observed_peak = peak(scored.iter().map(|(row, value)| (row.minute, *value)));
    for (index, name) in names.into_iter().enumerate() {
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
        let (agree, pairs) = directions(follow_up, index, metric.flat_tolerance);
        writeln!(
            output,
            "| {name} | {n} | {mae:.3} | {bias:+.3} | {timing} | {agree}/{pairs} |"
        )?;
    }
    writeln!(
        output,
        "\n| Elapsed minutes | Engine hour | Observed | {} |",
        names.join(" | ")
    )?;
    writeln!(output, "|{}", "---:|".repeat(3 + N))?;
    for row in points {
        let observed = match row.observed {
            Some(Reading::Measured(value)) => format!("{value:.3}"),
            Some(Reading::Nondetect { nondetect }) => nondetect
                .limit
                .map_or_else(|| "n.d.".into(), |limit| format!("n.d. (<{limit})")),
            None => "—".into(),
        };
        write!(
            output,
            "| {} | {} | {observed} |",
            row.minute,
            aligned_hour(row.minute)
        )?;
        for value in row.predictions {
            write!(output, " {value:.3} |")?;
        }
        writeln!(output)?;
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

fn directions<const N: usize>(rows: &[Point<N>], channel: usize, tolerance: f64) -> (usize, usize) {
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
    use std::collections::BTreeMap;
    use tank_harness::observations::Nondetect;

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
    fn direction_skips_nonnumeric_neighbors_and_changes_at_resolution() {
        let measured = |value| Some(Reading::Measured(value));
        let censored = Some(Reading::Nondetect {
            nondetect: Nondetect { limit: None },
        });
        let points: Vec<_> = [
            (measured(2.0), 2.0),
            (measured(2.1), 1.9),
            (None, 3.0),
            (measured(1.0), 2.0),
            (censored, 3.0),
            (measured(1.0), 2.0),
            (measured(3.0), 3.0),
            (measured(1.0), 3.0),
        ]
        .into_iter()
        .map(|(observed, prediction)| Point {
            minute: 0,
            observed,
            predictions: [prediction; 3],
        })
        .collect();
        assert_eq!(directions(&points, 0, 0.1), (1, 2));
    }
}
