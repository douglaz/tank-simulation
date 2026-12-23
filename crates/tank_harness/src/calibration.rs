//! Calibration report workflow for comparing simulated outputs to target envelopes.
//!
//! Builds on the shared regression harness ([`HarnessRun`]) to produce structured,
//! machine-readable reports with pass/marginal/fail classification at each checkpoint.
//!
//! # Marginal classification
//!
//! A value is **marginal** when it lies within the envelope but within 10% of the
//! range width from either boundary. This early warning identifies parameters that
//! are close to failing without blocking CI.
//!
//! # Example
//!
//! ```rust
//! use tank_core::SimSeed;
//! use tank_harness::{Envelope, HarnessRun};
//! use tank_harness::calibration::{CalibrationRun, CalibrationReport};
//!
//! let run = HarnessRun::new(SimSeed(42), "medium_planted")?;
//! let mut cal = CalibrationRun::new(run, "default_params");
//! cal.enable_instrumentation();
//! cal.step_hours(168)?;
//! cal.check_envelope("week_1", &Envelope::default().ph(6.5, 8.5));
//! let row = cal.finish();
//! let report = CalibrationReport::from_rows("default_params", vec![row]);
//! println!("{}", serde_json::to_string_pretty(&report).unwrap());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{artifacts, Envelope, HarnessError, HarnessRun};
use tank_core::{PlayerAction, SimulationEngine, TankSnapshot};

/// Marginal threshold as a fraction of the envelope range width.
const MARGINAL_FRACTION: f64 = 0.10;

// ---------------------------------------------------------------------------
// CheckStatus
// ---------------------------------------------------------------------------

/// Classification for a field, checkpoint, or scenario.
///
/// Ordered by severity: Pass < Marginal < Fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Pass,
    Marginal,
    Fail,
}

impl CheckStatus {
    /// Return the more severe of two statuses.
    pub fn worst(self, other: Self) -> Self {
        self.max(other)
    }
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pass => write!(f, "pass"),
            Self::Marginal => write!(f, "marginal"),
            Self::Fail => write!(f, "fail"),
        }
    }
}

/// Confidence tier for a validation scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationConfidence {
    High,
    Medium,
    Low,
}

impl fmt::Display for ValidationConfidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::High => write!(f, "high"),
            Self::Medium => write!(f, "medium"),
            Self::Low => write!(f, "low"),
        }
    }
}

/// Scientific maturity marker for a validation scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceStatus {
    ValidatedDirectionally,
    StillHeuristic,
}

impl fmt::Display for ProvenanceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ValidatedDirectionally => write!(f, "validated directionally"),
            Self::StillHeuristic => write!(f, "still heuristic"),
        }
    }
}

// ---------------------------------------------------------------------------
// FieldCheck
// ---------------------------------------------------------------------------

/// Result of checking a single field against its envelope bounds.
/// Result of checking a single field against its envelope bounds.
///
/// Bounds use `Option<f64>`: `None` means unbounded (e.g., `do_min` has no
/// upper bound). `observed` is `None` when the snapshot value was non-finite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldCheck {
    pub field: String,
    /// Observed value from the snapshot. `None` if non-finite (NaN/Inf).
    pub observed: Option<f64>,
    /// Lower envelope bound. `None` if unbounded.
    pub envelope_min: Option<f64>,
    /// Upper envelope bound. `None` if unbounded.
    pub envelope_max: Option<f64>,
    pub status: CheckStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

// ---------------------------------------------------------------------------
// CheckpointRow
// ---------------------------------------------------------------------------

/// Calibration result for a single checkpoint within a scenario run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointRow {
    pub label: String,
    pub day: u32,
    pub hour: u8,
    pub checkpoint_hours: u32,
    pub status: CheckStatus,
    pub fields: Vec<FieldCheck>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact_path: Option<String>,
}

/// Labeled artifact link for a scenario report row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioArtifact {
    pub label: String,
    pub path: String,
}

// ---------------------------------------------------------------------------
// ScenarioRow
// ---------------------------------------------------------------------------

/// Calibration result for a single scenario run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioRow {
    pub scenario_id: String,
    pub scenario_name: String,
    pub seed: u64,
    pub parameter_variant: String,
    pub domain: String,
    pub confidence: ValidationConfidence,
    pub provenance_status: ProvenanceStatus,
    pub status: CheckStatus,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub observed_summary: String,
    pub checkpoints: Vec<CheckpointRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact_path: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<ScenarioArtifact>,
}

impl FieldCheck {
    /// Record an observed value without scoring it against an envelope.
    pub fn observed_only(field: impl Into<String>, observed: f64) -> Self {
        Self {
            field: field.into(),
            observed: finite_or_none(observed),
            envelope_min: None,
            envelope_max: None,
            status: CheckStatus::Pass,
            detail: None,
        }
    }
}

impl CheckpointRow {
    /// Build a checkpoint row from explicit field checks.
    pub fn from_fields(
        label: impl Into<String>,
        day: u32,
        hour: u8,
        fields: Vec<FieldCheck>,
        artifact_path: Option<String>,
    ) -> Self {
        let status = overall_status(fields.iter().map(|field| field.status));
        Self {
            label: label.into(),
            day,
            hour,
            checkpoint_hours: day * 24 + u32::from(hour),
            status,
            fields,
            artifact_path,
        }
    }
}

