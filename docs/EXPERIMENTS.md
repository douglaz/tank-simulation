# Experiments

Use a manifest to run the same scenario and actions across seeds, sweep startup
settings, or perturb one model parameter at a time. The runner uses the same
scenario presets, hourly engine, action queue and save format as the simulator.

```sh
nix develop -c cargo run --release --locked -p tank_harness --bin tank_experiment -- \
  run experiments/biofilter-cycling.toml --out artifacts/experiment-cycling
```

Use a new or empty output directory. Add `--threads N` after the output path to
set the maximum number of workers. The default uses the available logical CPUs,
limited by the number of runs. A worker advances one tank at a time. The
[shipped studies and reports](experiments/README.md) cover replay, biofilter
cycling, husbandry, sensitivity, reaeration and realism proxies.

## Manifest version 1

Files ending in `.json` use JSON syntax and the same keys, arrays and nesting as
TOML. The runner rejects unknown keys and parameter names. This example runs
one baseline and two one-at-a-time media area variants, each with three seeds.

```toml
version = 1
scenario = "nano_cycle"
seeds = { base = 42, count = 3 }
duration_days = 60
sample_every_hours = 12

[parameters]
source_water_profile_id = "moderate"
feed_grams = 0.02

[[actions]]
at_hour = 0
every_hours = 24
action = "feed"

[[studies]]
name = "media_area"
kind = "grid"
mode = "one_at_a_time"
variables.filter_media_area_cm2 = [1800.0, 3200.0]

[[metrics]]
metric = "peak_tan_mg_n_per_l"
expected = [0.0, 10.0]
```

| Top-level key | Value |
|---|---|
| `version` | Required integer. Use `1`. |
| `scenario` | Required preset ID. `nano_cycle`, `medium_planted` or `warm_room`. |
| `seeds` | Required nonempty list of unique nonnegative integers, or `{ base, count }` for consecutive seeds starting at `base`. The inclusive final seed must fit in a `u64`. TOML integers are limited to signed 64-bit values. |
| `duration_days` | Required whole simulation days, 1–36,500. Each has 24 hours. |
| `sample_every_hours` | Required positive whole hours. CSVs include hour zero and the final hour even if it falls between scheduled samples. |
| `nitrogen_substeps` | Optional experiment setting for nitrogen timestep comparisons. Use 1, 4 or 8 substeps per hour. Omission uses the engine default of 4. Actions, snapshots and other systems stay on the hourly schedule. The setting applies to resumed forks and is recorded in the resolved manifest and report. |
| `parameters` | Optional table of baseline overrides. Omitted settings use the scenario or schedule defaults below. |
| `actions` | Optional array of scheduled action entries in manifest order. |
| `replay_at_hours` | Optional list of unique whole hours from zero to the hour before the end. At the first checkpoint the runner forks the tank through a JSON save/load. It resumes the fork again at later checkpoints and compares exact save bytes at each checkpoint and ensuing hourly boundary. |
| `studies` | Required nonempty array of study entries. Each starts from the same manifest baseline. |
| `metrics` | Required nonempty array of distinct metric entries. Each entry has a `metric` ID and an optional inclusive `expected = [min, max]` in the metric's units. |

### Scheduled actions

Each entry has `at_hour` (a whole hour from zero to the hour before the end),
`action`, and optional `every_hours` (a positive whole-hour interval). Actions
queue immediately before advancing from the indicated hour and apply in manifest
order when times coincide. An action at hour 0 first affects the hour 1 sample.
Replay checkpoints include any actions queued at the checkpoint hour.

Set `action` to a one-key table or JSON object with the engine action name and
its arguments. For example, `action = { Feed = { grams = 0.02 } }`.

| Action | Argument fields and units |
|---|---|
| `Feed` | `grams`, modeled feed grams, 0–100 |
| `WaterChangePercent` | `percent`, 0–100 percent, and `source_profile_id`, a source-water preset ID |
| `TrimPlantsAndRemove`, `TrimPlantsAndLeaveCuttings`, `SiphonDetritus` | `fraction`, 0–1 |
| `CleanFilter` | `intensity`, 0–1 |
| `ChangeFilterFlow` | `turnovers_per_hour`, tank volumes that a running filter moves in an hour, 0–20 |
| `CleanGlass` | `pane`, one of `Front`, `Back`, `Left`, `Right` and `All`, and `fraction`, 0–1. `part` is optional: `Middle`, `UpperHalf`, `LowerHalf` or [cells](API.md) |
| `AddShrimp`, `RemoveShrimp` | `count`, nonnegative whole adults, subject to engine stock and capacity checks |
| `ChangePhotoperiod` | `hours`, 0–24 hours |
| `ChangeLightIntensity` | `intensity_index`, 0–1 |
| `ChangeHeaterSetpoint` | `setpoint_c`, above 0 through 40 °C |
| `ChangeAmbientTemperature` | `target_c`, above 0 through 40 °C |
| `ChangeAeration` | `enabled`, boolean, and `intensity`, 0–1 |

