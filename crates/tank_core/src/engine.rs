use std::collections::VecDeque;

use crate::{
    invariants::{
        enforce_mutable_invariants, validate_configuration, validate_shells, MAX_EVENT_LOG_ENTRIES,
        MAX_ORGANIC_GRAMS,
    },
    rng::SimSeed,
    systems,
    tracing::{PoolSnapshot, SimTracer, SystemTraceEntry, TickTraceBuilder, Verbosity},
    types::{
        BudgetDelta, BudgetEntry, BudgetLedger, BudgetMetric, BudgetMetricUnit,
        BudgetRecordingKind, BudgetSnapshot, BudgetTotals, ElementBudget, EventCause, EventKind,
        EventSeverity, HabitatKind, OrganicMass, PlayerAction, SimError, SimEvent, TankSnapshot,
        TankState, TickBudgetRecord, Turnover, MAX_QUEUED_ACTIONS, MAX_SHRIMP, MAX_SIMULATION_DAY,
    },
};

use systems::nitrogen_cycle::{step_nitrogen_cycle_with_substeps, NITROGEN_SUBSTEPS};

pub trait SimulationEngine {
    fn apply_action(&mut self, action: PlayerAction) -> Result<(), SimError>;
    fn step_hours(&mut self, hours: u32) -> Result<(), SimError>;
    fn snapshot(&self) -> TankSnapshot;
    fn full_state(&self) -> &TankState;
}

#[derive(Clone)]
struct QueuedProjection {
    actions: usize,
    adults: u32,
    particulate: OrganicMass,
    /// Crumbs and the shells that become some.
    crumbs: OrganicMass,
    /// The tank as earlier trims and wipes leave its plants and its glass, without texts that cost to copy.
    tended: Option<Box<TankState>>,
}

impl QueuedProjection {
    fn from_state(state: &TankState) -> Self {
        Self {
            actions: 0,
            adults: state.animal.adult.count,
            particulate: state.detritus.particulate_organics,
            crumbs: (state.animal.shells().into_iter().flatten())
                .fold(state.detritus.fine_detritus, |sum, shell| {
                    sum + shell.matter()
                }),
            tended: None,
        }
    }

    fn after_all<'a>(
        state: &TankState,
        mut actions: impl Iterator<Item = &'a PlayerAction>,
    ) -> Result<Self, SimError> {
        actions.try_fold(Self::from_state(state), |sum, action| {
            sum.after(state, action)
        })
    }

    fn tended(&mut self, state: &TankState) -> &mut TankState {
        self.tended.get_or_insert_with(|| {
            let mut tank = Box::new(state.clone());
            tank.event_log.clear();
            tank.meta = Default::default();
            tank
        })
    }

    fn add_crumbs(&mut self, crumbs: OrganicMass) -> Result<(), SimError> {
        self.crumbs += crumbs;
        if self.crumbs.dry_mass_g() > MAX_ORGANIC_GRAMS {
            return Err(SimError::QueuedCrumbsExceedCapacity {
                max_grams: MAX_ORGANIC_GRAMS,
            });
        }
        Ok(())
    }

    fn after(mut self, state: &TankState, action: &PlayerAction) -> Result<Self, SimError> {
        action.validate()?;
        self.actions += 1;
        if self.actions > MAX_QUEUED_ACTIONS {
            return Err(SimError::QueueFull);
        }
        match action {
            PlayerAction::AddShrimp { count } => {
                self.adults = self.adults.saturating_add(*count);
                let total = self
                    .adults
                    .saturating_add(state.animal.juvenile.count)
                    .saturating_add(state.animal.sub_adult.count);
                if total > MAX_SHRIMP {
                    return Err(SimError::ShrimpCapacityExceeded);
                }
            }
            PlayerAction::RemoveShrimp { count } => {
                self.adults = self.adults.checked_sub(*count).ok_or(
                    SimError::ShrimpRemovalExceedsAvailable {
                        requested: *count,
                        available: self.adults,
                    },
                )?;
            }
            PlayerAction::Feed { grams } => {
                self.particulate += OrganicMass::feed(*grams, &state.process_params);
                if self.particulate.dry_mass_g() > MAX_ORGANIC_GRAMS {
                    return Err(SimError::QueuedFeedExceedsCapacity {
                        max_grams: MAX_ORGANIC_GRAMS,
                    });
                }
            }
            PlayerAction::SiphonDetritus { fraction } => {
                self.particulate.take_fraction(*fraction);
                self.crumbs.take_fraction(*fraction);
            }
            // What grew on the leaves moves to the glass once no plant is left.
            PlayerAction::TrimPlantsAndRemove { fraction }
            | PlayerAction::TrimPlantsAndLeaveCuttings { fraction } => {
                let tank = self.tended(state);
                let (_, cuttings) = tank.trim_plants(*fraction);
                tank.refresh_habitat_registry();
                if matches!(action, PlayerAction::TrimPlantsAndLeaveCuttings { .. }) {
                    self.add_crumbs(cuttings)?;
                }
            }
            // Another wipe of the same place finds less.
            PlayerAction::CleanGlass {
                pane,
                fraction,
                part,
            } => {
                let tank = self.tended(state);
                tank.detritus.fine_detritus = OrganicMass::default();
                tank.clean_glass(*pane, part, *fraction);
                let crumbs = tank.detritus.fine_detritus;
                self.add_crumbs(crumbs)?;
            }
            PlayerAction::WaterChangePercent {
                source_profile_id, ..
            } => {
                systems::water_change::validate_source_profile(state, source_profile_id)?;
            }
            _ => {}
        }
        Ok(self)
    }
}

pub struct Engine {
    state: TankState,
    queued_actions: VecDeque<PlayerAction>,
    pending: Result<QueuedProjection, SimError>,
    configuration: Result<(), SimError>,
    budget_guard: bool,
    budget_ledger: Option<BudgetLedger>,
    // Input normalization can precede the first recorded tick (load or step_hours(0)).
    pending_do_floor_debt_mg: f64,
    tracer: Option<SimTracer>,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("state", &self.state)
            .field("queued_actions", &self.queued_actions)
            .field("budget_guard", &self.budget_guard)
            .field("budget_ledger", &self.budget_ledger)
            .field("pending_do_floor_debt_mg", &self.pending_do_floor_debt_mg)
            .field("tracer", &self.tracer)
            .finish()
    }
}

/// Cloned engines intentionally start with tracing disabled.
///
/// `SimTracer` can own non-cloneable external sinks, so clones keep the
/// simulation state, queued actions, and budget ledger but drop the tracer.
/// Re-enable tracing on scenario forks that still need diagnostics.
impl Clone for Engine {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            queued_actions: self.queued_actions.clone(),
            pending: self.pending.clone(),
            configuration: self.configuration.clone(),
            budget_guard: self.budget_guard,
            budget_ledger: self.budget_ledger.clone(),
            pending_do_floor_debt_mg: self.pending_do_floor_debt_mg,
            tracer: None,
        }
    }
}

impl PartialEq for Engine {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state
            && self.queued_actions == other.queued_actions
            && self.budget_guard == other.budget_guard
            && self.budget_ledger == other.budget_ledger
            && self.pending_do_floor_debt_mg == other.pending_do_floor_debt_mg
    }
}

/// Per-tick working state for both budget tracking and tracing.
struct TickContext {
    budget: Option<TickBudgetRecord>,
    trace: Option<TickTraceBuilder>,
}

struct StageTrace {
    enabled: bool,
    budget_metrics_enabled: bool,
    oxygen_consumed_mg: Option<f64>,
    notes: Vec<String>,
    budget_metrics: Vec<BudgetMetric>,
}

impl StageTrace {
    fn new(enabled: bool, budget_metrics_enabled: bool) -> Self {
        Self {
            enabled,
            budget_metrics_enabled,
            oxygen_consumed_mg: None,
            notes: Vec::new(),
            budget_metrics: Vec::new(),
        }
    }

    fn record_feeding(&mut self, feeding: systems::consumer::FoodRouting) {
        self.oxygen_consumed_mg = Some(feeding.oxygen_consumed_mg);
        if feeding.oxygen_demand_mg > 0.0 {
            self.metric_with_unit(
                "feeding:oxygen_demand_mg",
                feeding.oxygen_demand_mg,
                BudgetMetricUnit::Milligrams,
            );
            self.metric_with_unit(
                "feeding:oxygen_support",
                feeding.oxygen_support,
                BudgetMetricUnit::Unitless,
            );
        }
    }

