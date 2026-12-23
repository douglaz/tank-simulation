use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroUsize;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tank_core::{PlayerAction, SimSeed, TankState, MAX_SIMULATION_DAY};
use tank_scenarios::StartupOverrides;

use super::metrics::Metric;
use super::parameters::{find, Values};

#[derive(Debug)]
pub struct ManifestError(pub(super) String);

impl fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ManifestError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    version: u32,
    scenario: String,
    seeds: Seeds,
    duration_days: u32,
    sample_every_hours: u32,
    nitrogen_substeps: Option<NonZeroUsize>,
    #[serde(default)]
    parameters: Values,
    #[serde(default)]
    actions: Vec<ActionSchedule>,
    #[serde(default)]
    replay_at_hours: Vec<u32>,
    studies: Vec<Study>,
    metrics: Vec<MetricSpec>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Seeds {
    List(Vec<u64>),
    Range(SeedRange),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedRange {
    base: u64,
    count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionSchedule {
    at_hour: u32,
    every_hours: Option<u32>,
    action: Action,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Action {
    Tank(PlayerAction),
    Parameterized(ParameterizedAction),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ParameterizedAction {
    Feed,
    WaterChange,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Study {
    Grid {
        name: String,
        #[serde(default)]
        mode: GridMode,
        actions: Option<Vec<ActionSchedule>>,
        #[serde(default)]
        variables: BTreeMap<String, Vec<serde_json::Value>>,
    },
    Sensitivity {
        name: String,
        parameters: Vec<String>,
        percent: Vec<f64>,
    },
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum GridMode {
    #[default]
    Full,
    OneAtATime,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MetricSpec {
    pub metric: Metric,
    pub expected: Option<[f64; 2]>,
}

#[derive(Serialize)]
pub(super) struct Resolved {
    pub version: u32,
    pub scenario: String,
    pub seeds: Vec<u64>,
    pub duration_hours: u32,
    pub sample_every_hours: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nitrogen_substeps: Option<NonZeroUsize>,
    pub replay_at_hours: BTreeSet<u32>,
    pub metrics: Vec<MetricSpec>,
    pub configurations: Vec<Configuration>,
}

#[derive(Serialize)]
pub(super) struct ResolvedAction {
    pub at_hour: u32,
    pub every_hours: Option<u32>,
    pub action: PlayerAction,
}

#[derive(Serialize)]
pub(super) struct Perturbation {
    pub parameter: String,
    pub baseline: f64,
    pub value: f64,
}

#[derive(Serialize)]
pub(super) struct Configuration {
    pub study: String,
    pub baseline: bool,
    pub sensitivity: Option<Perturbation>,
    pub varied: Values,
    pub parameters: Values,
    pub initial_state: TankState,
    pub actions: Vec<ResolvedAction>,
}

impl Manifest {
    pub fn read(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = std::fs::read_to_string(path)?;
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            Ok(serde_json::from_str(&contents)?)
        } else {
            Ok(toml::from_str(&contents)?)
        }
    }

    pub(super) fn resolve(self) -> Result<Resolved, ManifestError> {
        if self.version != 1 {
            return Err(ManifestError(format!(
                "unsupported manifest version {}",
                self.version
            )));
        }
        if !(1..=MAX_SIMULATION_DAY).contains(&self.duration_days) || self.sample_every_hours == 0 {
            return Err(ManifestError(
                "duration_days or sample_every_hours outside supported range".into(),
            ));
        }
        if self
            .nitrogen_substeps
            .is_some_and(|steps| !matches!(steps.get(), 1 | 4 | 8))
        {
            return Err(ManifestError("nitrogen_substeps must be 1, 4 or 8".into()));
        }
        let duration_hours = self.duration_days * 24;
        let replay_at_hours: BTreeSet<_> = self.replay_at_hours.iter().copied().collect();
        if replay_at_hours.len() != self.replay_at_hours.len()
            || replay_at_hours.iter().any(|&hour| hour >= duration_hours)
        {
            return Err(ManifestError(
                "replay hours must be unique and before the final hour".into(),
            ));
        }
        let seeds = match &self.seeds {
            Seeds::List(seeds) => seeds.clone(),
            Seeds::Range(range) => (0..range.count)
                .map(|offset| {
                    range
                        .base
                        .checked_add(u64::from(offset))
                        .ok_or_else(|| ManifestError("seed range overflows u64".into()))
                })
                .collect::<Result<Vec<_>, _>>()?,
        };
        if seeds.is_empty() || seeds.iter().collect::<BTreeSet<_>>().len() != seeds.len() {
            return Err(ManifestError("seeds must be nonempty and unique".into()));
        }
        if self.metrics.is_empty() || self.studies.is_empty() {
            return Err(ManifestError(
                "at least one metric and study required".into(),
            ));
        }
        let mut metrics = BTreeSet::new();
        for metric in &self.metrics {
            if !metrics.insert(metric.metric)
                || metric
                    .expected
                    .is_some_and(|[min, max]| !min.is_finite() || !max.is_finite() || min > max)
            {
                return Err(ManifestError(
                    "duplicate metric or invalid expected range".into(),
                ));
            }
        }

        let (startup, baseline_state) = materialize(&self.scenario, &self.parameters)?;
        self.resolve_actions(
            &self.actions,
            &baseline_state,
            &self.parameters,
            duration_hours,
        )?;
        let mut configurations = Vec::new();
        let mut names = BTreeSet::new();
        for study in &self.studies {
            let (name, schedules) = match study {
                Study::Grid { name, actions, .. } => {
                    (name, actions.as_deref().unwrap_or(&self.actions))
                }
                Study::Sensitivity { name, .. } => (name, self.actions.as_slice()),
            };
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
                || !names.insert(name)
            {
                return Err(ManifestError(format!(
                    "invalid or duplicate study name {name:?}"
                )));
            }
            let mut add = |varied: Values, baseline, sensitivity| {
                let mut parameters = self.parameters.clone();
                parameters.extend(varied.clone());
                let (_, initial_state) = materialize(&self.scenario, &parameters)?;
                let actions =
                    self.resolve_actions(schedules, &initial_state, &parameters, duration_hours)?;
                configurations.push(Configuration {
                    study: name.clone(),
                    baseline,
                    sensitivity,
                    varied,
                    parameters,
                    initial_state,
                    actions,
                });
                Ok(())
            };

            match study {
                Study::Grid {
                    mode, variables, ..
                } => {
                    let mut combinations = vec![Values::new()];
                    for (parameter, values) in variables {
                        find(parameter)?;
                        if values.is_empty() {
                            return Err(ManifestError(format!(
                                "grid variable {parameter} has no values"
                            )));
                        }
                        match mode {
                            GridMode::Full => {
                                combinations = combinations
                                    .into_iter()
                                    .flat_map(|row| {
                                        values.iter().map(move |value| {
                                            let mut row = row.clone();
                                            row.insert(parameter.clone(), value.clone());
                                            row
                                        })
                                    })
                                    .collect();
                            }
                            GridMode::OneAtATime => {
                                combinations.extend(values.iter().map(|value| {
                                    Values::from([(parameter.clone(), value.clone())])
                                }));
                            }
                        }
                    }
                    for values in combinations {
                        let baseline = values.is_empty();
                        add(values, baseline, None)?;
                    }
                }
                Study::Sensitivity {
                    parameters,
                    percent,
                    ..
                } => {
                    if parameters.is_empty()
                        || parameters.iter().collect::<BTreeSet<_>>().len() != parameters.len()
                        || percent.is_empty()
                        || percent
                            .iter()
                            .enumerate()
                            .any(|(i, p)| !p.is_finite() || *p == 0.0 || percent[..i].contains(p))
                    {
                        return Err(ManifestError("sensitivity requires unique parameters and finite, unique, nonzero percentages".into()));
                    }
                    add(Values::new(), true, None)?;
                    for name in parameters {
                        let parameter = find(name)?;
                        let default = parameter.baseline(&startup, &baseline_state)?;
                        let baseline = self
                            .parameters
                            .get(name)
                            .and_then(serde_json::Value::as_f64)
                            .unwrap_or(default);
                        for &percent in percent {
                            let value = parameter.sensitivity_value(baseline, percent)?;
                            let effect = Perturbation {
                                parameter: name.clone(),
                                baseline,
                                value,
                            };
                            add(
                                Values::from([(name.clone(), value.into())]),
                                false,
                                Some(effect),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(Resolved {
            version: self.version,
            scenario: self.scenario,
            seeds,
            duration_hours,
            sample_every_hours: self.sample_every_hours,
            nitrogen_substeps: self.nitrogen_substeps,
            replay_at_hours,
            metrics: self.metrics,
            configurations,
        })
    }

    fn resolve_actions(
        &self,
        schedules: &[ActionSchedule],
        state: &TankState,
        parameters: &Values,
        duration: u32,
    ) -> Result<Vec<ResolvedAction>, ManifestError> {
        let mut actions = Vec::with_capacity(schedules.len());
        for schedule in schedules {
            let at_hour = schedule.at_hour;
            let mut every_hours = schedule.every_hours;
            let action = match &schedule.action {
                Action::Tank(action) => action.clone(),
                Action::Parameterized(ParameterizedAction::Feed) => PlayerAction::Feed {
                    grams: find("feed_grams")?.schedule_value(parameters)?,
                },
                Action::Parameterized(ParameterizedAction::WaterChange) => {
                    if every_hours.is_some() {
                        return Err(ManifestError(
                            "water_change uses water_change_interval_hours instead of every_hours"
                                .into(),
                        ));
                    }
                    let interval =
                        find("water_change_interval_hours")?.schedule_value(parameters)?;
                    every_hours = Some(interval as u32);
                    let source_profile_id = match parameters
                        .get("water_change_source_profile_id")
                        .or_else(|| parameters.get("source_water_profile_id"))
                        .and_then(serde_json::Value::as_str)
                    {
                        Some(id) => id.to_owned(),
                        None => {
                            tank_data::load_scenario(&self.scenario)
                                .map_err(|error| ManifestError(error.to_string()))?
                                .source_water_id
                        }
                    };
                    PlayerAction::WaterChangePercent {
                        percent: find("water_change_percent")?.schedule_value(parameters)?,
                        source_profile_id,
                    }
                }
            };
            if at_hour >= duration || every_hours == Some(0) {
                return Err(ManifestError(format!(
                    "invalid action schedule at hour {at_hour}"
                )));
            }
            if let PlayerAction::WaterChangePercent {
                source_profile_id, ..
            } = &action
            {
                if !state.source_water_catalog.contains_key(source_profile_id) {
                    return Err(ManifestError(format!(
                        "unknown water change source {source_profile_id:?}"
                    )));
                }
            }
            action
                .validate()
                .map_err(|error| ManifestError(format!("action at hour {at_hour}: {error}")))?;
            actions.push(ResolvedAction {
                at_hour,
                every_hours,
                action,
            });
        }
        Ok(actions)
    }
}

fn materialize(
    scenario: &str,
    parameters: &Values,
) -> Result<(StartupOverrides, TankState), ManifestError> {
    let mut startup = StartupOverrides::default();
    for (name, value) in parameters {
        find(name)?.apply_startup(&mut startup, value)?;
    }
    let mut state =
        tank_scenarios::seeded_state_with_full_overrides(SimSeed(0), scenario, startup.clone())
            .map_err(|error| ManifestError(error.to_string()))?;
    for (name, value) in parameters {
        find(name)?.apply_state(&mut state, value)?;
    }
    state.refresh_habitat_registry();
    tank_core::invariants::validate_invariants(&state)
        .map_err(|error| ManifestError(error.to_string()))?;
    Ok((startup, state))
}
