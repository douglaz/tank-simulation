//! Integration tests for geometry-aware defaults using conservative stocked baselines.
//!
//! Run stocked 500-hour comparisons so geometry-scaled hardware, plants, and
//! startup bioload can be compared against intentionally mismatched equipment.
//!
//! These parity runs deliberately use an explicit proportional shrimp baseline
//! derived from the authored 10-adult medium_planted startup count rather than
//! the optional auto-stock density ramp. That keeps fair geometry comparisons
//! focused on hardware and habitat scaling instead of conflating them with a
//! size-dependent startup-density policy.
//!
//! Clearance time per unit of linear size and temperature target 20% parity. Peak TAN and DO
//! range remain looser under the current fixed-depth substrate plus
//! footprint-scaled habitat model even after the proportional-stock baseline
//! and decomposer-startup scaling fixes, so the harness keeps that wider band
//! explicit instead of pretending the 20% chemistry target already holds.

use tank_core::{PlayerAction, SimSeed};
use tank_harness::{Envelope, HarnessRun};
use tank_scenarios::{
    ScenarioGeometryOverrides, StartupHeaterPreset, StartupOverrides, StartupPlantSelection,
    StartupSubstratePreset,
};

const STOCKED_DURATION_HOURS: u32 = 500;
const FEED_GRAMS_PER_ADULT_PER_DAY: f64 = 0.001;
const BASE_MEDIUM_GROSS_VOLUME_L: f64 = 57.6;
const BASE_MEDIUM_STARTUP_ADULTS: f64 = 10.0;
const TAN_CHALLENGE_MG_N_PER_L: f64 = 0.75;
const PARITY_TOLERANCE: f64 = 0.20;
const CONCENTRATION_PARITY_TOLERANCE: f64 = 0.55;

#[derive(Debug, Clone, Copy)]
struct HourlyObservation {
    hour: u32,
    tan_mg_n_per_l: f64,
    nitrite_mg_n_per_l: f64,
    do_mg_l: f64,
    nitrate_mg_n_per_l: f64,
    temperature_c: f64,
}

#[derive(Debug, Clone)]
struct ScalingMetrics {
    label: String,
    gross_volume_l: f64,
    net_volume_l: f64,
    adult_shrimp_count: u32,
    cycling_completion_hours: Option<u32>,
    peak_tan_mg_n_per_l: f64,
    peak_nitrite_mg_n_per_l: f64,
    min_do_mg_l: f64,
    max_do_mg_l: f64,
    final_nitrite_mg_n_per_l: f64,
    final_temperature_c: f64,
}

impl ScalingMetrics {
    fn from_observations(
        label: &str,
        gross_volume_l: f64,
        net_volume_l: f64,
        adult_shrimp_count: u32,
        observations: &[HourlyObservation],
    ) -> Self {
        // Exclude the identical starting dose when comparing the actual response.
        let peak_tan = observations
            .iter()
            .skip(1)
            .copied()
            .max_by(|lhs, rhs| lhs.tan_mg_n_per_l.total_cmp(&rhs.tan_mg_n_per_l))
            .expect("stocked run should record observations");
        let peak_nitrite = observations
            .iter()
            .copied()
            .max_by(|lhs, rhs| lhs.nitrite_mg_n_per_l.total_cmp(&rhs.nitrite_mg_n_per_l))
            .expect("stocked run should record observations");
        let min_do_mg_l = observations
            .iter()
            .map(|observation| observation.do_mg_l)
            .fold(f64::INFINITY, f64::min);
        let max_do_mg_l = observations
            .iter()
            .map(|observation| observation.do_mg_l)
            .fold(f64::NEG_INFINITY, f64::max);
        let cycling_completion_hours = observations
            .iter()
            .find(|observation| {
                observation.hour > 0
                    && observation.tan_mg_n_per_l < 0.25
                    && observation.nitrite_mg_n_per_l < 0.25
                    && observation.nitrate_mg_n_per_l > observations[0].nitrate_mg_n_per_l + 0.1
            })
            .map(|observation| observation.hour);
        let final_observation = observations
            .last()
            .copied()
            .expect("stocked run should record a final observation");

        Self {
            label: label.to_string(),
            gross_volume_l,
            net_volume_l,
            adult_shrimp_count,
            cycling_completion_hours,
            peak_tan_mg_n_per_l: peak_tan.tan_mg_n_per_l,
            peak_nitrite_mg_n_per_l: peak_nitrite.nitrite_mg_n_per_l,
            min_do_mg_l,
            max_do_mg_l,
            final_nitrite_mg_n_per_l: final_observation.nitrite_mg_n_per_l,
            final_temperature_c: final_observation.temperature_c,
        }
    }