    fn record_plant_balance(
        &mut self,
        guild: crate::PlantGuild,
        balance: systems::plant_growth::PlantBalance,
    ) {
        if self.budget_metrics_enabled {
            let guild = match guild {
                crate::PlantGuild::FastStem => "stem",
                crate::PlantGuild::RootFeedingRosette => "rosette",
                crate::PlantGuild::Moss => "moss",
            };
            for (metric, value) in [
                ("growth_g", balance.growth_g),
                ("tissue_loss_g", balance.tissue_loss_g),
                ("turnover_share_g", balance.turnover_share_g),
            ] {
                self.metric_with_unit(
                    format!("plants.{guild}.{metric}"),
                    value,
                    BudgetMetricUnit::Grams,
                );
            }
        }
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Written out only when somebody traces.
    fn note(&mut self, note: std::fmt::Arguments) {
        if self.enabled {
            self.notes.push(note.to_string());
        }
    }

    fn metric_with_unit(&mut self, label: impl Into<String>, value: f64, unit: BudgetMetricUnit) {
        if self.budget_metrics_enabled {
            self.budget_metrics.push(BudgetMetric {
                label: label.into(),
                value,
                unit,
            });
        }
    }

    fn do_floor_debt(&mut self, debt_mg: f64) {
        if debt_mg < 0.0 {
            self.metric_with_unit("clamp:do_floor_debt", debt_mg, BudgetMetricUnit::Milligrams);
            if self.is_enabled() {
                self.note(format_args!("clamp:do_floor_debt={debt_mg} mg"));
            }
        }
    }

    fn into_parts(self) -> (Vec<String>, Vec<BudgetMetric>) {
        let notes = if self.enabled { self.notes } else { Vec::new() };
        (notes, self.budget_metrics)
    }
}

fn emit_tick_snapshot(stage_trace: &mut StageTrace, state: &TankState) {
    if !stage_trace.is_enabled() {
        return;
    }

    let chemistry = state.concentrations();
    let carbonate_eq = state
        .water
        .projected_carbonate_equilibrium(chemistry.volume_l());

    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.total_count={}",
        state.animal.total_count()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.adult.count={}",
        state.animal.adult.count
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.adult.condition={:.6}",
        state.animal.adult.condition_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.adult.reserve_g={:.6}",
        state.animal.adult.reserve_g()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.sub_adult.count={}",
        state.animal.sub_adult.count
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.sub_adult.condition={:.6}",
        state.animal.sub_adult.condition_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.sub_adult.reserve_g={:.6}",
        state.animal.sub_adult.reserve_g()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.juvenile.count={}",
        state.animal.juvenile.count
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.juvenile.condition={:.6}",
        state.animal.juvenile.condition_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.juvenile.reserve_g={:.6}",
        state.animal.juvenile.reserve_g()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.berried_females={}",
        state.animal.berried_females_count
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.population_condition={:.6}",
        state.animal.population_condition_index()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.molt_stress={:.6}",
        state.animal.molt_stress_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.osmotic_stress={:.6}",
        state.animal.osmotic_stress_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.failed_molt_accum={:.6}",
        state.animal.failed_molt_accum
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.last_molt_success={}",
        state.animal.last_molt_success
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.shrimp.reproductive_readiness={:.6}",
        state.animal.reproductive_readiness_index
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.gh_d={:.6}",
        chemistry.gh_d()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.ph={:.6}",
        carbonate_eq.ph
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.nitrite_mg_n_per_l={:.6}",
        chemistry.nitrite_mg_n_per_l()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.chloride_mg_per_l={:.6}",
        chemistry.chloride_mg_per_l()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.do_mg_l={:.6}",
        chemistry.do_mg_per_l()
    ));
    stage_trace.note(format_args!(
        "tick_snapshot.water.temperature_c={:.6}",
        state.water.temperature_c
    ));
}

impl Engine {
    pub fn new(seed: SimSeed) -> Self {
        Self::from_initialized_state(TankState::new(seed), vec![])
    }

    pub fn from_parts(state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        let mut engine = Self::from_initialized_state(state, queued_actions);
        // Preserve invalid input for the boundary check on advance.
        if engine.enforce_boundary_invariants().is_ok() {
            engine.state.refresh_habitat_registry();
            systems::substrate::step_substrate_zones(&mut engine.state);
            engine.state.refresh_habitat_registry();
            let waiting = engine.queued_actions.iter();
            engine.pending = QueuedProjection::after_all(&engine.state, waiting);
        }
        engine
    }

    /// Resume at a tick boundary without running the substrate stage again.
    /// Daily feeding can change oxygen demand after the last hourly zone update.
    pub(crate) fn from_initialized_state(
        state: TankState,
        queued_actions: Vec<PlayerAction>,
    ) -> Self {
        let configuration = validate_configuration(&state).and(validate_shells(&state));
        Self::initialize(state, queued_actions, configuration)
    }

    pub(crate) fn from_validated_save(state: TankState) -> Self {
        Self::initialize(state, vec![], Ok(()))
    }

    fn initialize(
        state: TankState,
        queued_actions: Vec<PlayerAction>,
        configuration: Result<(), SimError>,
    ) -> Self {
        let pending = QueuedProjection::after_all(&state, queued_actions.iter());
        Self {
            state,
            queued_actions: queued_actions.into(),
            pending,
            configuration,
            budget_guard: cfg!(debug_assertions)
                || std::env::var_os("TANK_BUDGET_GUARD").is_some_and(|v| v == "1"),
            budget_ledger: None,
            pending_do_floor_debt_mg: 0.0,
            tracer: None,
        }
    }

    pub(crate) fn enforce_boundary_invariants(&mut self) -> Result<(), SimError> {
        let raw_do = self.state.water.dissolved_oxygen_mg_total;
        self.configuration.as_ref().map_err(Clone::clone)?;
        enforce_mutable_invariants(&mut self.state)?;
        if raw_do < 0.0 {
            self.pending_do_floor_debt_mg += raw_do;
        }
        Ok(())
    }

    pub fn queued_actions(&self) -> Vec<PlayerAction> {
        self.queued_actions.iter().cloned().collect()
    }

    pub fn queued_len(&self) -> usize {
        self.queued_actions.len()
    }

    pub(crate) fn validate_save_inputs(&self) -> Result<(), SimError> {
        self.configuration.as_ref().map_err(Clone::clone)?;
        if !self.queued_actions.is_empty() {
            self.check_action_clock()?;
            self.pending.as_ref().map_err(Clone::clone)?;
        }
        Ok(())
    }

    fn check_action_clock(&self) -> Result<(), SimError> {
        let clock = &self.state.environment;
        if clock.day == MAX_SIMULATION_DAY && clock.hour_of_day == 23 {
            return Err(SimError::ClockExhausted);
        }
        Ok(())
    }

    pub fn enable_budget_tracking(&mut self) {
        if self.budget_ledger.is_none() {
            self.budget_ledger = Some(BudgetLedger::default());
        }
    }

    /// Stop retaining ticks. The default conservation guard remains active.
    pub fn disable_budget_tracking(&mut self) {
        self.budget_ledger = None;
    }

    pub fn budget_ledger(&self) -> Option<&BudgetLedger> {
        self.budget_ledger.as_ref()
    }

    /// Retrieve accumulated ticks and start a fresh ledger if tracking is enabled.
    pub fn take_budget_ledger(&mut self) -> Option<BudgetLedger> {
        self.budget_ledger.as_mut().map(std::mem::take)
    }

    /// Enable structured tracing with the given tracer configuration.
    ///
    /// Engine clones do not inherit this tracer because `SimTracer` may own a
    /// non-cloneable sink. Re-enable tracing on cloned engines explicitly when
    /// forked scenarios still need trace output.
    pub fn enable_tracing(&mut self, tracer: SimTracer) {
        self.tracer = Some(tracer);
    }

    /// Disable tracing, returning the tracer with all recorded data.
    pub fn disable_tracing(&mut self) -> Option<SimTracer> {
        self.tracer.take()
    }

    /// Access the active tracer (if any).
    pub fn tracer(&self) -> Option<&SimTracer> {
        self.tracer.as_ref()
    }

    /// Mutably access the active tracer (if any).
    pub fn tracer_mut(&mut self) -> Option<&mut SimTracer> {
        self.tracer.as_mut()
    }

    /// Stage an advance and check the resulting engine before committing it.
    /// State, queued actions and diagnostics roll back together on error.
    pub fn step_hours_checked<T, E: From<SimError>>(
        &mut self,
        hours: u32,
        check: impl FnOnce(&Self) -> Result<T, E>,
    ) -> Result<T, E> {
        self.step_hours_with_substeps(hours, NITROGEN_SUBSTEPS, check)
            .map(|(value, _)| value)
    }

    /// Advance one hour with a different nitrogen resolution for convergence studies.
    #[cfg(feature = "experiment")]
    pub fn step_experiment_hour(
        &mut self,
        nitrogen_substeps: std::num::NonZeroUsize,
    ) -> Result<(), SimError> {
        self.step_hours_with_substeps(1, nitrogen_substeps.get(), |_| Ok(()))
            .map(|((), _)| ())
    }