Two action strings allow grid and sensitivity studies to change care settings.

- `action = "feed"` uses the configuration's `feed_grams`. Set `every_hours` to repeat it.
- A grid study can supply `[[studies.actions]]` to replace the manifest-wide
  schedule for every configuration in that study. Explicit actions without
  `every_hours` run once.
- `action = "water_change"` uses `water_change_percent`, repeats at
  `water_change_interval_hours` from `at_hour`, and uses
  `water_change_source_profile_id` when set (falling back to the startup
  source-water preset). Omit `every_hours` for this action. The first change
  happens at the same `at_hour` in each configuration.

Literal action values stay fixed across configurations. Schedule parameters affect
only their corresponding action strings.

### Studies

- A `grid` entry has `name`, `kind = "grid"`, optional `mode`, and optional
  `variables`. Names must be unique and use only ASCII letters, digits,
  underscores and hyphens. Each variable is a parameter with a nonempty list of
  candidate values. The default mode `full` takes the Cartesian product and runs
  one baseline configuration when the table is empty. `one_at_a_time` runs the
  baseline and then each value for each variable independently. Parameters
  expand in name order, values and seeds in input order.
- A `sensitivity` entry has `name`, `kind = "sensitivity"`, a nonempty
  `parameters` list of unique continuous parameter names, and a nonempty
  `percent` list of unique nonzero signed changes, for example `[-10.0, 10.0]`.
  Each variation multiplies the resolved baseline by `1 + percent / 100`.
  The runner executes the computed value and records it in the resolved
  manifest and results. Markdown configuration labels use a short decimal when
  it is within one representable step of the executed value, differs from
  the baseline, and no other value of that parameter in the study would show
  the same text.
  A percentage around a zero baseline cannot produce a distinct value.
  Preset IDs, booleans, counts and whole-hour intervals can be studied with a grid.
  Bounds and coupled scenario invariants are checked across all configurations
  before the first run. A perturbation outside the working range rejects the
  manifest.

### Parameter catalog

All supported names are defined in the harness parameter table. Numeric ranges
are inclusive except where noted. Geometry also has to pass the scenario's
physical checks after scaling and substrate displacement.

| Startup parameter | Unit or allowed values |
|---|---|
| `size_scale` | Positive multiplier on tank dimensions, default 1 |
| `fill_ratio` | Multiplier on scaled scenario fill height, 0.1–1, default 1 |
| `source_water_profile_id` | `hard_shrimp`, `moderate`, `ro_like`, `soft_acidic` |
| `substrate_preset` | `inert_sand`, `inert_gravel`, `active_planted`, `active_planted_with_coarse_porous` |
| `plant_selection` | `fast_stem_only`, `root_feeding_rosette_only`, `both_guilds`, `none` |
| `filter_enabled` | Boolean |
| `filter_media_area_cm2` | 0–10¹⁰ cm², default from scenario or volume scaling |
| `filter_flow_lph` | 0–10⁷ L/h, default from scenario or volume scaling. Applied after startup sizing and inoculum allocation. |
| `light_preset` | `hours6`, `hours8`, `hours10`, `hours12` |
| `heater_preset` | `off`, `celsius24`, `celsius25`, `celsius26` |
| `aeration_enabled` | Boolean |
| `initial_adult_shrimp_count` | 0–10,000 whole adults. Set this explicitly for stocked studies. |
| `auto_stock_shrimp` | Boolean, default false. When true, computes stock from filled volume. An explicit count takes priority. |

| Schedule parameter | Unit | Bounds | Default |
|---|---|---:|---:|
| `feed_grams` | Modeled feed g | 0–100 | 0.02 |
| `water_change_percent` | Percent | 0–100 | 20 |
| `water_change_interval_hours` | Whole hours | 1–4,294,967,295 | 168 |
| `water_change_source_profile_id` | Source preset ID | `hard_shrimp`, `moderate`, `ro_like`, `soft_acidic` | Startup source water |