impl ScenarioRow {
    /// Construct a fully-populated scenario row from checkpoint data.
    #[allow(clippy::too_many_arguments)]
    pub fn from_checkpoints(
        scenario_id: impl Into<String>,
        scenario_name: impl Into<String>,
        seed: u64,
        parameter_variant: impl Into<String>,
        domain: impl Into<String>,
        confidence: ValidationConfidence,
        provenance_status: ProvenanceStatus,
        checkpoints: Vec<CheckpointRow>,
        observed_summary: impl Into<String>,
        artifacts: Vec<ScenarioArtifact>,
    ) -> Self {
        let status = overall_status(checkpoints.iter().map(|checkpoint| checkpoint.status));
        let artifact_path = artifacts.first().map(|artifact| artifact.path.clone());
        Self {
            scenario_id: scenario_id.into(),
            scenario_name: scenario_name.into(),
            seed,
            parameter_variant: parameter_variant.into(),
            domain: domain.into(),
            confidence,
            provenance_status,
            status,
            observed_summary: observed_summary.into(),
            checkpoints,
            artifact_path,
            artifacts,
        }
    }
}

/// Paths written by [`CalibrationReport::write_bundle`].
#[derive(Debug, Clone)]
pub struct CalibrationReportArtifacts {
    pub report_json: PathBuf,
    pub summary_txt: PathBuf,
}

/// Paths written by [`ComparisonReport::write_bundle`].
#[derive(Debug, Clone)]
pub struct ComparisonReportArtifacts {
    pub comparison_json: PathBuf,
    pub comparison_txt: PathBuf,
}

// ---------------------------------------------------------------------------
// ReportSummary
// ---------------------------------------------------------------------------

/// Aggregate status counts for a calibration report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub total: usize,
    pub passed: usize,
    pub marginal: usize,
    pub failed: usize,
}

// ---------------------------------------------------------------------------
// CalibrationReport
// ---------------------------------------------------------------------------

/// Full calibration report across multiple scenario runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationReport {
    pub generated_at: String,
    pub parameter_set: String,
    pub summary: ReportSummary,
    pub scenarios: Vec<ScenarioRow>,
}

impl CalibrationReport {
    /// Build a report from completed scenario rows.
    pub fn from_rows(parameter_set: impl Into<String>, scenarios: Vec<ScenarioRow>) -> Self {
        let summary = ReportSummary {
            total: scenarios.len(),
            passed: scenarios
                .iter()
                .filter(|r| r.status == CheckStatus::Pass)
                .count(),
            marginal: scenarios
                .iter()
                .filter(|r| r.status == CheckStatus::Marginal)
                .count(),
            failed: scenarios
                .iter()
                .filter(|r| r.status == CheckStatus::Fail)
                .count(),
        };
        Self {
            generated_at: now_iso8601(),
            parameter_set: parameter_set.into(),
            summary,
            scenarios,
        }
    }

    /// Compare this report to another, returning scenario status changes and
    /// checkpoint field rating changes.
    ///
    /// Matches scenarios by `scenario_id`, checkpoints by `label` (and hour when
    /// the label repeats) and fields by name. Entries that still share a key pair
    /// in order. Entries missing from either report are left out of the diff.
    pub fn compare(&self, other: &CalibrationReport) -> ComparisonReport {
        let mut changes = Vec::new();
        let mut field_changes = Vec::new();
        for (_, row_before, row_after) in
            pair_by_key(&self.scenarios, &other.scenarios, |row| &row.scenario_id)
        {
            if row_before.status != row_after.status {
                changes.push(StatusChange {
                    scenario_id: row_before.scenario_id.clone(),
                    before: row_before.status,
                    after: row_after.status,
                });
            }
            field_changes.extend(field_rating_changes(row_before, row_after));
        }
        ComparisonReport {
            before_parameter_set: self.parameter_set.clone(),
            after_parameter_set: other.parameter_set.clone(),
            changes,
            field_changes,
        }
    }

