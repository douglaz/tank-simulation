use std::collections::BTreeMap;
use std::fmt::Write;

use super::manifest::{Perturbation, Resolved};
use super::metrics::Metric;
use super::run::RunResult;

struct Spread {
    count: usize,
    mean: f64,
    min: f64,
    max: f64,
    sd: f64,
}

impl Spread {
    fn from_values(values: impl Iterator<Item = f64>) -> Option<Self> {
        let values: Vec<_> = values.collect();
        if values.is_empty() {
            return None;
        }
        let count = values.len();
        let origin = values[0];
        let mean = origin + values.iter().map(|value| value - origin).sum::<f64>() / count as f64;
        let sd = (values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / count as f64)
            .sqrt();
        Some(Self {
            count,
            mean,
            min: values.iter().copied().fold(f64::INFINITY, f64::min),
            max: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            sd,
        })
    }
}

pub(super) fn render(resolved: &Resolved, results: &[RunResult]) -> String {
    let mut report = format!(
        "# Experiment report\n\nScenario `{}`, {} days, {} seeds per configuration.\n\n",
        resolved.scenario,
        resolved.duration_hours / 24,
        resolved.seeds.len()
    );
    if let Some(substeps) = resolved.nitrogen_substeps {
        writeln!(report, "Nitrogen substeps per hour: {substeps}.\n").unwrap();
    }
    let by_config: Vec<_> = results.chunks_exact(resolved.seeds.len()).collect();
    let failures = results.iter().filter(|run| !run.passed).count();
    writeln!(
        report,
        "{} runs, {failures} failed an expectation or stopped with an error.",
        results.len()
    )
    .unwrap();
    if !resolved.replay_at_hours.is_empty() {
        let passed = results.iter().filter(|run| run.failure.is_none()).count();
        writeln!(
            report,
            "\nSave-and-resume matched continuous execution in {passed}/{} runs at checkpoints {:?} and subsequent hourly boundaries.",
            results.len(), resolved.replay_at_hours
        ).unwrap();
    }

    let mut start = 0;
    for study in resolved.configurations.chunk_by(|a, b| a.study == b.study) {
        let end = start + study.len();
        writeln!(report, "\n## {}\n", study[0].study).unwrap();
        report.push_str("| Configuration | Varied parameters | Passed seeds |\n|---:|:---|---:|\n");
        let changes: Vec<_> = study
            .iter()
            .filter_map(|config| config.sensitivity.as_ref())
            .collect();
        for (index, config) in (start..end).zip(study) {
            let varied = if config.baseline {
                "Baseline".into()
            } else if let Some(change) = &config.sensitivity {
                perturbation_label(change, &changes)
            } else {
                config
                    .varied
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "`{key}={}`",
                            value.to_string().replace('|', "\\|").replace('`', "&#96;")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let passed = by_config[index].iter().filter(|run| run.passed).count();
            writeln!(
                report,
                "| {index} | {varied} | {passed}/{} |",
                resolved.seeds.len()
            )
            .unwrap();
        }
        report.push_str("\n| Configuration | Metric | Seeds with value | Mean | Min | Max | Population SD |\n|---:|:---|---:|---:|---:|---:|---:|\n");
        for (index, runs) in (start..end).zip(&by_config[start..end]) {
            for spec in &resolved.metrics {
                let metric = spec.metric;
                let summary = Spread::from_values(runs.iter().filter_map(|run| run.value(metric)));
                if let Some(summary) = summary {
                    writeln!(
                        report,
                        "| {index} | {} | {} | {:.6e} | {:.6e} | {:.6e} | {:.6e} |",
                        metric.key(),
                        summary.count,
                        summary.mean,
                        summary.min,
                        summary.max,
                        summary.sd
                    )
                    .unwrap();
                } else {
                    writeln!(report, "| {index} | {} | 0 | — | — | — | — |", metric.key()).unwrap();
                }
            }
        }
        if study.iter().any(|config| config.sensitivity.is_some()) {
            for spec in &resolved.metrics {
                let variants = study
                    .iter()
                    .zip(&by_config[start..end])
                    .filter_map(|(config, runs)| Some((config.sensitivity.as_ref()?, *runs)));
                sensitivity(&mut report, spec.metric, by_config[start], variants);
            }
        }
        start = end;
    }
    report
}

/// The value, shortened when that only drops a rounding step and no other
/// change in the study would show the same text.
fn perturbation_label(change: &Perturbation, study: &[&Perturbation]) -> String {
    let short = |change: &Perturbation| {
        let value = change.value;
        let short: f64 = format!("{value:.14e}").parse().expect("formatted decimal");
        if short.is_finite()
            && short != change.baseline
            && value.to_bits().abs_diff(short.to_bits()) <= 1
        {
            short
        } else {
            value
        }
    };
    let displayed = short(change);
    let ambiguous = study.iter().any(|other| {
        other.parameter == change.parameter
            && other.value != change.value
            && short(other) == displayed
    });
    let displayed = if ambiguous { change.value } else { displayed };
    format!("`{}={displayed}`", change.parameter)
}

struct Effect<'a> {
    change: &'a Perturbation,
    elasticity: Option<f64>,
    mean_change: Option<f64>,
    baseline_sd: Option<f64>,
    variant_sd: Option<f64>,
    paired_sd: Option<f64>,
    paired_count: usize,
}