| Process parameter | Unit | Bounds | Provenance |
|---|---|---:|---|
| `aob_vmax_mg_n_per_g_per_hour` | mg N/g active dry biomass/h | 200–300 | Routine-care cycling calibration |
| `nob_vmax_mg_n_per_g_per_hour` | mg N/g active dry biomass/h | 56–84 | Routine-care cycling calibration |
| `comammox_vmax_fraction` | Fraction of AOB vmax | 0.2–0.8 | Kits et al. 2017 and heuristic scaling |
| `plant_max_growth_rate_fast_stem_per_day` | 1/day | 0.04–0.15 | Heuristic, Kasselmann 2003 |
| `plant_max_growth_rate_root_rosette_per_day` | 1/day | 0.02–0.10 | Heuristic, Kasselmann 2003 |
| `plant_bicarbonate_efficiency_fast_stem` | Fraction | 0–1 | Heuristic, Iversen et al. 2019 & Maberly & Madsen 2002 |
| `plant_bicarbonate_efficiency_root_rosette` | Fraction | 0–1 | Heuristic, Iversen et al. 2019 & Maberly & Madsen 2002 |
| `substrate_cec_exchange_rate_per_hour` | 1/h | 0–0.5 | Heuristic, aquasoil CEC ammonium exchange timescale |
| `substrate_cec_nh4_partition_l_per_l` | L/L | 0–50 | Heuristic, Rosenfeld 1979 & Okamura & Wada 1984 |
| `substrate_cec_max_mg_n_per_l` | mg N/L | 0–5000 | Heuristic, Okamura & Wada 1984 |
| `osmotic_acclimation_tau_days` | Days | 0.1–365 | Heuristic, Freire et al. 2008 & Augusto et al. 2007 |
| `osmotic_shock_gh_scale_d` | °dGH | 0.01–100 | Heuristic, Prati et al. 2026 & Freire et al. 2008 |
| `osmotic_shock_kh_scale_d` | °dKH | 0.01–100 | Heuristic, Prati et al. 2026 & Freire et al. 2008 |
| `osmotic_shock_tds_scale_mg_per_l` | mg/L | 1–10,000 | Heuristic, Prati et al. 2026 & Freire et al. 2008 |
| `osmotic_shock_deadband` | Fraction | 0–0.95 | Heuristic, ionic mismatch threshold |
| `osmotic_stress_response_scale` | 1/day | 0–10 | Heuristic, acute osmotic stress response |
| `osmotic_molt_risk_weight` | Multiplier | 0–1 | Heuristic, acute osmotic molt-failure weight |
| `algae_max_growth_rate_per_day` | 1/day | 0.1–0.5 | Reynolds 2006 and Eppley 1972 |
| `periphyton_max_growth_rate_per_day` | 1/day | 0.25–0.60 | Schmidt et al. 2019 |
| `shrimp_base_mortality_per_day` | 1/day | 0–1 | Default process mortality heuristic |
| `shrimp_stress_mortality_scale` | Multiplier | 0–1 | Default process stress mortality heuristic |
| `hatch_success_base` | Fraction | 0–1 | Neocaridina hatch ceiling heuristic |
| `failed_molt_mortality_scale` | Fraction | 0–1 | Neocaridina failed-molt mortality heuristic |
| `reaeration_kla_base` | 1/h | 0–1 | Default process gas transfer heuristic |
| `aeration_kla_boost` | 1/h | 0–1 | Default process aeration heuristic |

Process defaults come from the materialized scenario. The working ranges use
preset provenance where available and explicit study bounds for the remaining
heuristics. See [parameter provenance](PROVENANCE_STATUS.md) and the
[unit contract](UNITS.md).

## Metrics

Metrics use every hourly boundary independently of the CSV sampling interval.
Extrema include hour zero and the final hour. Final values come from the end of
the last requested day.