    /// Advance one hour and return who hatched and died in it.
    pub fn step_hour_counted(&mut self) -> Result<Turnover, SimError> {
        self.step_hours_with_substeps(1, NITROGEN_SUBSTEPS, |_| Ok(()))
            .map(|((), turnover)| turnover)
    }

    fn step_hours_with_substeps<T, E: From<SimError>>(
        &mut self,
        hours: u32,
        nitrogen_substeps: usize,
        check: impl FnOnce(&Self) -> Result<T, E>,
    ) -> Result<(T, Turnover), E> {
        let last = &self.state.environment;
        let days = (u64::from(last.hour_of_day) + u64::from(hours)) / 24;
        if u64::from(last.day) + days > u64::from(MAX_SIMULATION_DAY) {
            return Err(SimError::ClockExhausted.into());
        }
        self.validate_save_inputs()?;
        crate::bounds::validate_events(&self.state)?;

        // An hour only adds to the log. It is set aside, so that the way back needs no copy of it.
        let mut log = match self.tracer {
            None => std::mem::take(&mut self.state.event_log),
            Some(_) => Vec::new(),
        };
        let logged = log.len();
        let mut dropped = Vec::new();
        let initial = (
            self.state.clone(),
            self.queued_actions.clone(),
            self.pending.clone(),
            self.pending_do_floor_debt_mg,
        );
        let ledger_len = self
            .budget_ledger
            .as_ref()
            .map_or(0, |ledger| ledger.ticks.len());
        let mut traces = Vec::new();
        let result = (|| {
            self.enforce_boundary_invariants()?;
            // Only single hours are asked for it.
            let mut turnover = Turnover::default();
            for elapsed in 0..hours {
                let trace;
                (trace, turnover) =
                    self.advance_one_hour(traces.len(), nitrogen_substeps, elapsed as usize)?;
                if let Some(trace) = trace {
                    traces.push(trace);
                }
            }
            log.append(&mut self.state.event_log);
            let excess = log.len().saturating_sub(MAX_EVENT_LOG_ENTRIES);
            dropped.extend(log.drain(..excess));
            self.state.event_log = std::mem::take(&mut log);
            check(self).map(|value| (value, turnover))
        })();
        if result.is_ok() {
            if let Some(tracer) = &mut self.tracer {
                for trace in traces {
                    tracer.finish_tick(trace);
                }
            }
        } else {
            // In this order whether an hour failed or the check refused them all.
            dropped.append(&mut log);
            dropped.append(&mut self.state.event_log);
            dropped.truncate(logged);
            (
                self.state,
                self.queued_actions,
                self.pending,
                self.pending_do_floor_debt_mg,
            ) = initial;
            self.state.event_log.append(&mut dropped);
            if let Some(ledger) = &mut self.budget_ledger {
                ledger.ticks.truncate(ledger_len);
            }
        }
        result
    }