    /// Render a concise, review-oriented text summary.
    pub fn render_text_summary(&self) -> String {
        let mut out = String::new();
        out.push_str("============================================================\n");
        out.push_str("  CALIBRATION REPORT — Tank Simulator\n");
        out.push_str("============================================================\n");
        out.push_str(&format!("Generated: {}\n", self.generated_at));
        out.push_str(&format!("Parameter set: {}\n", self.parameter_set));
        out.push_str(&format!(
            "Summary: total={} pass={} marginal={} fail={}\n\n",
            self.summary.total, self.summary.passed, self.summary.marginal, self.summary.failed
        ));

        for scenario in &self.scenarios {
            out.push_str(&format!(
                "[{}] {} ({})\n",
                scenario.status, scenario.scenario_name, scenario.scenario_id
            ));
            out.push_str(&format!(
                "  Domain: {} | Confidence: {} | Provenance: {}\n",
                scenario.domain, scenario.confidence, scenario.provenance_status
            ));
            out.push_str(&format!(
                "  Seed: {} | Variant: {}\n",
                scenario.seed, scenario.parameter_variant
            ));
            if !scenario.observed_summary.is_empty() {
                out.push_str(&format!("  Observed: {}\n", scenario.observed_summary));
            }
            if !scenario.checkpoints.is_empty() {
                out.push_str("  Checkpoints:\n");
                for checkpoint in &scenario.checkpoints {
                    out.push_str(&format!(
                        "    - {} @ {}h [{}] {}\n",
                        checkpoint.label,
                        checkpoint.checkpoint_hours,
                        checkpoint.status,
                        summarize_fields(&checkpoint.fields)
                    ));
                    if let Some(path) = &checkpoint.artifact_path {
                        out.push_str(&format!("      artifact: {path}\n"));
                    }
                }
            }
            if !scenario.artifacts.is_empty() {
                out.push_str("  Artifacts:\n");
                for artifact in &scenario.artifacts {
                    out.push_str(&format!("    - {}: {}\n", artifact.label, artifact.path));
                }
            }
            out.push('\n');
        }

        out
    }

    /// Persist both the JSON report and a human-readable summary.
    pub fn write_bundle<P: AsRef<Path>>(
        &self,
        output_dir: P,
    ) -> Result<CalibrationReportArtifacts, std::io::Error> {
        let output_dir = output_dir.as_ref();
        std::fs::create_dir_all(output_dir)?;

        let report_json = output_dir.join("calibration_report.json");
        let summary_txt = output_dir.join("calibration_summary.txt");
        artifacts::write(&summary_txt, self.render_text_summary())?;
        write_pretty_json(&report_json, self)?;

        Ok(CalibrationReportArtifacts {
            report_json,
            summary_txt,
        })
    }
}

// ---------------------------------------------------------------------------
// ComparisonReport
// ---------------------------------------------------------------------------

/// Diff between two calibration reports highlighting status and rating changes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonReport {
    pub before_parameter_set: String,
    pub after_parameter_set: String,
    pub changes: Vec<StatusChange>,
    #[serde(default)]
    pub field_changes: Vec<FieldRatingChange>,
}

impl ComparisonReport {
    /// Render a concise summary of status and rating changes between runs.
    pub fn render_text_summary(&self) -> String {
        let mut out = String::new();
        out.push_str("============================================================\n");
        out.push_str("  CALIBRATION COMPARISON\n");
        out.push_str("============================================================\n");
        out.push_str(&format!(
            "Before: {} | After: {}\n",
            self.before_parameter_set, self.after_parameter_set
        ));
        if self.changes.is_empty() && self.field_changes.is_empty() {
            out.push_str("No status changes.\n");
            return out;
        }
        for change in &self.changes {
            out.push_str(&format!(
                "- {}: {} -> {}\n",
                change.scenario_id, change.before, change.after
            ));
        }
        if !self.field_changes.is_empty() {
            out.push_str("Checkpoint rating changes:\n");
        }
        for change in &self.field_changes {
            out.push_str(&format!(
                "- {} {} {}: {} -> {} ({} -> {})\n",
                change.scenario_id,
                change.checkpoint,
                change.field,
                change.before,
                change.after,
                format_observed(change.observed_before),
                format_observed(change.observed_after)
            ));
        }
        out
    }

    /// Persist both JSON and text summaries for a comparison run.
    pub fn write_bundle<P: AsRef<Path>>(
        &self,
        output_dir: P,
    ) -> Result<ComparisonReportArtifacts, std::io::Error> {
        let output_dir = output_dir.as_ref();
        std::fs::create_dir_all(output_dir)?;

        let comparison_json = output_dir.join("calibration_comparison.json");
        let comparison_txt = output_dir.join("calibration_comparison.txt");
        write_pretty_json(&comparison_json, self)?;
        artifacts::write(&comparison_txt, self.render_text_summary())?;

        Ok(ComparisonReportArtifacts {
            comparison_json,
            comparison_txt,
        })
    }
}

/// A single scenario's status change between two calibration runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusChange {
    pub scenario_id: String,
    pub before: CheckStatus,
    pub after: CheckStatus,
}

/// A checkpoint field's rating change between two calibration runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldRatingChange {
    pub scenario_id: String,
    /// Checkpoint label. A repeated label adds the hour (`sample @ 48h`), and
    /// later checkpoints at the same hour add their position (`sample @ 48h #2`).
    pub checkpoint: String,
    pub field: String,
    pub before: CheckStatus,
    pub after: CheckStatus,
    /// Observed values. `None` if non-finite (NaN/Inf).
    pub observed_before: Option<f64>,
    pub observed_after: Option<f64>,
}

/// Pair items that have the same key and the same position among equal keys.
/// Each pair starts with that position, counted from zero.
fn pair_by_key<'a, T, K: PartialEq>(
    before: &'a [T],
    after: &'a [T],
    key: impl Fn(&'a T) -> K,
) -> Vec<(usize, &'a T, &'a T)> {
    let mut pairs = Vec::new();
    for (index, item) in before.iter().enumerate() {
        let same_key = |other: &&'a T| key(other) == key(item);
        let position = before[..index].iter().filter(same_key).count();
        if let Some(matched) = after.iter().filter(same_key).nth(position) {
            pairs.push((position, item, matched));
        }
    }
    pairs
}