    fn scaled_clearance_hours(&self) -> f64 {
        // Starting nitrifier biomass scales with footprint. The challenge
        // scales with water volume, so hours rise with linear size.
        let linear_scale = (self.gross_volume_l / BASE_MEDIUM_GROSS_VOLUME_L).cbrt();
        f64::from(self.cycling_completion_hours.unwrap()) / linear_scale
    }

    fn do_range_mg_l(&self) -> f64 {
        self.max_do_mg_l - self.min_do_mg_l
    }
}

fn proportional_startup_adult_count(size_scale: f64) -> u32 {
    (BASE_MEDIUM_STARTUP_ADULTS * size_scale.powi(3))
        .round()
        .max(1.0) as u32
}

fn medium_planted_run(
    seed: u64,
    size_scale: f64,
    label: &str,
    filter_media_area_cm2: Option<f64>,
) -> Result<HarnessRun, Box<dyn std::error::Error>> {
    let overrides = StartupOverrides {
        geometry: ScenarioGeometryOverrides {
            size_scale,
            fill_ratio: 1.0,
        },
        source_water_profile_id: Some("moderate".to_string()),
        substrate_preset: Some(StartupSubstratePreset::InertSand),
        plant_selection: Some(StartupPlantSelection::BothGuilds),
        filter_enabled: Some(true),
        filter_media_area_cm2,
        heater_preset: Some(StartupHeaterPreset::Celsius25),
        aeration_enabled: Some(true),
        initial_adult_shrimp_count: Some(proportional_startup_adult_count(size_scale)),
        ..StartupOverrides::default()
    };
    let mut state = tank_scenarios::seeded_state_with_full_overrides(
        SimSeed(seed),
        "medium_planted",
        overrides,
    )?;
    state.water.ammonia_total_mg_n_total = TAN_CHALLENGE_MG_N_PER_L * state.water_volume_l();
    state.reseed_stability_tracker();
    Ok(HarnessRun::from_state(SimSeed(seed), "medium_planted", state).with_artifact_label(label))
}