    fn advance_one_hour(
        &mut self,
        pending_trace_count: usize,
        nitrogen_substeps: usize,
        elapsed: usize,
    ) -> Result<(Option<TickTraceBuilder>, Turnover), SimError> {
        let mut ctx = TickContext {
            budget: (self.budget_guard || self.budget_ledger.is_some()).then(|| {
                let index = self
                    .budget_ledger
                    .as_ref()
                    .map_or(elapsed, |ledger| ledger.ticks.len());
                TickBudgetRecord::start(&self.state, index)
            }),
            trace: self
                .tracer
                .as_ref()
                .filter(|tracer| tracer.verbosity() > Verbosity::Off)
                .map(|tracer| tracer.begin_tick(&self.state, pending_trace_count)),
        };

        while let Some(action) = self.queued_actions.pop_front() {
            let label = action_budget_label(&action);
            self.maybe_record_stage_with_explicit_budget(
                &mut ctx,
                label,
                move |engine, _stage_trace, tracking| ((), engine.process_action(action, tracking)),
            );
        }

        // Step 4: update water temperature from ambient and heater
        let temperature_c = self.state.water.temperature_c;
        self.maybe_record_stage(&mut ctx, "system:temperature", |engine, _stage_trace| {
            systems::temperature::step_temperature(&mut engine.state);
        });
        let moved = self.state.water.temperature_c != temperature_c;

        // Step 5: compute light state for the current hour.
        let light_fraction = if self.state.hardware.light.enabled {
            systems::light::hourly_light_fraction(
                self.state.environment.hour_of_day,
                self.state.hardware.light.photoperiod_hours,
            )
        } else {
            0.0
        };
        let light_on = light_fraction > 0.0;

        // Step 5b: reversible substrate CEC ammonium exchange and finite
        // initial aquasoil leaching (conserves N and paired alkalinity within floating-point rounding).
        // Nitrifiers read the pH of the water as it is now, its temperature included.
        self.maybe_record_stage(
            &mut ctx,
            "system:substrate_cec_exchange",
            |engine, stage_trace| {
                let output = systems::substrate::step_substrate_cec_exchange(&mut engine.state);
                let acidity_meq = systems::substrate::step_substrate_acidity(&mut engine.state);
                if moved || output.net_desorbed_mg_n != 0.0 || acidity_meq != 0.0 {
                    let volume_l = engine.state.water_volume_l();
                    systems::chemistry::resolve_carbonate_state(&mut engine.state.water, volume_l);
                }
                stage_trace.metric_with_unit(
                    "substrate.cec_net_desorbed_mg_n",
                    output.net_desorbed_mg_n,
                    BudgetMetricUnit::Milligrams,
                );
                if acidity_meq != 0.0 {
                    stage_trace.metric_with_unit(
                        "substrate.exchange_acidity_spent_meq",
                        acidity_meq,
                        BudgetMetricUnit::MilliEquivalents,
                    );
                }
                stage_trace.metric_with_unit(
                    "water.alkalinity_meq.delta",
                    output.alkalinity_delta_meq - acidity_meq,
                    BudgetMetricUnit::MilliEquivalents,
                );
            },
        );

        // Step 6-8: nitrogen cycle phase (feed leaching, detritus breakdown,
        // mineralization, nitrification, guild growth/decay).
        // This runs between light-state resolution and chemistry/DO/event phases.
        // Nitrification O2 consumption and alkalinity depletion are handled
        // internally by the nitrogen cycle system.
        self.maybe_record_stage(&mut ctx, "system:nitrogen_cycle", |engine, stage_trace| {
            let alkalinity_before = engine.state.water.alkalinity_meq_total;
            let output = step_nitrogen_cycle_with_substeps(&mut engine.state, nitrogen_substeps);
            stage_trace.oxygen_consumed_mg = Some(output.oxygen_consumed_mg);
            stage_trace.do_floor_debt(output.do_floor_debt_mg);
            let alkalinity_after = engine.state.water.alkalinity_meq_total;
            stage_trace.metric_with_unit(
                "water.alkalinity_meq.delta",
                alkalinity_after - alkalinity_before,
                BudgetMetricUnit::MilliEquivalents,
            );
            stage_trace.metric_with_unit(
                "nitrogen_cycle.tan_oxidized_mg",
                output.tan_oxidized_mg,
                BudgetMetricUnit::Milligrams,
            );
            stage_trace.metric_with_unit(
                "nitrogen_cycle.nitrate_produced_mg_n",
                output.nitrate_produced_mg_n,
                BudgetMetricUnit::Milligrams,
            );
            stage_trace.metric_with_unit(
                "nitrogen_cycle.alkalinity_consumed_meq",
                output.alkalinity_consumed_meq,
                BudgetMetricUnit::MilliEquivalents,
            );
            stage_trace.metric_with_unit(
                "nitrogen_cycle.alkalinity_produced_meq",
                output.alkalinity_produced_meq,
                BudgetMetricUnit::MilliEquivalents,
            );
            if stage_trace.is_enabled() {
                stage_trace.note(format_args!(
                    "nitrogen_cycle.tan_oxidized_mg={:.6}",
                    output.tan_oxidized_mg
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.nitrate_produced_mg_n={:.6}",
                    output.nitrate_produced_mg_n
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.alkalinity_consumed_meq={:.6}",
                    output.alkalinity_consumed_meq
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.alkalinity_produced_meq={:.6}",
                    output.alkalinity_produced_meq
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.alkalinity_net_delta_meq={:.6}",
                    output.net_alkalinity_delta_meq()
                ));
                stage_trace.note(format_args!(
                    "water.alkalinity_meq.before={alkalinity_before:.6}"
                ));
                stage_trace.note(format_args!(
                    "water.alkalinity_meq.after={alkalinity_after:.6}"
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.aob_n_oxidized_mg={:.6}",
                    output.aob_n_oxidized_mg
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.nob_n_oxidized_mg={:.6}",
                    output.nob_n_oxidized_mg
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.comammox_n_oxidized_mg={:.6}",
                    output.comammox_n_oxidized_mg
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.denitrification_n2_export_mg_n={:.6}",
                    output.denitrification_n2_export_mg_n
                ));
                stage_trace.note(format_args!(
                    "nitrogen_cycle.denitrification_doc_consumed_mg_c={:.6}",
                    output.denitrification_doc_consumed_mg_c
                ));
            }
            stage_trace.metric_with_unit(
                "nitrogen_cycle.denitrification_n2_export_mg_n",
                output.denitrification_n2_export_mg_n,
                BudgetMetricUnit::Milligrams,
            );
            stage_trace.metric_with_unit(
                "nitrogen_cycle.denitrification_doc_consumed_mg_c",
                output.denitrification_doc_consumed_mg_c,
                BudgetMetricUnit::Milligrams,
            );
        });

        self.maybe_record_stage(&mut ctx, "system:surface_film", |engine, _stage_trace| {
            systems::surface_film::step_hourly_surface_film(&mut engine.state);
        });

        // Microfauna and shrimp digest this hour's part of what they ate, and producers may use the
        // CO₂ that they breathe out.
        self.maybe_record_stage(
            &mut ctx,
            "system:hourly_microfauna",
            |engine, stage_trace| {
                stage_trace.record_feeding(systems::microfauna::step_hourly_microfauna(
                    &mut engine.state,
                ));
            },
        );
        self.maybe_record_stage(&mut ctx, "system:hourly_shrimp", |engine, stage_trace| {
            stage_trace.record_feeding(systems::shrimp::step_hourly_shrimp_digestion(
                &mut engine.state,
            ));
        });

        self.maybe_record_stage(&mut ctx, "system:soil_breath", |engine, stage_trace| {
            let oxygen_mg = systems::substrate::step_soil_breath(&mut engine.state);
            stage_trace.oxygen_consumed_mg = Some(oxygen_mg);
        });

        let daily_producer_turnover = self.state.environment.hour_of_day == 23;
        let lit_share = systems::light::daily_light_share(&self.state, light_fraction);
        let mut canopy = systems::plant_growth::Canopy::of(&self.state, lit_share);
        let mut algae_pace = (light_fraction > 0.0 || daily_producer_turnover)
            .then(|| systems::algae_growth::Pace::of(&self.state, lit_share));
        // Producers, the air and the breath of the tank work on its carbon all hour long. What each gives or
        // takes is worked out together. Then carbon comes in before producers take their part.
        let plan = algae_pace
            .as_mut()
            .filter(|_| light_fraction > 0.0)
            .map(|pace| {
                let mut takers = canopy.takers();
                takers.extend(pace.takers());
                let background = systems::chemistry::background(&self.state, light_fraction, 1.0);
                systems::shared_carbon::share_carbon(&self.state, &mut takers, background)
            });

        // Step 9: update DIC, alkalinity, and pH.
        self.maybe_record_stage_with_explicit_budget(
            &mut ctx,
            "system:chemistry",
            move |engine, stage_trace, tracking| {
                let ph_before = engine.state.water.ph;
                let dic_before = engine.state.water.dissolved_inorganic_carbon_mg_c_total;
                let alkalinity_before = engine.state.water.alkalinity_meq_total;
                let delta = if tracking {
                    let (delta, boundary) = systems::chemistry::hourly_chemistry_budget(
                        &mut engine.state,
                        light_fraction,
                        plan,
                    );
                    if let Some(residual) = boundary {
                        stage_trace.metric_with_unit(
                            "carbonate:boundary_alk_residual_meq",
                            residual.alk_meq,
                            BudgetMetricUnit::MilliEquivalents,
                        );
                        stage_trace.metric_with_unit(
                            "carbonate:boundary_dic_residual_mg_c",
                            residual.dic_mg_c,
                            BudgetMetricUnit::Milligrams,
                        );
                        stage_trace.metric_with_unit(
                            "carbonate:boundary_ph",
                            engine.state.water.ph,
                            BudgetMetricUnit::Unitless,
                        );
                        stage_trace.metric_with_unit(
                            "carbonate:tracked_dic_mg_c",
                            engine.state.water.dissolved_inorganic_carbon_mg_c_total,
                            BudgetMetricUnit::Milligrams,
                        );
                        stage_trace.metric_with_unit(
                            "carbonate:tracked_alk_meq",
                            engine.state.water.alkalinity_meq_total,
                            BudgetMetricUnit::MilliEquivalents,
                        );
                    }
                    Some(delta)
                } else {
                    systems::chemistry::apply_hourly_chemistry(
                        &mut engine.state,
                        light_fraction,
                        plan,
                    );
                    None
                };
                if stage_trace.is_enabled() {
                    stage_trace.note(format_args!("chemistry.light_on={light_on}"));
                    stage_trace.note(format_args!("chemistry.light_fraction={light_fraction:.6}"));
                    stage_trace.note(format_args!("chemistry.ph.before={ph_before:.6}"));
                    stage_trace.note(format_args!(
                        "chemistry.ph.after={:.6}",
                        engine.state.water.ph
                    ));
                    stage_trace.note(format_args!("chemistry.dic_mg_c.before={dic_before:.6}"));
                    stage_trace.note(format_args!(
                        "chemistry.dic_mg_c.after={:.6}",
                        engine.state.water.dissolved_inorganic_carbon_mg_c_total
                    ));
                    stage_trace.note(format_args!(
                        "chemistry.alkalinity_meq.before={alkalinity_before:.6}"
                    ));
                    stage_trace.note(format_args!(
                        "chemistry.alkalinity_meq.after={:.6}",
                        engine.state.water.alkalinity_meq_total
                    ));
                }
                ((), delta)
            },
        );

        let mut headroom = plan.unwrap_or_default().headroom;
        let record_plant_metrics = self.budget_ledger.is_some() || ctx.trace.is_some();
        self.maybe_record_stage(&mut ctx, "system:hourly_plants", |engine, stage_trace| {
            systems::plant_growth::step_hourly_plants(
                &mut engine.state,
                &canopy,
                daily_producer_turnover,
                &mut headroom,
                |guild, balance| {
                    if record_plant_metrics {
                        stage_trace.record_plant_balance(guild, balance);
                    }
                },
            );
        });
        self.maybe_record_stage(&mut ctx, "system:hourly_algae", |engine, _stage_trace| {
            if let Some(pace) = algae_pace {
                systems::algae_growth::step_hourly_algae(
                    &mut engine.state,
                    pace,
                    daily_producer_turnover,
                    &mut headroom,
                );
            }
        });

        // Step 10 / 11-partial: update dissolved oxygen with background respiration and
        // light-driven photosynthetic support from existing biomass.
        self.maybe_record_stage_with_explicit_budget(
            &mut ctx,
            "system:dissolved_oxygen",
            move |engine, stage_trace, tracking| {
                let oxygen_before = engine.state.water.dissolved_oxygen_mg_total;
                let oxygen_kla = stage_trace
                    .is_enabled()
                    .then(|| systems::dissolved_oxygen::compute_o2_kla(&engine.state));
                let delta = systems::dissolved_oxygen::dissolved_oxygen_budget_with_exposure(
                    &mut engine.state,
                    light_fraction,
                );
                if let Some(oxygen_kla) = oxygen_kla {
                    stage_trace.note(format_args!("dissolved_oxygen.light_on={light_on}"));
                    stage_trace.note(format_args!(
                        "dissolved_oxygen.light_fraction={light_fraction:.6}"
                    ));
                    stage_trace.note(format_args!("dissolved_oxygen.kla={oxygen_kla:.6}"));
                    stage_trace.note(format_args!(
                        "dissolved_oxygen.do_mg.before={oxygen_before:.6}"
                    ));
                    stage_trace.note(format_args!(
                        "dissolved_oxygen.do_mg.after={:.6}",
                        engine.state.water.dissolved_oxygen_mg_total
                    ));
                }
                ((), tracking.then_some(delta))
            },
        );

        // Step 11b: recompute substrate O₂ penetration depths from water-column
        // DO and biological demand (Bouldin steady-state model).
        self.maybe_record_stage(&mut ctx, "system:substrate_zones", |engine, stage_trace| {
            let breakdown = systems::substrate::step_substrate_zones(&mut engine.state);
            stage_trace.metric_with_unit(
                "substrate.base_o2_penetration_depth_cm",
                breakdown.base_penetration_cm,
                BudgetMetricUnit::Centimeters,
            );
            stage_trace.metric_with_unit(
                "substrate.root_oxygenation_active_biomass_g",
                breakdown.active_root_biomass_g,
                BudgetMetricUnit::Grams,
            );
            stage_trace.metric_with_unit(
                "substrate.root_oxygenation_bonus_cm",
                breakdown.root_oxygenation_bonus_cm,
                BudgetMetricUnit::Centimeters,
            );
            stage_trace.metric_with_unit(
                "substrate.o2_penetration_depth_cm",
                breakdown.effective_penetration_cm,
                BudgetMetricUnit::Centimeters,
            );
            stage_trace.note(format_args!(
                "substrate.base_o2_penetration_depth_cm={:.6}",
                breakdown.base_penetration_cm
            ));
            stage_trace.note(format_args!(
                "substrate.root_oxygenation_active_biomass_g={:.6}",
                breakdown.active_root_biomass_g
            ));
            stage_trace.note(format_args!(
                "substrate.root_oxygenation_bonus_cm={:.6}",
                breakdown.root_oxygenation_bonus_cm
            ));
            stage_trace.note(format_args!(
                "substrate.o2_penetration_depth_cm={:.6}",
                breakdown.effective_penetration_cm
            ));
        });

        // Step 12: hourly shrimp stress accumulation.
        self.maybe_record_stage(&mut ctx, "system:shrimp_stress", |engine, stage_trace| {
            let nitrite_stress_before = engine.state.animal.hourly_nitrite_stress_accum;
            let nitrite_diagnostics = stage_trace.is_enabled().then(|| {
                let chemistry = engine.state.concentrations();
                systems::shrimp::compute_nitrite_stress_diagnostics(
                    chemistry.nitrite_mg_n_per_l(),
                    chemistry.chloride_mg_per_l(),
                    engine.state.shrimp_params.chloride_protection_factor,
                )
            });
            systems::shrimp::step_hourly_shrimp_stress(&mut engine.state);
            let water_mismatch = engine.state.animal.daily_water_mismatch;
            if water_mismatch > 0.0 {
                stage_trace.metric_with_unit(
                    "shrimp_stress.daily_water_mismatch",
                    water_mismatch,
                    BudgetMetricUnit::Unitless,
                );
            }
            if let Some(nitrite_diagnostics) = nitrite_diagnostics {
                stage_trace.note(format_args!(
                    "shrimp_stress.nitrite_mg_n_per_l={:.6}",
                    nitrite_diagnostics.nitrite_mg_l
                ));
                stage_trace.note(format_args!(
                    "shrimp_stress.chloride_mg_per_l={:.6}",
                    nitrite_diagnostics.chloride_mg_l
                ));
                stage_trace.note(format_args!(
                    "shrimp_stress.effective_nitrite_hazard_mg_n_per_l={:.6}",
                    nitrite_diagnostics.effective_hazard_mg_l
                ));
                stage_trace.note(format_args!(
                    "shrimp_stress.nitrite_stress_increment={:.6}",
                    nitrite_diagnostics.hourly_stress_increment
                ));
                stage_trace.note(format_args!(
                    "shrimp_stress.nitrite_stress_accum.before={nitrite_stress_before:.6}"
                ));
                stage_trace.note(format_args!(
                    "shrimp_stress.nitrite_stress_accum.after={:.6}",
                    engine.state.animal.hourly_nitrite_stress_accum
                ));
            }
        });

        // Step 13: emit threshold-based chemistry warnings.
        self.maybe_record_stage(&mut ctx, "system:hourly_events", |engine, _stage_trace| {
            systems::events::emit_hourly_threshold_events(&mut engine.state);
        });

        self.state.environment.hour_of_day = (self.state.environment.hour_of_day + 1) % 24;
        let turnover = if self.state.environment.hour_of_day == 0 {
            self.state.environment.day += 1;
            self.run_daily_update(&mut ctx)
        } else {
            Turnover::default()
        };

        // Refresh habitat registry so light_exposure stays current with
        // any DOC/detritus/algae changes from the hourly pipeline.
        // (The daily update already refreshes twice; this covers non-daily hours.)
        if self.state.environment.hour_of_day != 0 {
            self.state.refresh_habitat_registry();
        }
        self.state.join_glass_patches();

        self.maybe_record_stage(&mut ctx, "system:invariants", |engine, stage_trace| {
            engine.enforce_boundary_invariants()?;
            validate_shells(&engine.state)?;
            stage_trace.do_floor_debt(std::mem::take(&mut engine.pending_do_floor_debt_mg));
            Ok::<_, SimError>(())
        })?;
        self.maybe_record_stage(&mut ctx, "system:tick_snapshot", |engine, stage_trace| {
            emit_tick_snapshot(stage_trace, &engine.state);
        });

        if let Some(tick_record) = ctx.budget.as_ref() {
            enforce_tracked_tick_budget_guard(tick_record)?;
        }

        if let (Some(ledger), Some(tick)) = (self.budget_ledger.as_mut(), ctx.budget) {
            ledger.push_tick(tick);
        }

        self.pending = Ok(QueuedProjection::from_state(&self.state));
        Ok((ctx.trace, turnover))
    }