| Metric ID | Meaning |
|---|---|
| `peak_tan_mg_n_per_l` | Highest total ammonia nitrogen, mg N/L |
| `peak_nitrite_mg_n_per_l` | Highest nitrite, mg N/L |
| `nitrite_clearance_day` | First hourly reading below 0.2 mg N/L after the highest nitrite of the run, as a fractional day. Missing if nitrite never reaches 0.2 or never falls below it again. |
| `final_nitrate_mg_n_per_l` | Final nitrate, mg N/L |
| `nitrate_exposure_mg_n_day_per_l`, `nitrite_exposure_mg_n_day_per_l` | Concentration integrated as the sum of end-of-hour readings divided by 24, mg N·day/L |
| `min_do_mg_per_l` | Minimum dissolved oxygen, mg O₂/L |
| `ph_range` | Maximum pH minus minimum pH |
| `min_ph`, `max_ph`, `final_ph` | Lowest, highest and final pH |
| `min_co2_mg_c_per_l`, `max_co2_mg_c_per_l`, `final_co2_mg_c_per_l` | Lowest, highest and final molecular CO₂, mg C/L, from the same carbonate solution as pH |
| `final_adult_shrimp_count`, `final_sub_adult_shrimp_count`, `final_juvenile_shrimp_count` | Final living count in each stage |
| `shrimp_survival_fraction` | Final living count plus live removals, divided by the total initial, stocked and hatched individuals. This measures population-wide survival over staggered entry times. Fishless runs with zero entrants have a missing value. |
| `peak_osmotic_stress_index` | Highest hourly shrimp acute osmotic shock index (`0–1`) |
| `peak_molt_stress_index` | Highest shrimp molt stress index (`0–1`) |
| `final_plant_biomass_g` | Final total plant biomass, g |
| `final_algae_biomass_g` | Final suspended algae plus periphyton, g |
| `final_alkalinity_meq_per_l` | Final water-column alkalinity, meq/L |
| `max_budget_residual_mg` | Largest absolute hourly N, C, P or O₂ residual after accounting for known fluxes. Element-specific residuals remain in the run diagnostics. |
| `do_clamp_debt_mg_o2` | Sum of hourly dissolved oxygen floor corrections, mg O₂ |

## Output and interpretation

- `manifest.resolved.json` contains the engine and save-schema versions,
  parameter catalog, seed list, resolved actions and materialized initial tank
  for each configuration. The saved initial state uses seed zero as a
  placeholder. Each worker installs its assigned RNG seed before starting.
  `input_hash` is FNV-1a over the compact JSON in `resolved`.
- `results.json` has one row per configuration and seed, including explicit
  overrides, per-metric values and range checks, budget and population
  diagnostics, and its CSV path. A missing measurement is `null` and fails an
  explicit expected range. A failed run retains its configuration, seed and
  available samples with the failing hour, operation and engine error. Failed
  runs or range violations give the command a nonzero exit.
- `timeseries/*.csv` has one file per configuration and seed. The header
  identifies the units for elapsed time, elemental concentrations, oxygen,
  temperature, alkalinity, counts and biomass. `ph` and molecular CO₂
  (`co2_mg_c_per_l`) are adjacent columns. Failed runs include samples
  collected before the failure.
- `report.md` summarizes measured seeds by configuration with mean, min, max
  and population standard deviation. Failed expectations still contribute
  measurements. Runs that stop early contribute their failure outcome.
- `run-info.json` records wall time, throughput and available and used worker
  counts. The other files are byte-identical across repeats with the same build
  and platform, including with different worker counts.

Sensitivity ranks parameters for each metric by their largest absolute
normalized effect over tested changes. Each row pairs the same seeds and uses
`(mean paired metric change / paired baseline mean) / relative parameter change`.
A dash marks an undefined estimate, such as a zero baseline mean. Compare the
mean paired change with the baseline and variant seed standard deviations
and the standard deviation of the paired changes. The direction-change note
looks for a rise and a fall in the mean paired response across ordered parameter
values, including the baseline, when every seed contributes to every point.
These are descriptive comparisons. Seed spread and response magnitude vary
with the scenario, care schedule and tested perturbations.

The simulator is an educational model. These studies characterize its response
within the tested setup. Real-tank predictions would require independent
validation of the model, its process rates and its species assumptions.

## Benchmark

Median wall time of three complete release runs per row, with eight logical
CPUs available. Time includes input resolution, hourly budget tracking and
output writes, and excludes compilation. The workload used `medium_planted`
with 10 adults, 180 days, a 24-hour sample interval, 0.02 g feed each day,
20% water changes every 168 hours starting at 168, a baseline-only grid
and `peak_nitrite_mg_n_per_l`. Use `seeds = { base = 42, count = 1 }` for
the single run and `count = 100` for the study.

| Runs | Workers | Elapsed (s) | Runs/s | Study speedup |
|---:|---:|---:|---:|---:|
| 1 | 1 | 0.0573 | 17.4 | — |
| 100 | 1 | 5.693 | 17.6 | 1.00× |
| 100 | 2 | 2.716 | 36.8 | 2.10× |
| 100 | 4 | 1.424 | 70.2 | 4.00× |
| 100 | 8 | 0.754 | 132.5 | 7.55× |

Independent runs scaled close to the tested worker count for this workload.
The engine still advances each tank serially.