fn collect_stocked_metrics(
    seed: u64,
    size_scale: f64,
    label: &str,
    filter_media_area_cm2: Option<f64>,
) -> Result<ScalingMetrics, Box<dyn std::error::Error>> {
    let mut run = medium_planted_run(seed, size_scale, label, filter_media_area_cm2)?;
    run.enable_instrumentation();

    let initial = run.snapshot();
    let gross_volume_l = BASE_MEDIUM_GROSS_VOLUME_L * size_scale.powi(3);
    let expected_count = proportional_startup_adult_count(size_scale);
    assert_eq!(
        initial.adult_shrimp_count, expected_count,
        "{label}: parity harness should use the explicit proportional startup count"
    );
    let density = initial.adult_shrimp_count as f64 / initial.water_volume_l;
    assert!(
        (0.15..=0.22).contains(&density),
        "{label}: proportional startup density should stay conservative at ~0.19 adults/L, got {density:.3} adults/L"
    );

    let mut observations = vec![HourlyObservation {
        hour: 0,
        tan_mg_n_per_l: initial.tan_mg_n_per_l,
        nitrite_mg_n_per_l: initial.nitrite_mg_n_per_l,
        do_mg_l: initial.do_mg_l,
        nitrate_mg_n_per_l: initial.nitrate_mg_n_per_l,
        temperature_c: initial.water_temp_c,
    }];

    // Keep per-adult feed constant so geometry comparisons do not inject an
    // extra size-dependent nitrogen load on top of the stocking baseline.
    let daily_feed_g = initial.adult_shrimp_count as f64 * FEED_GRAMS_PER_ADULT_PER_DAY;
    assert!(
        daily_feed_g > 0.0,
        "{label}: stocked baseline should have shrimp to feed"
    );

    for hour in 0..STOCKED_DURATION_HOURS {
        if hour % 24 == 0 {
            run.apply_action(PlayerAction::Feed {
                grams: daily_feed_g,
            })?;
        }
        run.step_hours(1)?;
        let snap = run.snapshot();
        observations.push(HourlyObservation {
            hour: hour + 1,
            tan_mg_n_per_l: snap.tan_mg_n_per_l,
            nitrite_mg_n_per_l: snap.nitrite_mg_n_per_l,
            do_mg_l: snap.do_mg_l,
            nitrate_mg_n_per_l: snap.nitrate_mg_n_per_l,
            temperature_c: snap.water_temp_c,
        });
    }

    let final_maturity = run.snapshot().biofilter_maturity_index;
    let metrics = ScalingMetrics::from_observations(
        label,
        gross_volume_l,
        initial.water_volume_l,
        initial.adult_shrimp_count,
        &observations,
    );

    run.assert_envelope(
        &format!("{label}_final_envelope"),
        &Envelope::default()
            .temperature_c(23.0, 26.0)
            .do_min(6.5)
            .tan_mg_n_per_l(0.0, 8.0)
            .nitrite_mg_n_per_l(0.0, 5.0)
            .plant_biomass_g(1.0, 400.0),
    );
    run.finish()?;

    if filter_media_area_cm2.is_none() {
        // The pre-challenge ceiling was 0.25 mg N/L. The new dose is 0.75 mg N/L,
        // and the stocked arms should clear it without overshooting.
        assert!(
            metrics.peak_tan_mg_n_per_l <= TAN_CHALLENGE_MG_N_PER_L,
            "{label}: post-start TAN exceeded the challenge dose; {metrics:?}"
        );
        assert!(
            final_maturity >= 0.03,
            "{label}: final biofilter maturity {final_maturity:.6} is below 0.03"
        );
        assert!(
            metrics.cycling_completion_hours.is_some(),
            "{label}: TAN challenge must clear with nitrate production; {metrics:?}"
        );
    }
    eprintln!("{metrics:?}, final maturity {final_maturity:.6}");

    Ok(metrics)
}

fn assert_pair_within_fraction(label: &str, lhs: f64, rhs: f64, tolerance: f64) {
    let scale = lhs.abs().max(rhs.abs()).max(1e-9);
    let fraction = (lhs - rhs).abs() / scale;
    assert!(
        fraction <= tolerance,
        "{label}: values should stay within {:.0}% (lhs={lhs:.4}, rhs={rhs:.4}, fraction={:.2}%)",
        tolerance * 100.0,
        fraction * 100.0
    );
}

fn assert_group_within_fraction(label: &str, values: &[f64], tolerance: f64) {
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let scale = max.abs().max(1e-9);
    let fraction = (max - min).abs() / scale;
    assert!(
        fraction <= tolerance,
        "{label}: values should stay within {:.0}% across the group (values={values:?}, fraction={:.2}%)",
        tolerance * 100.0,
        fraction * 100.0
    );
}