    fn run_daily_update(&mut self, ctx: &mut TickContext) -> Turnover {
        // After producer turnover: microfauna → stability → shrimp → biofilter
        // Consumers eat here. The hours of the next day digest the meal.
        self.maybe_record_stage(ctx, "system:daily_microfauna", |engine, _stage_trace| {
            let first_hour = systems::consumer::hourly_share(0);
            systems::microfauna::feed_microfauna(&mut engine.state, first_hour);
        });

        // Refresh plant-driven habitat surfaces before downstream daily systems
        // read the serialized registry.
        self.maybe_record_stage(ctx, "system:habitat_registry", |engine, _stage_trace| {
            engine.state.refresh_habitat_registry();
        });

        // Update stability metrics before shrimp so that same-day chemistry
        // swings (water changes, temperature shifts) are reflected in the
        // instability_index that shrimp condition/mortality reads.
        self.maybe_record_stage(ctx, "system:stability_tracker", |engine, _stage_trace| {
            systems::shrimp::update_stability_tracker(&mut engine.state);
        });

        let counts = self.maybe_record_stage(ctx, "system:daily_shrimp", |engine, stage_trace| {
            let daily = systems::shrimp::step_daily_shrimp_with_budget(&mut engine.state);
            if let Some(target) = daily.readiness_target {
                stage_trace.metric_with_unit(
                    "reproduction:readiness_target",
                    target,
                    BudgetMetricUnit::Unitless,
                );
            }
            let hatched = daily.hatch.map_or(0, |hatch| {
                stage_trace.metric_with_unit(
                    "reproduction:hatch_probability",
                    hatch.probability,
                    BudgetMetricUnit::Unitless,
                );
                stage_trace.metric_with_unit(
                    "reproduction:clutch_size",
                    f64::from(hatch.clutch_size),
                    BudgetMetricUnit::Unitless,
                );
                stage_trace.metric_with_unit(
                    "reproduction:juveniles_hatched",
                    f64::from(hatch.juveniles_hatched),
                    BudgetMetricUnit::Unitless,
                );
                if hatch.larvae_hatched > 0 {
                    stage_trace.metric_with_unit(
                        "reproduction:larvae_hatched",
                        f64::from(hatch.larvae_hatched),
                        BudgetMetricUnit::Unitless,
                    );
                }
                hatch.juveniles_hatched
            });
            let [dead, dead_hatchlings] = daily.dead;
            Turnover {
                hatched,
                dead,
                dead_hatchlings,
            }
        });
        self.maybe_record_stage(
            ctx,
            "system:daily_filter_clogging",
            |engine, _stage_trace| {
                systems::nitrogen_cycle::update_daily_filter_clogging(&mut engine.state);
            },
        );
        self.maybe_record_stage(
            ctx,
            "system:habitat_registry_finalize",
            |engine, _stage_trace| {
                // This second refresh is intentional: daily filter-clogging can
                // change `filter_state.clogging_index`, and FilterMedia oxygen
                // exposure reads that value directly from the serialized
                // habitat registry.
                engine.state.refresh_habitat_registry();
            },
        );

        // Biofilter maturity summary update
        self.maybe_record_stage(ctx, "system:daily_biofilter_maturity", |engine, stage_trace| {
                let maturity_before = engine.state.filter_state.biofilter_maturity_index;
                let total_nitrifier_g = engine.state.microbe.ammonia_oxidizer_biomass_g
                    + engine.state.microbe.nitrite_oxidizer_biomass_g
                    + engine.state.microbe.comammox_biomass_g;
                let maturity_delta =
                    systems::nitrogen_cycle::update_daily_biofilter_maturity(&mut engine.state);
                let biofilm_maturity_increase_emitted = maturity_delta > 0.005;
                if biofilm_maturity_increase_emitted {
                    engine.push_event(
                        EventSeverity::Info,
                        EventKind::BiofilmMaturityIncrease,
                        vec![EventCause::BiofilterImmature],
                        format!(
                            "Biofilter maturity increased to {:.3}",
                            engine.state.filter_state.biofilter_maturity_index
                        ),
                    );
                }
                let current_maturity = engine.state.filter_state.biofilter_maturity_index;
                let cycle_progressing_emitted =
                    maturity_delta > 0.001 && current_maturity < 0.9;
                if cycle_progressing_emitted {
                    systems::events::emit_once_per_day_pub(
                        &mut engine.state,
                        EventSeverity::Info,
                        EventKind::CycleProgressing,
                        vec![EventCause::BiofilterImmature],
                        format!("Nitrogen cycle progressing, maturity {current_maturity:.3}"),
                    );
                }
                // Update denitrifier community activity alongside biofilter maturity.
                systems::nitrogen_cycle::update_daily_denitrifier_activity(&mut engine.state);

                if stage_trace.is_enabled() {
                    stage_trace.note(format_args!("biofilter_maturity.before={maturity_before:.6}"));
                    stage_trace
                        .note(format_args!("biofilter_maturity.total_nitrifier_g={total_nitrifier_g:.6}"));
                    stage_trace.note(format_args!("biofilter_maturity.delta={maturity_delta:.6}"));
                    stage_trace.note(format_args!("biofilter_maturity.after={current_maturity:.6}"));
                    stage_trace.note(format_args!(
                        "biofilter_maturity.emitted.biofilm_maturity_increase={biofilm_maturity_increase_emitted}"
                    ));
                    stage_trace.note(format_args!(
                        "biofilter_maturity.emitted.cycle_progressing={cycle_progressing_emitted}"
                    ));
                    stage_trace.note(format_args!(
                        "denitrifier_activity.index={:.6}",
                        engine.state.microbe.denitrifier_activity_index
                    ));
                }
                maturity_delta
            });
        counts
    }