fn field_rating_changes(before: &ScenarioRow, after: &ScenarioRow) -> Vec<FieldRatingChange> {
    let repeats = |label: &str| {
        [before, after].iter().any(|row| {
            let same_label = row.checkpoints.iter().filter(|point| point.label == label);
            same_label.count() > 1
        })
    };
    let hour = |point: &CheckpointRow| repeats(&point.label).then_some(point.checkpoint_hours);

    let mut changes = Vec::new();
    for (position, point_before, point_after) in
        pair_by_key(&before.checkpoints, &after.checkpoints, |point| {
            (&point.label, hour(point))
        })
    {
        let mut checkpoint = point_before.label.clone();
        if let Some(hour) = hour(point_before) {
            checkpoint += &format!(" @ {hour}h");
        }
        if position > 0 {
            checkpoint += &format!(" #{}", position + 1);
        }
        for (_, field_before, field_after) in
            pair_by_key(&point_before.fields, &point_after.fields, |field| {
                &field.field
            })
        {
            if field_before.status != field_after.status {
                changes.push(FieldRatingChange {
                    scenario_id: before.scenario_id.clone(),
                    checkpoint: checkpoint.clone(),
                    field: field_before.field.clone(),
                    before: field_before.status,
                    after: field_after.status,
                    observed_before: field_before.observed,
                    observed_after: field_after.observed,
                });
            }
        }
    }
    changes
}

// ---------------------------------------------------------------------------
// CalibrationRun
// ---------------------------------------------------------------------------

/// Wraps a [`HarnessRun`] to produce calibration rows with marginal classification.
///
/// Uses the shared regression harness for scenario execution, checkpoint capture,
/// and artifact packaging. Adds per-field marginal detection (within 10% of
/// envelope boundary) as a calibration-specific overlay.
pub struct CalibrationRun {
    inner: HarnessRun,
    parameter_variant: String,
    checkpoint_rows: Vec<CheckpointRow>,
    scenario_name: String,
    domain: String,
    confidence: ValidationConfidence,
    provenance_status: ProvenanceStatus,
}

impl CalibrationRun {
    /// Wrap an existing harness run for calibration reporting.
    pub fn new(inner: HarnessRun, parameter_variant: impl Into<String>) -> Self {
        Self {
            inner,
            parameter_variant: parameter_variant.into(),
            checkpoint_rows: Vec::new(),
            scenario_name: String::new(),
            domain: String::new(),
            confidence: ValidationConfidence::High,
            provenance_status: ProvenanceStatus::ValidatedDirectionally,
        }
    }

    /// Set scenario metadata that will be carried into the finished [`ScenarioRow`].
    ///
    /// Without this call, `finish()` populates these fields with empty defaults.
    pub fn with_metadata(
        mut self,
        scenario_name: impl Into<String>,
        domain: impl Into<String>,
        confidence: ValidationConfidence,
        provenance_status: ProvenanceStatus,
    ) -> Self {
        self.scenario_name = scenario_name.into();
        self.domain = domain.into();
        self.confidence = confidence;
        self.provenance_status = provenance_status;
        self
    }

    /// Access the underlying harness run.
    pub fn inner(&self) -> &HarnessRun {
        &self.inner
    }

    /// Mutable access to the underlying harness run.
    pub fn inner_mut(&mut self) -> &mut HarnessRun {
        &mut self.inner
    }

    /// Enable budget tracking and tracing instrumentation.
    pub fn enable_instrumentation(&mut self) {
        self.inner.enable_instrumentation();
    }

    /// Step the simulation forward by the given number of hours.
    pub fn step_hours(&mut self, hours: u32) -> Result<(), HarnessError> {
        self.inner.step_hours(hours)
    }

    /// Apply a player action.
    pub fn apply_action(&mut self, action: PlayerAction) -> Result<(), HarnessError> {
        self.inner.apply_action(action)
    }

    /// Check the current snapshot against an envelope with marginal classification.
    ///
    /// Records a checkpoint in the underlying harness for artifact capture.
    /// Failed fields are also recorded as harness failures so they appear in
    /// the standard `assertion_summary.txt` artifact.
    pub fn check_envelope(&mut self, label: &str, envelope: &Envelope) {
        let snap = self.inner.snapshot();
        let state = self.inner.engine().full_state();
        let day = state.environment.day;
        let hour = state.environment.hour_of_day;

        let mut fields = check_classified(&snap, envelope);
        if let Some(detail) = crate::carbonate_ceiling_violation(state, &snap, envelope) {
            // pH is the first field whenever the envelope constrains it.
            fields[0].status = CheckStatus::Fail;
            fields[0].detail = Some(detail);
        }
        let status = overall_status(fields.iter().map(|f| f.status));

        // Record checkpoint in harness for artifact capture.
        self.inner.checkpoint(label);

        // Record failures in harness for assertion_summary.txt.
        for field in &fields {
            if field.status == CheckStatus::Fail {
                if let Some(detail) = &field.detail {
                    self.inner.record_failure(label, detail);
                }
            }
        }

        self.checkpoint_rows.push(CheckpointRow {
            label: label.to_owned(),
            day,
            hour,
            checkpoint_hours: day * 24 + u32::from(hour),
            status,
            fields,
            artifact_path: None,
        });
    }