impl<'a> Effect<'a> {
    fn calculate(
        change: &'a Perturbation,
        metric: Metric,
        baseline: &[RunResult],
        variant: &[RunResult],
    ) -> Self {
        let pairs: Vec<_> = baseline
            .iter()
            .zip(variant)
            .filter_map(|(base, changed)| Some((base.value(metric)?, changed.value(metric)?)))
            .collect();
        let base = Spread::from_values(pairs.iter().map(|&(base, _)| base));
        let changed = Spread::from_values(pairs.iter().map(|&(_, changed)| changed));
        let delta = Spread::from_values(pairs.iter().map(|&(base, changed)| changed - base));
        let elasticity = base.as_ref().zip(delta.as_ref()).and_then(|(base, delta)| {
            let relative_step = (change.value - change.baseline) / change.baseline;
            let value = (delta.mean / base.mean) / relative_step;
            value.is_finite().then_some(value)
        });
        Self {
            change,
            elasticity,
            mean_change: delta.as_ref().map(|stats| stats.mean),
            baseline_sd: base.as_ref().map(|stats| stats.sd),
            variant_sd: changed.as_ref().map(|stats| stats.sd),
            paired_sd: delta.as_ref().map(|stats| stats.sd),
            paired_count: pairs.len(),
        }
    }
}

fn sensitivity<'a>(
    report: &mut String,
    metric: Metric,
    baseline: &[RunResult],
    variants: impl Iterator<Item = (&'a Perturbation, &'a [RunResult<'a>])>,
) {
    writeln!(report, "\n### Sensitivity of `{}`\n", metric.key()).unwrap();
    report.push_str("| Parameter | Change (%) | Normalized effect | Mean paired change | Baseline seed SD | Variant seed SD | Paired-change SD | Paired seeds |\n|:---|---:|---:|---:|---:|---:|---:|---:|\n");
    let mut groups = BTreeMap::<&str, Vec<_>>::new();
    for (change, variant) in variants {
        groups
            .entry(&change.parameter)
            .or_default()
            .push(Effect::calculate(change, metric, baseline, variant));
    }
    let strength = |group: &[Effect<'_>]| {
        group
            .iter()
            .filter_map(|row| row.elasticity.map(f64::abs))
            .fold(-1.0, f64::max)
    };
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|a, b| strength(&b.1).total_cmp(&strength(&a.1)).then(a.0.cmp(b.0)));

    let mut non_monotonic = Vec::new();
    for (name, mut group) in groups {
        group.sort_by(|a, b| a.change.value.total_cmp(&b.change.value));
        let display =
            |value: Option<f64>| value.map_or_else(|| "—".into(), |value| format!("{value:.6e}"));
        for row in &group {
            writeln!(
                report,
                "| `{name}` | {:+.4} | {} | {} | {} | {} | {} | {} |",
                100.0 * (row.change.value - row.change.baseline) / row.change.baseline,
                display(row.elasticity),
                display(row.mean_change),
                display(row.baseline_sd),
                display(row.variant_sd),
                display(row.paired_sd),
                row.paired_count
            )
            .unwrap();
        }
        if group.iter().all(|row| row.paired_count == baseline.len()) {
            let mut points: Vec<_> = group
                .iter()
                .map(|row| (row.change.value, row.mean_change.unwrap()))
                .collect();
            points.push((group[0].change.baseline, 0.0));
            points.sort_by(|a, b| a.0.total_cmp(&b.0));
            let rises = points.windows(2).any(|pair| pair[1].1 > pair[0].1);
            let falls = points.windows(2).any(|pair| pair[1].1 < pair[0].1);
            if rises && falls {
                non_monotonic.push(name);
            }
        }
    }
    if !non_monotonic.is_empty() {
        writeln!(
            report,
            "\nMean paired response changes direction over the tested values for {}.",
            non_monotonic.join(", ")
        )
        .unwrap();
    }
}