    fn maybe_record_stage<F, R>(
        &mut self,
        ctx: &mut TickContext,
        label: &'static str,
        stage: F,
    ) -> R
    where
        F: FnOnce(&mut Self, &mut StageTrace) -> R,
    {
        self.maybe_record_stage_with_explicit_budget(ctx, label, |engine, trace, _| {
            (stage(engine, trace), None)
        })
    }

    fn maybe_record_stage_with_explicit_budget<F, R>(
        &mut self,
        ctx: &mut TickContext,
        label: &'static str,
        stage: F,
    ) -> R
    where
        F: FnOnce(&mut Self, &mut StageTrace, bool) -> (R, Option<BudgetDelta>),
    {
        let budget_before = ctx
            .budget
            .as_ref()
            .map(|_| BudgetSnapshot::from_state(&self.state));
        let trace_before = ctx
            .trace
            .as_ref()
            .filter(|t| t.verbosity >= Verbosity::Detail)
            .map(|_| PoolSnapshot::capture(&self.state));
        let event_count_before = ctx.trace.as_ref().map(|_| self.state.event_log.len());
        let mut stage_trace = StageTrace::new(
            matches!(
                ctx.trace.as_ref(),
                Some(trace) if trace.verbosity >= Verbosity::Trace
            ),
            ctx.budget.is_some(),
        );

        let (result, explicit_delta) = stage(self, &mut stage_trace, ctx.budget.is_some());
        let oxygen_consumed_mg = stage_trace.oxygen_consumed_mg;
        let (notes, budget_metrics) = stage_trace.into_parts();

        if let (Some(tick), Some(before)) = (ctx.budget.as_mut(), budget_before) {
            let after = BudgetSnapshot::from_state(&self.state);
            let recording_kind = if explicit_delta.is_some() || oxygen_consumed_mg.is_some() {
                BudgetRecordingKind::Explicit
            } else {
                BudgetRecordingKind::Snapshot
            };
            let mut delta =
                explicit_delta.unwrap_or_else(|| BudgetDelta::from_snapshots(&before, &after));
            // Single-direction O2 consumers supply their actual debit. Derive
            // other elements from the component snapshots as before.
            if let Some(out_mg) = oxygen_consumed_mg {
                delta.oxygen = ElementBudget { in_mg: 0.0, out_mg };
            }
            tick.record_stage(
                label,
                before.totals,
                after.totals,
                delta,
                recording_kind,
                budget_metrics,
            );
        }

        if let Some(trace) = ctx.trace.as_mut() {
            let pool_deltas = if let Some(before) = trace_before {
                let after = PoolSnapshot::capture(&self.state);
                before.deltas_to(&after)
            } else {
                Vec::new()
            };
            let events_generated = event_count_before
                .map(|before| self.state.event_log.len().saturating_sub(before))
                .unwrap_or(0);
            trace.entries.push(SystemTraceEntry {
                system: label.to_owned(),
                pool_deltas,
                notes,
                events_generated,
            });
        }

        result
    }

    fn process_action(
        &mut self,
        action: PlayerAction,
        tracking_budget: bool,
    ) -> Option<BudgetDelta> {
        let refresh_habitat_registry = action.affects_habitat_registry();
        let delta = match action {
            PlayerAction::Feed { grams } => {
                if grams == 0.0 {
                    return None;
                }
                let feed = OrganicMass::feed(grams, &self.state.process_params);
                self.state.detritus.particulate_organics += feed;
                self.push_event(
                    EventSeverity::Info,
                    EventKind::Feeding,
                    vec![EventCause::RoutineAction],
                    format!("Feed added: {grams} g"),
                );
                tracking_budget.then(|| BudgetDelta::organic_transfer(feed, 1.0))
            }
            PlayerAction::WaterChangePercent {
                percent,
                source_profile_id,
            } => {
                if percent <= 0.0 {
                    return None;
                }
                // Profile was pre-validated; look it up (guaranteed to exist).
                let profile = self
                    .state
                    .source_water_catalog
                    .get(&source_profile_id)
                    .cloned();
                if let Some(profile) = profile {
                    let delta = if tracking_budget {
                        Some(systems::water_change::apply_water_change_with_budget(
                            &mut self.state,
                            percent,
                            &profile,
                        ))
                    } else {
                        systems::water_change::apply_water_change(
                            &mut self.state,
                            percent,
                            &profile,
                        );
                        None
                    };
                    self.push_event(
                        EventSeverity::Info,
                        EventKind::WaterChanged,
                        vec![EventCause::WaterChange],
                        format!("Water change processed: {percent:.1}% with {source_profile_id}"),
                    );
                    delta
                } else {
                    None
                }
            }
            PlayerAction::TrimPlantsAndRemove { fraction } => {
                let (trimmed_biomass_g, cuttings) = self.state.trim_plants(fraction);
                self.push_event(
                    EventSeverity::Info,
                    EventKind::CycleProgressing,
                    vec![EventCause::PlantTrimming],
                    format!(
                        "Plants trimmed ({fraction:.0}%), clippings removed from tank ({trimmed_biomass_g:.3} g exported)",
                        fraction = fraction * 100.0,
                    ),
                );
                tracking_budget.then(|| BudgetDelta::organic_transfer(cuttings, -1.0))
            }
            PlayerAction::TrimPlantsAndLeaveCuttings { fraction } => {
                let (trimmed_biomass_g, cuttings) = self.state.trim_plants(fraction);
                self.state.detritus.fine_detritus += cuttings;
                self.push_event(
                    EventSeverity::Info,
                    EventKind::CycleProgressing,
                    vec![EventCause::PlantTrimming],
                    format!(
                        "Plants trimmed ({fraction:.0}%), cuttings left in tank ({trimmed_biomass_g:.3} g to detritus)",
                        fraction = fraction * 100.0,
                    ),
                );
                None
            }
            PlayerAction::SiphonDetritus { fraction } => {
                let coarse = self
                    .state
                    .detritus
                    .particulate_organics
                    .take_fraction(fraction);
                let fine = self.state.detritus.take_crumbs([fraction; 3]).total();
                let shells = self.state.animal.take_shells(fraction);
                tracking_budget.then(|| BudgetDelta::organic_transfer(coarse + fine + shells, -1.0))
            }
            PlayerAction::CleanFilter { intensity } => {
                if intensity == 0.0 || !self.state.hardware.filter.enabled {
                    return None;
                }
                let current_cleanliness =
                    self.state.hardware.filter.cleanliness_index.clamp(0.0, 1.0);
                self.state.hardware.filter.cleanliness_index = (current_cleanliness
                    + ((1.0 - current_cleanliness) * intensity))
                    .clamp(0.0, 1.0);
                self.state.filter_state.biofilter_maturity_index *= 1.0 - (intensity * 0.5);
                self.state.filter_state.clogging_index *= 1.0 - intensity;
                // Proportional setback in active nitrifier biomass. Decomposer
                // setback is concentrated on filter media and only lightly
                // spills over to exposed nearby habitats.
                let setback = intensity * 0.5;
                let mut removed_decomposer = 0.0;
                let removed_aob = self.state.microbe.ammonia_oxidizer_biomass_g * setback;
                let removed_nob = self.state.microbe.nitrite_oxidizer_biomass_g * setback;
                let removed_comammox = self.state.microbe.comammox_biomass_g * setback;
                for (kind, biomass) in self.state.microbe.decomposer_by_habitat.iter_mut() {
                    let habitat_setback =
                        setback * filter_cleaning_decomposer_setback_factor(*kind);
                    let before = *biomass;
                    *biomass = (*biomass * (1.0 - habitat_setback)).max(0.0);
                    removed_decomposer += (before - *biomass).max(0.0);
                }
                self.state.microbe.sync_decomposer_total();
                self.state.microbe.ammonia_oxidizer_biomass_g -= removed_aob;
                self.state.microbe.nitrite_oxidizer_biomass_g -= removed_nob;
                self.state.microbe.comammox_biomass_g -= removed_comammox;
                systems::nitrogen_cycle::route_live_biomass_to_dissolved_organics(
                    &mut self.state,
                    removed_decomposer + removed_aob + removed_nob + removed_comammox,
                );
                self.push_event(
                    EventSeverity::Warning,
                    EventKind::FilterCleaningSetback,
                    vec![EventCause::FilterMaintenance],
                    format!("Filter cleaned at intensity {intensity:.2}"),
                );
                None
            }
            PlayerAction::ChangeFilterFlow { turnovers_per_hour } => {
                if self.state.hardware.filter.enabled {
                    self.state.hardware.filter.flow_lph =
                        self.state.geometry.filter_flow_lph(turnovers_per_hour);
                }
                None
            }
            PlayerAction::CleanGlass {
                pane,
                fraction,
                part,
            } => {
                if fraction == 0.0 {
                    return None;
                }
                let scraped_g = self.state.clean_glass(pane, &part, fraction);
                let place = if part.is_whole() {
                    pane.to_string()
                } else {
                    format!("{pane}, {part}")
                };
                self.push_event(
                    EventSeverity::Info,
                    EventKind::GlassCleaned,
                    vec![EventCause::RoutineAction],
                    format!(
                        "Glass cleaned: {place} ({:.0}%), {:.3} g settling as fine detritus",
                        fraction * 100.0,
                        scraped_g,
                    ),
                );
                None
            }
            PlayerAction::AddShrimp { count } => {
                let was_empty = self.state.animal.total_count() == 0;
                let added_count = count.min(u32::MAX - self.state.animal.adult.count);
                self.state.detritus.fine_detritus +=
                    self.state.animal.stock(count, &self.state.shrimp_params);
                if was_empty && added_count > 0 {
                    self.state.reseed_shrimp_acclimation();
                    self.state.animal.fed = crate::types::Fed::default();
                    // Nobody is full from what others ate.
                    self.state.animal.given_by_hour = [0.0; 24];
                }
                tracking_budget.then(|| {
                    BudgetDelta::organic_transfer(
                        OrganicMass::shrimp(
                            f64::from(added_count) * self.state.shrimp_params.adult_mass_g,
                            &self.state.shrimp_params,
                        ),
                        1.0,
                    )
                })
            }
            PlayerAction::RemoveShrimp { count } => {
                // Export the eggs, the store and the meal of the removed shrimp with them.
                let removed_count = count.min(self.state.animal.adult.count);
                let carried = systems::shrimp::remove_adults(&mut self.state, removed_count);
                tracking_budget.then(|| {
                    let body = OrganicMass::shrimp(
                        f64::from(removed_count) * self.state.shrimp_params.mature_mass_g,
                        &self.state.shrimp_params,
                    );
                    BudgetDelta::organic_transfer(body + carried, -1.0)
                })
            }
            PlayerAction::ChangePhotoperiod { hours } => {
                self.state.hardware.light.photoperiod_hours = hours;
                None
            }
            PlayerAction::ChangeLightIntensity { intensity_index } => {
                self.state.hardware.light.intensity_index = intensity_index;
                None
            }
            PlayerAction::ChangeHeaterSetpoint { setpoint_c } => {
                self.state.hardware.heater.setpoint_c = setpoint_c;
                None
            }
            PlayerAction::ChangeAmbientTemperature { target_c } => {
                self.state.environment.ambient_temp_c = target_c;
                None
            }
            PlayerAction::ChangeAeration { enabled, intensity } => {
                self.state.hardware.aeration.enabled = enabled;
                self.state.hardware.aeration.intensity = intensity;
                None
            }
        };

        if refresh_habitat_registry {
            self.state.refresh_habitat_registry();
        }
        delta
    }