    /// Finish the run and produce a [`ScenarioRow`].
    ///
    /// Persists artifacts for non-passing scenarios, then consumes the
    /// underlying harness run. Any failures accumulated directly on the shared
    /// [`HarnessRun`] override the checkpoint-derived scenario status.
    pub fn finish(self) -> ScenarioRow {
        let Self {
            inner,
            parameter_variant,
            mut checkpoint_rows,
            scenario_name,
            domain,
            confidence,
            provenance_status,
        } = self;

        let scenario_id = inner.scenario_id().to_owned();
        let seed = inner.seed().0;
        let checkpoint_status = overall_status(checkpoint_rows.iter().map(|c| c.status));
        // Consume the harness (verbose trace dump, cleanup) and escalate the
        // scenario if the shared harness accumulated failures outside envelope
        // checkpoints (for example via `inner_mut().assert_snapshot()`).
        let (finish_result, artifact_path) =
            inner.finish_with_artifacts(checkpoint_status != CheckStatus::Pass);
        let artifact_path = artifact_path.map(|path| path.display().to_string());
        for checkpoint in &mut checkpoint_rows {
            if checkpoint.status != CheckStatus::Pass {
                checkpoint.artifact_path.clone_from(&artifact_path);
            }
        }
        let overall_status = if finish_result.is_err() {
            CheckStatus::Fail
        } else {
            checkpoint_status
        };

        let artifacts = match &artifact_path {
            Some(path) => vec![ScenarioArtifact {
                label: "harness".to_owned(),
                path: path.clone(),
            }],
            None => Vec::new(),
        };

        ScenarioRow {
            scenario_id,
            scenario_name,
            seed,
            parameter_variant,
            domain,
            confidence,
            provenance_status,
            status: overall_status,
            observed_summary: String::new(),
            checkpoints: checkpoint_rows,
            artifact_path,
            artifacts,
        }
    }
}

// ---------------------------------------------------------------------------
// Classified envelope check
// ---------------------------------------------------------------------------

