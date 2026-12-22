use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use serde::Serialize;
use tank_core::{Engine, SaveFile, SimError, SimRng, SimSeed, SimulationEngine};

use super::manifest::{Configuration, Resolved};
use super::metrics::{sample, Diagnostics, Metric, Observations, CSV_HEADER};
use super::parameters::{Values, PARAMETERS};
use super::Manifest;

#[derive(Serialize)]
pub(super) struct RunResult<'a> {
    configuration: usize,
    seed: u64,
    parameters: &'a Values,
    pub passed: bool,
    metrics: BTreeMap<&'static str, Measurement>,
    pub failure: Option<Failure>,
    diagnostics: Diagnostics,
    timeseries: PathBuf,
}

impl RunResult<'_> {
    pub(super) fn value(&self, metric: Metric) -> Option<f64> {
        self.metrics.get(metric.key())?.value
    }
}

#[derive(Serialize)]
struct Measurement {
    value: Option<f64>,
    expected: Option<[f64; 2]>,
    passed: Option<bool>,
}

#[derive(Debug, Serialize)]
pub(super) struct Failure {
    hour: u32,
    step: &'static str,
    error: String,
}

#[derive(Serialize)]
struct RunInfo {
    elapsed_seconds: f64,
    available_threads: usize,
    worker_threads: usize,
    runs: usize,
    runs_per_second: f64,
}

impl Failure {
    fn at_hour(hour: u32, step: &'static str, mut error: SimError) -> Self {
        // The engine counts ticks in its ledger, which this runner drains hourly.
        if let SimError::BudgetImbalance { tick_index, .. } = &mut error {
            *tick_index = hour as usize;
        }
        Self {
            hour,
            step,
            error: error.to_string(),
        }
    }
}

pub fn run_experiment(
    manifest: Manifest,
    output: &Path,
    threads: Option<NonZeroUsize>,
) -> Result<bool, Box<dyn Error>> {
    let start = Instant::now();
    let resolved = manifest.resolve()?;
    let runs = resolved
        .configurations
        .len()
        .checked_mul(resolved.seeds.len())
        .ok_or("experiment run count overflows usize")?;
    let available_threads = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let workers = threads
        .map_or(available_threads, NonZeroUsize::get)
        .min(runs);

    fs::create_dir_all(output)?;
    if output.read_dir()?.next().is_some() {
        return Err("output directory must be empty".into());
    }
    // Acquiring the timeseries directory also prevents concurrent writers.
    fs::create_dir(output.join("timeseries"))?;
    let inputs = serde_json::json!({
        "engine_version": tank_core::APP_VERSION,
        "save_schema_version": tank_core::SCHEMA_VERSION,
        "parameter_catalog": PARAMETERS,
        "inputs": resolved,
    });
    // FNV-1a is a stable content fingerprint for experiment bookkeeping.
    let hash = serde_json::to_vec(&inputs)?
        .into_iter()
        .fold(0xcbf29ce484222325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    write_json(
        &output.join("manifest.resolved.json"),
        &serde_json::json!({
            "input_hash": format!("fnv1a64:{hash:016x}"),
            "resolved": inputs,
        }),
    )?;

    let results = run_all(&resolved, output, runs, workers)?;
    write_json(&output.join("results.json"), &results)?;
    write_new(
        &output.join("report.md"),
        super::report::render(&resolved, &results),
    )?;
    let elapsed_seconds = start.elapsed().as_secs_f64();
    write_json(
        &output.join("run-info.json"),
        &RunInfo {
            elapsed_seconds,
            available_threads,
            worker_threads: workers,
            runs,
            runs_per_second: runs as f64 / elapsed_seconds,
        },
    )?;
    Ok(results.iter().all(|result| result.passed))
}

fn write_json(path: &Path, data: &impl Serialize) -> Result<(), Box<dyn Error>> {
    let mut bytes = serde_json::to_vec_pretty(data)?;
    bytes.push(b'\n');
    write_new(path, bytes)?;
    Ok(())
}

fn write_new(path: &Path, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes.as_ref())
}

fn run_all<'a>(
    resolved: &'a Resolved,
    output: &Path,
    runs: usize,
    workers: usize,
) -> io::Result<Vec<RunResult<'a>>> {
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let workers = (0..workers)
            .map(|_| {
                std::thread::Builder::new().spawn_scoped(scope, || {
                    let mut results = Vec::new();
                    loop {
                        let job = next.fetch_add(1, Ordering::Relaxed);
                        if job >= runs {
                            return Ok::<_, io::Error>(results);
                        }
                        let index = job / resolved.seeds.len();
                        let seed = resolved.seeds[job % resolved.seeds.len()];
                        let (result, csv) =
                            run_one(resolved, &resolved.configurations[index], index, seed);
                        write_new(&output.join(&result.timeseries), csv)?;
                        results.push((job, result));
                    }
                })
            })
            .collect::<io::Result<Vec<_>>>()?;
        let mut results = Vec::with_capacity(runs);
        for worker in workers {
            results.extend(
                worker
                    .join()
                    .map_err(|_| io::Error::other("experiment worker panicked"))??,
            );
        }
        results.sort_unstable_by_key(|(job, _)| *job);
        Ok(results.into_iter().map(|(_, result)| result).collect())
    })
}