    fn push_event(
        &mut self,
        severity: EventSeverity,
        kind: EventKind,
        cause_codes: Vec<EventCause>,
        summary: String,
    ) {
        self.state.event_log.push(SimEvent::new(
            self.state.environment.day,
            self.state.environment.hour_of_day,
            severity,
            kind,
            cause_codes,
            summary,
        ));
    }
}

impl SimulationEngine for Engine {
    fn apply_action(&mut self, action: PlayerAction) -> Result<(), SimError> {
        self.check_action_clock()?;
        let projected = self.pending.clone()?.after(&self.state, &action)?;
        self.queued_actions.push_back(action);
        self.pending = Ok(projected);
        Ok(())
    }

    fn step_hours(&mut self, hours: u32) -> Result<(), SimError> {
        self.step_hours_checked(hours, |_| Ok(()))
    }

    fn snapshot(&self) -> TankSnapshot {
        TankSnapshot::from_state(&self.state)
    }

    fn full_state(&self) -> &TankState {
        &self.state
    }
}

fn action_budget_label(action: &PlayerAction) -> &'static str {
    match action {
        PlayerAction::Feed { .. } => "action:feed",
        PlayerAction::WaterChangePercent { .. } => "action:water_change",
        PlayerAction::TrimPlantsAndRemove { .. } => "action:trim_plants_and_remove",
        PlayerAction::TrimPlantsAndLeaveCuttings { .. } => "action:trim_plants_and_leave_cuttings",
        PlayerAction::SiphonDetritus { .. } => "action:siphon_detritus",
        PlayerAction::CleanFilter { .. } => "action:clean_filter",
        PlayerAction::ChangeFilterFlow { .. } => "action:change_filter_flow",
        PlayerAction::CleanGlass { .. } => "action:clean_glass",
        PlayerAction::AddShrimp { .. } => "action:add_shrimp",
        PlayerAction::RemoveShrimp { .. } => "action:remove_shrimp",
        PlayerAction::ChangePhotoperiod { .. } => "action:change_photoperiod",
        PlayerAction::ChangeLightIntensity { .. } => "action:change_light_intensity",
        PlayerAction::ChangeHeaterSetpoint { .. } => "action:change_heater_setpoint",
        PlayerAction::ChangeAmbientTemperature { .. } => "action:change_ambient_temperature",
        PlayerAction::ChangeAeration { .. } => "action:change_aeration",
    }
}

/// Unexplained change in each tracked element after known boundary fluxes.
pub fn tracked_tick_budget_residuals(tick: &TickBudgetRecord) -> BudgetTotals {
    BudgetTotals {
        nitrogen_mg: nitrogen_guard_delta_mg(tick),
        carbon_mg: carbon_guard_delta_mg(tick),
        phosphorus_mg: phosphorus_guard_delta_mg(tick),
        oxygen_mg: tick.net_delta.oxygen.net_mg()
            - crate::budget_helpers::tick_explicit_oxygen_flow(tick).net_mg(),
    }
}

/// Check a recorded tick, including known open boundaries.
pub fn enforce_tracked_tick_budget_guard(tick: &TickBudgetRecord) -> Result<(), SimError> {
    use crate::budget_helpers::missing_explicit_oxygen;

    let imbalance = |element, delta_mg| SimError::BudgetImbalance {
        element,
        delta_mg,
        tick_index: tick.tick_index,
        day: tick.day,
        hour: tick.hour,
    };
    let residuals = tracked_tick_budget_residuals(tick);
    let tolerance = tick.before.tolerances(tick.after);
    for (element, delta_mg, tolerance_mg) in [
        ("nitrogen", residuals.nitrogen_mg, tolerance.nitrogen_mg),
        ("carbon", residuals.carbon_mg, tolerance.carbon_mg),
        (
            "phosphorus",
            residuals.phosphorus_mg,
            tolerance.phosphorus_mg,
        ),
        ("oxygen", residuals.oxygen_mg, tolerance.oxygen_mg),
    ] {
        if !delta_mg.is_finite() || delta_mg.abs() > tolerance_mg {
            return Err(imbalance(element, delta_mg));
        }
    }
    // Also catch large snapshot-only changes that cancel across stages.
    if let Some(entry) = missing_explicit_oxygen(tick, tolerance.oxygen_mg) {
        return Err(imbalance("oxygen", entry.delta.oxygen.net_mg()));
    }
    if let Some(entry) = tick.entries.iter().find(|entry| {
        let delta_mg = entry.delta.phosphorus.net_mg();
        is_open_system_action_label(&entry.label)
            && entry.recording_kind != BudgetRecordingKind::Explicit
            && (!delta_mg.is_finite() || delta_mg.abs() > tolerance.phosphorus_mg)
    }) {
        return Err(imbalance("phosphorus", entry.delta.phosphorus.net_mg()));
    }
    Ok(())
}

