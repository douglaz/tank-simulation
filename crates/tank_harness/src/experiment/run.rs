use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Serialize;
use tank_core::{Engine, SaveFile, SimError, SimRng, SimSeed, SimulationEngine};

use super::manifest::{Configuration, Metric, Resolved};
use super::parameters::PARAMETERS;
use super::Manifest;

#[derive(Serialize)]
struct RunResult {
    configuration: usize,
    seed: u64,
    passed: bool,
    metrics: serde_json::Map<String, serde_json::Value>,
    failure: Option<Failure>,
}

#[derive(Debug, Serialize)]
struct Failure {
    hour: u32,
    step: &'static str,
    error: String,
}

pub fn run_experiment(manifest: Manifest, output: &Path) -> Result<bool, Box<dyn Error>> {
    let resolved = manifest.resolve()?;
    fs::create_dir_all(output)?;
    let timeseries = output.join("timeseries");
    fs::create_dir(&timeseries)?;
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
    let mut results = Vec::new();
    for (index, configuration) in resolved.configurations.iter().enumerate() {
        for &seed in &resolved.seeds {
            let (result, csv) = run_one(&resolved, configuration, index, seed);
            fs::write(timeseries.join(format!("{index:04}-seed-{seed}.csv")), csv)?;
            results.push(result);
        }
    }
    write_json(&output.join("results.json"), &results)?;
    Ok(results.iter().all(|result| result.passed))
}

fn write_json(path: &Path, data: &impl Serialize) -> Result<(), Box<dyn Error>> {
    let mut bytes = serde_json::to_vec_pretty(data)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

fn run_one(
    resolved: &Resolved,
    configuration: &Configuration,
    index: usize,
    seed: u64,
) -> (RunResult, String) {
    let mut state = configuration.initial_state.clone();
    state.rng = SimRng::new(SimSeed(seed));
    let mut engine = Engine::from_parts(state, vec![]);
    let mut replay = None;
    let mut csv = String::from("hour,tan_mg_n_per_l,nitrite_mg_n_per_l,nitrate_mg_n_per_l\n");
    let mut peak_tan: f64 = 0.0;
    let mut peak_nitrite: f64 = 0.0;
    let mut result = RunResult {
        configuration: index,
        seed,
        passed: false,
        metrics: Default::default(),
        failure: None,
    };

    for hour in 0..=resolved.duration_hours {
        let point = engine.snapshot();
        peak_tan = peak_tan.max(point.tan_mg_n_per_l);
        peak_nitrite = peak_nitrite.max(point.nitrite_mg_n_per_l);
        if hour.is_multiple_of(resolved.sample_every_hours) || hour == resolved.duration_hours {
            use std::fmt::Write;
            writeln!(
                csv,
                "{hour},{},{},{}",
                point.tan_mg_n_per_l, point.nitrite_mg_n_per_l, point.nitrate_mg_n_per_l
            )
            .unwrap();
        }
        if hour == resolved.duration_hours {
            result.passed = true;
            for spec in &resolved.metrics {
                let value = match spec.metric {
                    Metric::PeakTanMgNPerL => peak_tan,
                    Metric::PeakNitriteMgNPerL => peak_nitrite,
                    Metric::FinalNitrateMgNPerL => point.nitrate_mg_n_per_l,
                };
                let key = serde_json::to_value(spec.metric).unwrap();
                result
                    .metrics
                    .insert(key.as_str().unwrap().into(), value.into());
                result.passed &= spec
                    .expected
                    .is_none_or(|[min, max]| (min..=max).contains(&value));
            }
            break;
        }
        if let Err((step, error)) = advance(&mut engine, &mut replay, configuration, resolved, hour)
        {
            result.failure = Some(Failure {
                hour,
                step,
                error: error.to_string(),
            });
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
) -> Result<(), (&'static str, SimError)> {
    for action in &configuration.actions {
        if hour == action.at_hour
            || action.every_hours.is_some_and(|interval| {
                hour > action.at_hour && (hour - action.at_hour).is_multiple_of(interval)
            })
        {
            engine
                .apply_action(action.action.clone())
                .map_err(|error| ("queue action", error))?;
            if let Some(replay) = replay {
                replay
                    .apply_action(action.action.clone())
                    .map_err(|error| ("queue replay action", error))?;
            }
        }
    }
    if resolved.replay_at_hours.contains(&hour) {
        let source = replay.as_ref().unwrap_or(engine);
        let save = SaveFile::from_engine(source);
        let resumed = save
            .to_json()
            .and_then(|json| SaveFile::from_json(&json))
            .and_then(SaveFile::into_engine)
            .map_err(|error| ("save and resume", error))?;
        compare(source, &resumed)?;
        *replay = Some(resumed);
    }
    engine.step_hours(1).map_err(|error| ("advance", error))?;
    if let Some(replay) = replay {
        replay
            .step_hours(1)
            .map_err(|error| ("advance replay", error))?;
        compare(engine, replay)?;
    }
    Ok(())
}

fn compare(continuous: &Engine, resumed: &Engine) -> Result<(), (&'static str, SimError)> {
    if continuous.full_state() != resumed.full_state()
        || continuous.queued_actions() != resumed.queued_actions()
    {
        return Err((
            "compare replay",
            SimError::Serialization("continuous and resumed states differ".into()),
        ));
    }
    Ok(())
}