fn run_one<'a>(
    resolved: &Resolved,
    configuration: &'a Configuration,
    index: usize,
    seed: u64,
) -> (RunResult<'a>, String) {
    let mut state = configuration.initial_state.clone();
    state.rng = SimRng::new(SimSeed(seed));
    let mut engine = Engine::from_parts(state, vec![]);
    engine.enable_budget_tracking();
    let mut replay = None;
    let mut csv = String::from(CSV_HEADER);
    let mut observations = Observations::default();
    let mut result = RunResult {
        configuration: index,
        seed,
        parameters: &configuration.parameters,
        passed: false,
        metrics: BTreeMap::new(),
        failure: None,
        diagnostics: Diagnostics {
            shrimp_entrants: engine.full_state().animal.total_count().into(),
            ..Diagnostics::default()
        },
        timeseries: PathBuf::from(format!("timeseries/{index:04}-seed-{seed}.csv")),
    };

    for hour in 0..=resolved.duration_hours {
        let point = engine.snapshot();
        observations.observe(hour, &point);
        if hour.is_multiple_of(resolved.sample_every_hours) || hour == resolved.duration_hours {
            sample(&mut csv, hour, &point, engine.full_state());
        }
        if hour == resolved.duration_hours {
            for spec in &resolved.metrics {
                let value = observations.metric(
                    spec.metric,
                    &point,
                    engine.full_state(),
                    &result.diagnostics,
                );
                let passed = spec
                    .expected
                    .map(|[min, max]| value.is_some_and(|value| (min..=max).contains(&value)));
                result.metrics.insert(
                    spec.metric.key(),
                    Measurement {
                        value,
                        expected: spec.expected,
                        passed,
                    },
                );
            }
            result.passed = result
                .metrics
                .values()
                .all(|metric| metric.passed != Some(false));
            break;
        }
        if let Err((step, error)) = advance(
            &mut engine,
            &mut replay,
            configuration,
            resolved,
            hour,
            &mut result.diagnostics,
        ) {
            result.failure = Some(Failure::at_hour(hour, step, error));
            break;
        }
    }
    (result, csv)
}

fn advance(
    engine: &mut Engine,
    replay: &mut Option<Engine>,
    configuration: &Configuration,
    resolved: &Resolved,
    hour: u32,
    diagnostics: &mut Diagnostics,
) -> Result<(), (&'static str, SimError)> {
    let due = configuration.actions.iter().filter(|action| {
        hour == action.at_hour
            || action.every_hours.is_some_and(|interval| {
                hour > action.at_hour && (hour - action.at_hour).is_multiple_of(interval)
            })
    });
    for action in due.clone() {
        engine
            .apply_action(action.action.clone())
            .map_err(|error| ("queue action", error))?;
        if let Some(replay) = replay {
            replay
                .apply_action(action.action.clone())
                .map_err(|error| ("queue replay action", error))?;
        }
    }
    if resolved.replay_at_hours.contains(&hour) {
        let source = replay.as_ref().unwrap_or(engine);
        let mut resumed = SaveFile::from_engine(source)
            .and_then(|save| save.to_json())
            .and_then(|json| SaveFile::load_engine_json(&json))
            .map_err(|error| ("save and resume", error))?;
        resumed.enable_budget_tracking();
        compare(source, &resumed)?;
        *replay = Some(resumed);
        diagnostics.replay_checkpoints_passed += 1;
    }
    let step = |engine: &mut Engine| match resolved.nitrogen_substeps {
        Some(substeps) => engine.step_experiment_hour(substeps),
        None => engine.step_hours(1),
    };
    step(engine).map_err(|error| ("advance", error))?;
    if let Some(replay) = replay {
        step(replay).map_err(|error| ("advance replay", error))?;
        compare(engine, replay)?;
        replay.take_budget_ledger();
    }
    let ledger = engine
        .take_budget_ledger()
        .expect("budget tracking enabled");
    diagnostics.observe_tick(ledger.ticks.last().expect("committed tick"));
    for action in due {
        diagnostics.observe_action(&action.action);
    }
    Ok(())
}

fn compare(continuous: &Engine, resumed: &Engine) -> Result<(), (&'static str, SimError)> {
    let save_bytes = |engine| {
        SaveFile::from_engine(engine)
            .and_then(|save| save.to_json())
            .map_err(|error| ("serialize replay state", error))
    };
    if save_bytes(continuous)? != save_bytes(resumed)? {
        return Err((
            "compare replay",
            SimError::Serialization("continuous and resumed states differ".into()),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_failure_uses_the_experiment_hour() {
        let error = SimError::BudgetImbalance {
            element: "nitrogen",
            delta_mg: 1.0,
            tick_index: 0,
            day: 1,
            hour: 3,
        };
        let failure = Failure::at_hour(27, "advance replay", error);
        assert_eq!(failure.hour, 27);
        assert!(failure.error.contains("tick 27 (day 1, hour 3)"));
    }
}