fn filter_cleaning_decomposer_setback_factor(kind: HabitatKind) -> f64 {
    match kind {
        HabitatKind::FilterMedia => 1.0,
        HabitatKind::SubstrateSurface => 0.2,
        HabitatKind::FrontGlass
        | HabitatKind::BackGlass
        | HabitatKind::LeftGlass
        | HabitatKind::RightGlass
        | HabitatKind::Hardscape => 0.05,
        HabitatKind::PlantSurfaces => 0.05,
        HabitatKind::SubstrateDeep => 0.0,
    }
}

fn nitrogen_guard_delta_mg(tick: &TickBudgetRecord) -> f64 {
    tick.net_delta.nitrogen.net_mg() - open_action_flux_mg(tick, |entry| entry.delta.nitrogen)
}

fn phosphorus_guard_delta_mg(tick: &TickBudgetRecord) -> f64 {
    let boundary_mg: f64 = tick
        .entries
        .iter()
        .filter(|entry| {
            entry.recording_kind == BudgetRecordingKind::Explicit
                && is_open_system_action_label(&entry.label)
        })
        .map(|entry| entry.delta.phosphorus.net_mg())
        .sum();
    tick.net_delta.phosphorus.net_mg() - boundary_mg
}

fn carbon_guard_delta_mg(tick: &TickBudgetRecord) -> f64 {
    // The hourly chemistry system can opt into an explicit atmospheric DIC
    // shortcut. Subtract that known open-system exchange so the guard still
    // catches unrelated carbon leaks elsewhere in the same tick.
    tick.net_delta.carbon.net_mg()
        - open_action_flux_mg(tick, |entry| entry.delta.carbon)
        - chemistry_external_carbon_flux_mg(tick)
}

fn chemistry_external_carbon_flux_mg(tick: &TickBudgetRecord) -> f64 {
    tick.entries
        .iter()
        .filter(|entry| entry.label == "system:chemistry")
        .map(|entry| entry.delta.carbon.net_mg())
        .sum()
}

fn open_action_flux_mg<F>(tick: &TickBudgetRecord, budget: F) -> f64
where
    F: Fn(&BudgetEntry) -> ElementBudget,
{
    tick.entries
        .iter()
        .filter(|entry| is_open_system_action_label(entry.label.as_str()))
        .map(|entry| budget(entry).net_mg())
        .sum()
}

fn is_open_system_action_label(label: &str) -> bool {
    matches!(
        label,
        "action:feed"
            | "action:water_change"
            | "action:siphon_detritus"
            | "action:add_shrimp"
            | "action:remove_shrimp"
            | "action:trim_plants_and_remove"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{
        BudgetEntry, BudgetMetric, BudgetMetricUnit, BudgetRecordingKind, BudgetTotals,
    };

    fn synthetic_entry(label: &str, delta: BudgetDelta) -> BudgetEntry {
        BudgetEntry {
            label: label.to_owned(),
            delta,
            recording_kind: BudgetRecordingKind::Snapshot,
            metrics: Vec::new(),
        }
    }

    fn synthetic_tick_with_net_delta(
        entries: Vec<BudgetEntry>,
        net_delta: BudgetDelta,
    ) -> TickBudgetRecord {
        TickBudgetRecord {
            tick_index: 0,
            day: 0,
            hour: 0,
            before: BudgetTotals::default(),
            after: BudgetTotals::default(),
            net_delta,
            entries,
        }
    }

    #[test]
    fn stage_trace_skips_budget_metrics_without_budget_tracking() {
        let mut stage_trace = StageTrace::new(true, false);

        stage_trace.note(format_args!("kept"));
        stage_trace.metric_with_unit(
            "nitrogen_cycle.tan_oxidized_mg",
            1.25,
            BudgetMetricUnit::Milligrams,
        );

        let (notes, metrics) = stage_trace.into_parts();

        assert_eq!(notes, vec!["kept".to_owned()]);
        assert!(metrics.is_empty());
    }

    #[test]
    fn stage_trace_records_budget_metrics_without_trace_notes() {
        let mut stage_trace = StageTrace::new(false, true);

        stage_trace.note(format_args!("suppressed"));
        stage_trace.metric_with_unit(
            "nitrogen_cycle.tan_oxidized_mg",
            1.25,
            BudgetMetricUnit::Milligrams,
        );

        let (notes, metrics) = stage_trace.into_parts();

        assert!(notes.is_empty());
        assert_eq!(
            metrics,
            vec![BudgetMetric {
                label: "nitrogen_cycle.tan_oxidized_mg".to_owned(),
                value: 1.25,
                unit: BudgetMetricUnit::Milligrams,
            }]
        );
    }

    #[test]
    fn carbon_guard_accepts_recorded_chemistry_exchange() {
        let tick = synthetic_tick_with_net_delta(
            vec![synthetic_entry(
                "system:chemistry",
                BudgetDelta {
                    carbon: ElementBudget {
                        in_mg: 5.0,
                        out_mg: 3.0,
                    },
                    ..BudgetDelta::default()
                },
            )],
            BudgetDelta {
                carbon: ElementBudget {
                    in_mg: 5.0,
                    out_mg: 3.0,
                },
                ..BudgetDelta::default()
            },
        );

        enforce_tracked_tick_budget_guard(&tick).unwrap();
    }

    #[test]
    fn chemistry_flux_is_subtracted_before_carbon_budget_guard_checks_other_leaks() {
        let tick = synthetic_tick_with_net_delta(
            vec![
                synthetic_entry(
                    "system:chemistry",
                    BudgetDelta {
                        carbon: ElementBudget {
                            in_mg: 5.0,
                            out_mg: 3.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
                synthetic_entry(
                    "system:hourly_plants",
                    BudgetDelta {
                        carbon: ElementBudget {
                            in_mg: 0.0,
                            out_mg: 4.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
            ],
            BudgetDelta {
                carbon: ElementBudget {
                    in_mg: 5.0,
                    out_mg: 7.0,
                },
                ..BudgetDelta::default()
            },
        );

        let err = enforce_tracked_tick_budget_guard(&tick).expect_err(
            "chemistry exchange should not hide unrelated carbon drift in the same tick",
        );
        assert_eq!(
            err,
            SimError::BudgetImbalance {
                element: "carbon",
                delta_mg: -4.0,
                tick_index: 0,
                day: 0,
                hour: 0,
            }
        );
    }

    #[test]
    fn open_action_flux_is_subtracted_before_nitrogen_budget_guard_checks_other_leaks() {
        let tick = synthetic_tick_with_net_delta(
            vec![
                synthetic_entry(
                    "action:feed",
                    BudgetDelta {
                        nitrogen: ElementBudget {
                            in_mg: 10.0,
                            out_mg: 0.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
                synthetic_entry(
                    "system:hourly_plants",
                    BudgetDelta {
                        nitrogen: ElementBudget {
                            in_mg: 0.0,
                            out_mg: 3.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
            ],
            BudgetDelta {
                nitrogen: ElementBudget {
                    in_mg: 10.0,
                    out_mg: 3.0,
                },
                ..BudgetDelta::default()
            },
        );

        let err = enforce_tracked_tick_budget_guard(&tick).expect_err(
            "external feed import should not hide unrelated nitrogen drift in the same tick",
        );
        assert_eq!(
            err,
            SimError::BudgetImbalance {
                element: "nitrogen",
                delta_mg: -3.0,
                tick_index: 0,
                day: 0,
                hour: 0,
            }
        );
    }

    #[test]
    fn open_action_flux_is_subtracted_before_carbon_budget_guard_checks_other_leaks() {
        let tick = synthetic_tick_with_net_delta(
            vec![
                synthetic_entry(
                    "action:water_change",
                    BudgetDelta {
                        carbon: ElementBudget {
                            in_mg: 0.0,
                            out_mg: 8.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
                synthetic_entry(
                    "system:hourly_algae",
                    BudgetDelta {
                        carbon: ElementBudget {
                            in_mg: 0.0,
                            out_mg: 4.0,
                        },
                        ..BudgetDelta::default()
                    },
                ),
            ],
            BudgetDelta {
                carbon: ElementBudget {
                    in_mg: 0.0,
                    out_mg: 12.0,
                },
                ..BudgetDelta::default()
            },
        );

        let err = enforce_tracked_tick_budget_guard(&tick)
            .expect_err("external carbon export should not hide unrelated same-tick carbon drift");
        assert_eq!(
            err,
            SimError::BudgetImbalance {
                element: "carbon",
                delta_mg: -4.0,
                tick_index: 0,
                day: 0,
                hour: 0,
            }
        );
    }
}