/// Check a snapshot against an envelope with per-field classification.
///
/// Returns a [`FieldCheck`] for each constrained field in the envelope.
/// Pass: comfortably within bounds. Marginal: within 10% of boundary.
/// Fail: outside bounds or non-finite.
pub fn check_classified(snap: &TankSnapshot, envelope: &Envelope) -> Vec<FieldCheck> {
    let mut checks = Vec::new();

    if let Some((min, max)) = envelope.ph_bounds {
        checks.push(classify_f64("ph", snap.ph, min, max));
    }
    if let Some((min, max)) = envelope.temperature_c_bounds {
        checks.push(classify_f64("temperature_c", snap.water_temp_c, min, max));
    }
    if let Some((min, max)) = envelope.tan_mg_n_per_l_bounds {
        checks.push(classify_f64(
            "tan_mg_n_per_l",
            snap.tan_mg_n_per_l,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.nitrite_mg_n_per_l_bounds {
        checks.push(classify_f64(
            "nitrite_mg_n_per_l",
            snap.nitrite_mg_n_per_l,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.nitrate_mg_n_per_l_bounds {
        checks.push(classify_f64(
            "nitrate_mg_n_per_l",
            snap.nitrate_mg_n_per_l,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.do_mg_l_bounds {
        checks.push(classify_f64("do_mg_l", snap.do_mg_l, min, max));
    }
    if let Some((min, max)) = envelope.shrimp_count_bounds {
        checks.push(classify_u32(
            "shrimp_count",
            snap.total_shrimp_count,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.juveniles_count_bounds {
        checks.push(classify_u32(
            "juveniles_count",
            snap.juveniles_count,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.berried_females_count_bounds {
        checks.push(classify_u32(
            "berried_females_count",
            snap.berried_females_count,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.shrimp_reproductive_readiness_bounds {
        checks.push(classify_f64(
            "shrimp_reproductive_readiness",
            snap.shrimp_reproductive_readiness,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.plant_biomass_g_bounds {
        checks.push(classify_f64(
            "plant_biomass_g",
            snap.total_plant_biomass_g,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.algae_nuisance_bounds {
        checks.push(classify_f64(
            "algae_nuisance",
            snap.algae_nuisance_index,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.biofilter_maturity_bounds {
        checks.push(classify_f64(
            "biofilter_maturity",
            snap.biofilter_maturity_index,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.fast_stem_biomass_g_bounds {
        checks.push(classify_f64(
            "fast_stem_biomass_g",
            snap.fast_stem_biomass_g,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.periphyton_biomass_g_bounds {
        checks.push(classify_f64(
            "periphyton_biomass_g",
            snap.periphyton_biomass_g,
            min,
            max,
        ));
    }
    if let Some((min, max)) = envelope.kh_d_bounds {
        checks.push(classify_f64("kh_d", snap.kh_d, min, max));
    }
    if let Some((min, max)) = envelope.dic_mg_c_per_l_bounds {
        checks.push(classify_f64(
            "dic_mg_c_per_l",
            snap.dissolved_inorganic_carbon_mg_c_per_l,
            min,
            max,
        ));
    }

    checks
}

/// Classify a floating-point observation against explicit bounds.
pub fn classify_field_f64(field: &str, observed: f64, min: f64, max: f64) -> FieldCheck {
    classify_f64(field, observed, min, max)
}

/// Classify an integer observation against explicit bounds.
pub fn classify_field_u32(field: &str, observed: u32, min: u32, max: u32) -> FieldCheck {
    classify_u32(field, observed, min, max)
}

// ---------------------------------------------------------------------------
// Classification helpers
// ---------------------------------------------------------------------------

fn finite_or_none(v: f64) -> Option<f64> {
    if v.is_finite() {
        Some(v)
    } else {
        None
    }
}

fn classify_f64(field: &str, value: f64, min: f64, max: f64) -> FieldCheck {
    let envelope_min = finite_or_none(min);
    let envelope_max = finite_or_none(max);

    if !value.is_finite() {
        return FieldCheck {
            field: field.to_owned(),
            observed: None,
            envelope_min,
            envelope_max,
            status: CheckStatus::Fail,
            detail: Some(format!("{field} is non-finite")),
        };
    }

    if value < min || value > max {
        return FieldCheck {
            field: field.to_owned(),
            observed: Some(value),
            envelope_min,
            envelope_max,
            status: CheckStatus::Fail,
            detail: Some(format!("{field} {value:.4} outside [{min:.4}, {max:.4}]")),
        };
    }

    let margin = marginal_width(min, max);
    // A zero lower bound on dissolved nitrogen enforces a physical floor.
    // Clearance near zero is expected and has no low-side warning margin.
    let nitrogen_floor = min == 0.0
        && matches!(
            field,
            "tan_mg_n_per_l" | "nitrite_mg_n_per_l" | "nitrate_mg_n_per_l"
        );
    let near_lower = !nitrogen_floor && value - min < margin;
    let near_upper = max - value < margin;

    if near_lower || near_upper {
        FieldCheck {
            field: field.to_owned(),
            observed: Some(value),
            envelope_min,
            envelope_max,
            status: CheckStatus::Marginal,
            detail: Some(format!(
                "{field} {value:.4} within 10% of envelope boundary"
            )),
        }
    } else {
        FieldCheck {
            field: field.to_owned(),
            observed: Some(value),
            envelope_min,
            envelope_max,
            status: CheckStatus::Pass,
            detail: None,
        }
    }
}

fn classify_u32(field: &str, value: u32, min: u32, max: u32) -> FieldCheck {
    classify_f64(field, f64::from(value), f64::from(min), f64::from(max))
}

fn overall_status(statuses: impl IntoIterator<Item = CheckStatus>) -> CheckStatus {
    statuses
        .into_iter()
        .fold(CheckStatus::Pass, CheckStatus::worst)
}

/// Compute the marginal-zone width for a given envelope range.
///
/// Finite ranges: 10% of (max - min).
/// One-sided (infinite max): 10% of |min|, floor 0.1.
/// One-sided (infinite min): 10% of |max|, floor 0.1.
fn marginal_width(min: f64, max: f64) -> f64 {
    if min.is_finite() && max.is_finite() {
        MARGINAL_FRACTION * (max - min)
    } else if max.is_infinite() && min.is_finite() {
        (MARGINAL_FRACTION * min.abs()).max(0.1)
    } else if min.is_infinite() && max.is_finite() {
        (MARGINAL_FRACTION * max.abs()).max(0.1)
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Timestamp helper
// ---------------------------------------------------------------------------

fn now_iso8601() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_epoch_utc(secs)
}

fn format_epoch_utc(epoch_secs: u64) -> String {
    let total_days = (epoch_secs / 86400) as i64;
    let time_of_day = epoch_secs % 86400;
    let hh = time_of_day / 3600;
    let mm = (time_of_day % 3600) / 60;
    let ss = time_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm.
    let z = total_days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

fn summarize_fields(fields: &[FieldCheck]) -> String {
    fields
        .iter()
        .map(|field| {
            let observed = format_observed(field.observed);
            match (field.envelope_min, field.envelope_max) {
                (Some(min), Some(max)) if max.is_finite() => {
                    format!(
                        "{}={} [{}..{}]",
                        field.field,
                        observed,
                        trim_float(min),
                        trim_float(max)
                    )
                }
                (Some(min), None) | (Some(min), Some(_)) => {
                    format!("{}={} [>= {}]", field.field, observed, trim_float(min))
                }
                (None, Some(max)) => {
                    format!("{}={} [<= {}]", field.field, observed, trim_float(max))
                }
                _ => format!("{}={}", field.field, observed),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_observed(observed: Option<f64>) -> String {
    observed.map_or_else(|| "n/a".to_string(), |value| format!("{value:.3}"))
}

fn trim_float(value: f64) -> String {
    let mut text = format!("{value:.3}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

fn write_pretty_json<P: AsRef<Path>, T: Serialize>(
    path: P,
    value: &T,
) -> Result<(), std::io::Error> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|err| std::io::Error::other(err.to_string()))?;
    artifacts::write(path.as_ref(), json)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibration_keeps_its_verdict_when_diagnostics_cannot_be_written() {
        let mut harness = HarnessRun::new(tank_core::SimSeed(37), "nano_cycle")
            .unwrap()
            .with_artifact_label("unwritable-summary");
        std::fs::create_dir_all(harness.artifact_dir().join("assertion_summary.txt")).unwrap();
        harness.record_failure("initial", "example failed assertion");

        let row = CalibrationRun::new(harness, "default").finish();
        assert_eq!(row.status, CheckStatus::Fail);
        assert!(row.artifact_path.is_none());
        assert!(row.artifacts.is_empty());
    }

    /// VS08 with the shipped week two and week four TAN envelopes.
    fn vs08_report(week_2_tan: f64) -> CalibrationReport {
        let checkpoint = |label, day, tan, min, max| {
            let fields = vec![
                classify_field_f64("ph", 7.6, 4.5, 8.5),
                classify_field_f64("tan_mg_n_per_l", tan, min, max),
            ];
            CheckpointRow::from_fields(label, day, 0, fields, None)
        };
        let row = ScenarioRow::from_checkpoints(
            "vs08_stocking_density_crash",
            "Stocking density crash",
            7308,
            "default",
            "shrimp",
            ValidationConfidence::Medium,
            ProvenanceStatus::StillHeuristic,
            vec![
                checkpoint("week_2", 14, week_2_tan, 3.0, 60.0),
                checkpoint("week_4", 28, 7.214, 5.0, 100.0),
            ],
            "",
            vec![],
        );
        CalibrationReport::from_rows("default", vec![row])
    }

    #[test]
    fn comparison_lists_a_rating_change_hidden_by_the_scenario_status() {
        let (before, after) = (vs08_report(8.999), vs08_report(8.089));
        assert_eq!(before.scenarios[0].status, CheckStatus::Marginal);
        assert_eq!(after.scenarios[0].status, CheckStatus::Marginal);

        let comparison = before.compare(&after);
        assert!(comparison.changes.is_empty());
        assert_eq!(comparison.field_changes.len(), 1);
        let text = comparison.render_text_summary();
        assert!(!text.contains("No status changes."), "{text}");
        assert!(
            text.contains(
                "- vs08_stocking_density_crash week_2 tan_mg_n_per_l: \
                 pass -> marginal (8.999 -> 8.089)\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn comparison_without_rating_changes_says_so() {
        // The observation moves and its rating does not.
        let comparison = vs08_report(8.999).compare(&vs08_report(8.9));
        assert!(comparison.changes.is_empty());
        assert!(comparison.field_changes.is_empty());
        let text = comparison.render_text_summary();
        assert!(text.ends_with("No status changes.\n"), "{text}");
    }

    #[test]
    fn comparison_reports_scenario_and_field_changes_together() {
        let before = vs08_report(8.999);
        let after = vs08_report(2.0);
        let text = before.compare(&after).render_text_summary();
        assert!(
            text.contains("- vs08_stocking_density_crash: marginal -> fail\n"),
            "{text}"
        );
        assert!(
            text.contains("week_2 tan_mg_n_per_l: pass -> fail (8.999 -> 2.000)\n"),
            "{text}"
        );
        assert!(!text.contains("No status changes."), "{text}");
    }

    /// One scenario whose checkpoints share a label, from `(day, tan)` pairs.
    fn sampled_report(samples: &[(u32, f64)]) -> CalibrationReport {
        let mut report = vs08_report(8.999);
        report.scenarios[0].checkpoints = samples
            .iter()
            .map(|&(day, tan)| {
                let fields = vec![classify_field_f64("tan_mg_n_per_l", tan, 3.0, 60.0)];
                CheckpointRow::from_fields("sample", day, 0, fields, None)
            })
            .collect();
        report
    }

    #[test]
    fn report_with_repeated_names_does_not_differ_from_itself() {
        // Two hours, then two checkpoints within the second hour.
        let mut report = sampled_report(&[(1, 20.0), (2, 2.0), (2, 20.0)]);
        let failing = report.scenarios[0].checkpoints[1].fields[0].clone();
        report.scenarios[0].checkpoints[0].fields.push(failing);
        let mut rerun = sampled_report(&[(1, 2.0)]).scenarios.remove(0);
        rerun.status = CheckStatus::Fail;
        report.scenarios.push(rerun);

        let comparison = report.compare(&report);
        assert!(comparison.changes.is_empty());
        assert!(comparison.field_changes.is_empty(), "{comparison:?}");
        let text = comparison.render_text_summary();
        assert!(text.ends_with("No status changes.\n"), "{text}");
    }

    #[test]
    fn comparison_names_the_repeated_checkpoint_that_changed() {
        let before = sampled_report(&[(1, 20.0), (2, 20.0), (2, 30.0)]);
        let line = |checkpoint: &str, observed: &str| {
            format!(
                "Checkpoint rating changes:\n- vs08_stocking_density_crash {checkpoint} \
                 tan_mg_n_per_l: pass -> fail ({observed} -> 2.000)\n"
            )
        };
        for (after, expected) in [
            (
                sampled_report(&[(1, 20.0), (2, 2.0), (2, 30.0)]),
                line("sample @ 48h", "20.000"),
            ),
            (
                sampled_report(&[(1, 20.0), (2, 20.0), (2, 2.0)]),
                line("sample @ 48h #2", "30.000"),
            ),
            // A missing first checkpoint does not shift the later ones.
            (
                sampled_report(&[(2, 2.0), (2, 30.0)]),
                line("sample @ 48h", "20.000"),
            ),
        ] {
            let comparison = before.compare(&after);
            assert_eq!(comparison.field_changes.len(), 1, "{comparison:?}");
            let text = comparison.render_text_summary();
            assert!(text.ends_with(&expected), "{text}");
        }
    }

    #[test]
    fn classify_pass_within_bounds() {
        let check = classify_f64("temp", 25.0, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Pass);
        assert!(check.detail.is_none());
    }

    #[test]
    fn classify_fail_below_bounds() {
        let check = classify_f64("temp", 19.0, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Fail);
        assert!(check.detail.is_some());
    }

    #[test]
    fn classify_fail_above_bounds() {
        let check = classify_f64("temp", 31.0, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Fail);
    }

    #[test]
    fn classify_fail_non_finite() {
        let check = classify_f64("temp", f64::NAN, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Fail);
        assert!(check.detail.as_ref().unwrap().contains("non-finite"));
    }

    #[test]
    fn classify_marginal_near_lower_bound() {
        // Range [20, 30], width 10, margin 1.0.
        // Value 20.5 is within margin of lower bound.
        let check = classify_f64("temp", 20.5, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Marginal);
    }

    #[test]
    fn classify_marginal_near_upper_bound() {
        // Range [20, 30], width 10, margin 1.0.
        // Value 29.5 is within margin of upper bound.
        let check = classify_f64("temp", 29.5, 20.0, 30.0);
        assert_eq!(check.status, CheckStatus::Marginal);
    }

    #[test]
    fn classify_marginal_one_sided_lower() {
        // do_min(6.0) => (6.0, inf), margin = 0.6.
        // Value 6.3 is within margin of lower bound.
        let check = classify_f64("do", 6.3, 6.0, f64::INFINITY);
        assert_eq!(check.status, CheckStatus::Marginal);
    }

    #[test]
    fn classify_pass_one_sided_comfortably_above() {
        // do_min(6.0) => (6.0, inf), margin = 0.6.
        // Value 8.0 is well above margin.
        let check = classify_f64("do", 8.0, 6.0, f64::INFINITY);
        assert_eq!(check.status, CheckStatus::Pass);
    }

    #[test]
    fn classify_u32_delegates_correctly() {
        // Range [8, 10], width 2, margin 0.2.
        // Value 8 => 8-8=0 < 0.2 => marginal.
        let check = classify_u32("shrimp", 8, 8, 10);
        assert_eq!(check.status, CheckStatus::Marginal);
    }

    #[test]
    fn marginal_width_finite_range() {
        assert!((marginal_width(20.0, 30.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn marginal_width_infinite_upper() {
        assert!((marginal_width(6.0, f64::INFINITY) - 0.6).abs() < 1e-12);
    }

    #[test]
    fn marginal_width_zero_range() {
        assert!((marginal_width(5.0, 5.0) - 0.0).abs() < 1e-12);
    }

    #[test]
    fn check_status_worst_ordering() {
        assert_eq!(
            CheckStatus::Pass.worst(CheckStatus::Pass),
            CheckStatus::Pass
        );
        assert_eq!(
            CheckStatus::Pass.worst(CheckStatus::Marginal),
            CheckStatus::Marginal
        );
        assert_eq!(
            CheckStatus::Pass.worst(CheckStatus::Fail),
            CheckStatus::Fail
        );
        assert_eq!(
            CheckStatus::Marginal.worst(CheckStatus::Fail),
            CheckStatus::Fail
        );
    }

    #[test]
    fn format_epoch_utc_unix_epoch() {
        assert_eq!(format_epoch_utc(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn format_epoch_utc_known_date() {
        // 2000-01-01T00:00:00Z = 946684800
        assert_eq!(format_epoch_utc(946_684_800), "2000-01-01T00:00:00Z");
    }

    #[test]
    fn check_status_serializes_lowercase() -> Result<(), serde_json::Error> {
        assert_eq!(serde_json::to_string(&CheckStatus::Pass)?, "\"pass\"");
        assert_eq!(
            serde_json::to_string(&CheckStatus::Marginal)?,
            "\"marginal\""
        );
        assert_eq!(serde_json::to_string(&CheckStatus::Fail)?, "\"fail\"");
        Ok(())
    }
}