#[test]
fn geometry_1x_vs_2x_stocked_metrics_stay_within_current_scaling_band(
) -> Result<(), Box<dyn std::error::Error>> {
    let metrics_1x = collect_stocked_metrics(42, 1.0, "geom_scale_1x", None)?;
    let metrics_2x = collect_stocked_metrics(42, 2.0, "geom_scale_2x", None)?;

    assert_pair_within_fraction(
        "1x vs 2x cycle timeline",
        metrics_1x.scaled_clearance_hours(),
        metrics_2x.scaled_clearance_hours(),
        PARITY_TOLERANCE,
    );
    assert_pair_within_fraction(
        "1x vs 2x peak TAN",
        metrics_1x.peak_tan_mg_n_per_l,
        metrics_2x.peak_tan_mg_n_per_l,
        CONCENTRATION_PARITY_TOLERANCE,
    );
    assert_pair_within_fraction(
        "1x vs 2x DO range",
        metrics_1x.do_range_mg_l(),
        metrics_2x.do_range_mg_l(),
        CONCENTRATION_PARITY_TOLERANCE,
    );
    assert_pair_within_fraction(
        "1x vs 2x final temperature",
        metrics_1x.final_temperature_c,
        metrics_2x.final_temperature_c,
        PARITY_TOLERANCE,
    );

    Ok(())
}

#[test]
fn mismatched_filter_shows_worse_cycling_than_auto_scaled() -> Result<(), Box<dyn std::error::Error>>
{
    let auto = collect_stocked_metrics(99, 2.0, "mismatch_auto", None)?;
    let tiny = collect_stocked_metrics(99, 2.0, "mismatch_tiny_filter", Some(200.0))?;

    assert!(
        tiny.peak_nitrite_mg_n_per_l > auto.peak_nitrite_mg_n_per_l,
        "tiny filter should reach a higher nitrite peak: auto={auto:?}, tiny={tiny:?}"
    );
    // The non-filter inoculum can still clear the dose, but takes much longer.
    assert!(
        tiny.cycling_completion_hours.unwrap_or(STOCKED_DURATION_HOURS)
            >= 2 * auto.cycling_completion_hours.unwrap(),
        "tiny filter should take at least twice as long to clear the dose: auto={auto:?}, tiny={tiny:?}"
    );
    assert!(
        tiny.final_nitrite_mg_n_per_l > auto.final_nitrite_mg_n_per_l * 1.5,
        "tiny filter should retain materially more nitrite by the end of the run: auto={auto:?}, tiny={tiny:?}"
    );

    Ok(())
}

#[test]
fn nano_vs_standard_vs_large_stocked_runs_stay_within_current_scaling_band(
) -> Result<(), Box<dyn std::error::Error>> {
    let configs = [
        ("small_20l", (20.0_f64 / 57.6).cbrt()),
        ("standard_60l", 1.0),
        ("large_200l", (200.0_f64 / 57.6).cbrt()),
    ];

    let mut metrics = Vec::new();
    for (label, size_scale) in configs {
        metrics.push(collect_stocked_metrics(77, size_scale, label, None)?);
    }

    let cycle_hours = metrics
        .iter()
        .map(ScalingMetrics::scaled_clearance_hours)
        .collect::<Vec<_>>();
    let tan_peaks = metrics
        .iter()
        .map(|metric| metric.peak_tan_mg_n_per_l)
        .collect::<Vec<_>>();
    assert_group_within_fraction(
        "20L/60L/200L peak TAN",
        &tan_peaks,
        CONCENTRATION_PARITY_TOLERANCE,
    );
    let do_ranges = metrics
        .iter()
        .map(ScalingMetrics::do_range_mg_l)
        .collect::<Vec<_>>();

    assert_group_within_fraction(
        "20L/60L/200L cycle timeline",
        &cycle_hours,
        PARITY_TOLERANCE,
    );
    assert_group_within_fraction(
        "20L/60L/200L DO range",
        &do_ranges,
        CONCENTRATION_PARITY_TOLERANCE,
    );

    for metric in metrics {
        assert!(
            metric.cycling_completion_hours.is_some(),
            "{}: stocked run should report a cycle-timeline crossing, metrics={metric:?}",
            metric.label
        );
        assert!(
            metric.adult_shrimp_count > 0
                && metric.net_volume_l > 0.0
                && metric.gross_volume_l > 0.0,
            "{}: metrics should capture a real stocked run, metrics={metric:?}",
            metric.label
        );
    }

    Ok(())
}
