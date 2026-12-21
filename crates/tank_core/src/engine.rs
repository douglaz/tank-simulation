use std::collections::VecDeque;

use crate::{
    bounds::POOL_G,
    invariants::enforce_invariants,
    rng::SimSeed,
    systems,
    types::{
        EventCause, EventKind, EventSeverity, PlayerAction, SimError, SimEvent, TankSnapshot,
        TankState, MAX_SHRIMP, MAX_SIMULATION_DAY,
    },
};

pub trait SimulationEngine {
    fn apply_action(&mut self, action: PlayerAction) -> Result<(), SimError>;
    fn step_hours(&mut self, hours: u32) -> Result<(), SimError>;
    fn snapshot(&self) -> TankSnapshot;
    fn full_state(&self) -> &TankState;
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ActionProjection {
    adults: u32,
    particulate_g: f64,
}

impl ActionProjection {
    fn from_state(state: &TankState) -> Self {
        Self {
            adults: state.animal.adults_count,
            particulate_g: state.detritus.particulate_organics_g_total,
        }
    }

    fn after(self, state: &TankState, action: &PlayerAction) -> Result<Self, SimError> {
        let adults = validate_action(state, action, self.adults)?;
        let particulate_g = match action {
            PlayerAction::Feed { grams } => self.particulate_g + grams,
            PlayerAction::SiphonDetritus { fraction } => self.particulate_g * (1.0 - fraction),
            _ => self.particulate_g,
        };
        Ok(Self {
            adults,
            particulate_g,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Engine {
    state: TankState,
    queued_actions: VecDeque<PlayerAction>,
    pending: Result<ActionProjection, SimError>,
}

impl Engine {
    pub fn new(seed: SimSeed) -> Self {
        Self::from_parts(TankState::new(seed), Vec::new())
    }

    pub fn from_parts(state: TankState, queued_actions: Vec<PlayerAction>) -> Self {
        // Resolve a prebuilt queue once, in order. Preserve any validation
        // error for the caller's first advance through this infallible constructor.
        let pending = queued_actions
            .iter()
            .try_fold(ActionProjection::from_state(&state), |pending, action| {
                pending.after(&state, action)
            });
        Self {
            state,
            queued_actions: queued_actions.into(),
            pending,
        }
    }

    pub(crate) fn from_validated_state(
        state: TankState,
        queued_actions: Vec<PlayerAction>,
    ) -> Result<Self, SimError> {
        let engine = Self::from_parts(state, queued_actions);
        engine.pending.as_ref().map_err(Clone::clone)?;
        Ok(engine)
    }

    pub fn queued_actions(&self) -> Vec<PlayerAction> {
        self.queued_actions.iter().cloned().collect()
    }

    fn advance_hours(&mut self, hours: u32) -> Result<(), SimError> {
        let environment = &self.state.environment;
        if environment.hour_of_day >= 24 {
            return Err(SimError::InvariantViolation {
                field: "environment.hour_of_day",
                value: f64::from(environment.hour_of_day),
            });
        }
        let days = (u64::from(environment.hour_of_day) + u64::from(hours)) / 24;
        if u64::from(environment.day) + days > u64::from(MAX_SIMULATION_DAY) {
            return Err(SimError::ClockExhausted);
        }
        if hours == 0 {
            return enforce_invariants(&mut self.state);
        }
        for _ in 0..hours {
            self.step_one_hour()?;
        }
        Ok(())
    }

    fn step_one_hour(&mut self) -> Result<(), SimError> {
        self.pending.as_ref().map_err(Clone::clone)?;

        let mut lowest_adult_count = self.state.animal.adults_count;
        while let Some(action) = self.queued_actions.pop_front() {
            self.process_action(action);
            lowest_adult_count = lowest_adult_count.min(self.state.animal.adults_count);
        }
        // A removal can lose a clutch even if a later action restocks the tank.
        self.state.animal.trim_berried_to(lowest_adult_count);

        // Step 4: update water temperature from ambient and heater
        systems::temperature::step_temperature(&mut self.state);

        // Step 5: compute light state for the current hour.
        let light_fraction = if self.state.hardware.light.enabled {
            systems::light::hourly_light_fraction(
                self.state.environment.hour_of_day,
                self.state.hardware.light.photoperiod_hours,
            )
        } else {
            0.0
        };

        // Step 6-8: nitrogen cycle phase (feed leaching, detritus breakdown,
        // mineralization, nitrification, guild growth/decay).
        // This runs between light-state resolution and chemistry/DO/event phases.
        // Nitrification O2 consumption and alkalinity depletion are handled
        // internally by the nitrogen cycle system.
        let _nc_output = systems::nitrogen_cycle::step_nitrogen_cycle(&mut self.state);

        // Step 9: update DIC, alkalinity, and pH.
        systems::chemistry::step_hourly_chemistry_with_exposure(&mut self.state, light_fraction);

        // Step 10 / 11-partial: update dissolved oxygen with background respiration and
        // light-driven photosynthetic support from existing biomass.
        systems::dissolved_oxygen::step_dissolved_oxygen_with_exposure(
            &mut self.state,
            light_fraction,
        );

        // Step 12: hourly shrimp stress accumulation.
        systems::shrimp::step_hourly_shrimp_stress(&mut self.state);

        // Step 13: emit threshold-based chemistry warnings.
        systems::events::emit_hourly_threshold_events(&mut self.state);

        self.state.environment.hour_of_day = (self.state.environment.hour_of_day + 1) % 24;
        if self.state.environment.hour_of_day == 0 {
            self.state.environment.day += 1;
            // Daily pipeline
            self.run_daily_update();
        }

        enforce_invariants(&mut self.state)?;
        self.pending = Ok(ActionProjection::from_state(&self.state));
        Ok(())
    }

    fn run_daily_update(&mut self) {
        // Daily pipeline: plants → algae → microfauna → stability → shrimp → biofilter
        systems::plant_growth::step_daily_plants(&mut self.state);
        systems::algae_growth::step_daily_algae(&mut self.state);
        systems::microfauna::step_daily_microfauna(&mut self.state);

        // Update stability metrics before shrimp so that same-day chemistry
        // swings (water changes, temperature shifts) are reflected in the
        // instability_index that shrimp condition/mortality reads.
        systems::shrimp::update_stability_tracker(&mut self.state);

        systems::shrimp::step_daily_shrimp(&mut self.state);
        systems::nitrogen_cycle::update_daily_filter_clogging(&mut self.state);

        // Biofilter maturity summary update
        let maturity_delta =
            systems::nitrogen_cycle::update_daily_biofilter_maturity(&mut self.state);
        if maturity_delta > 0.005 {
            self.push_event(
                EventSeverity::Info,
                EventKind::BiofilmMaturityIncrease,
                vec![EventCause::BiofilterImmature],
                format!(
                    "Biofilter maturity increased to {:.3}",
                    self.state.filter_state.biofilter_maturity_index
                ),
            );
        }
        // Emit CycleProgressing when maturity is actively growing
        let current_maturity = self.state.filter_state.biofilter_maturity_index;
        if maturity_delta > 0.001 && current_maturity < 0.9 {
            systems::events::emit_once_per_day_pub(
                &mut self.state,
                EventSeverity::Info,
                EventKind::CycleProgressing,
                vec![EventCause::BiofilterImmature],
                format!("Nitrogen cycle progressing, maturity {current_maturity:.3}"),
            );
        }
    }

    fn process_action(&mut self, action: PlayerAction) {
        match action {
            PlayerAction::Feed { grams } => {
                if grams == 0.0 {
                    return;
                }
                self.state.detritus.particulate_organics_g_total += grams;
                self.push_event(
                    EventSeverity::Info,
                    EventKind::Feeding,
                    vec![EventCause::RoutineAction],
                    format!("Feed added: {grams:.2} g"),
                );
            }
            PlayerAction::WaterChangePercent {
                percent,
                source_profile_id,
            } => {
                if percent <= 0.0 {
                    return;
                }
                // Profile was pre-validated; look it up (guaranteed to exist).
                let profile = self
                    .state
                    .source_water_catalog
                    .get(&source_profile_id)
                    .cloned();
                if let Some(profile) = profile {
                    systems::water_change::apply_water_change(&mut self.state, percent, &profile);
                    self.push_event(
                        EventSeverity::Info,
                        EventKind::WaterChanged,
                        vec![EventCause::WaterChange],
                        format!("Water change processed: {percent:.1}% with {source_profile_id}"),
                    );
                }
            }
            PlayerAction::TrimPlants { fraction } => {
                let mut trimmed_biomass_g = 0.0;
                for plant in &mut self.state.plant_guilds {
                    let trimmed = plant.biomass_g * fraction;
                    plant.biomass_g -= trimmed;
                    trimmed_biomass_g += trimmed;
                }
                self.state.detritus.add_plant_litter(trimmed_biomass_g);
            }
            PlayerAction::SiphonDetritus { fraction } => {
                self.state.detritus.particulate_organics_g_total *= 1.0 - fraction;
                let fine_removed = self.state.detritus.fine_detritus_g_total * fraction;
                self.state.detritus.remove_fine_detritus(fine_removed);
            }
            PlayerAction::CleanFilter { intensity } => {
                if intensity == 0.0 {
                    return;
                }
                let current_cleanliness =
                    self.state.hardware.filter.cleanliness_index.clamp(0.0, 1.0);
                self.state.hardware.filter.cleanliness_index = (current_cleanliness
                    + ((1.0 - current_cleanliness) * intensity))
                    .clamp(0.0, 1.0);
                self.state.filter_state.biofilter_maturity_index *= 1.0 - (intensity * 0.5);
                self.state.filter_state.clogging_index *= 1.0 - intensity;
                // A full wipe removes 90% of active nitrifiers. The residual
                // tank biofilm allows recovery under continued feeding.
                let nitrifier_survival = 1.0 - 0.9 * intensity;
                self.state.microbe.decomposer_biomass_g *= 1.0 - 0.5 * intensity;
                self.state.microbe.ammonia_oxidizer_biomass_g *= nitrifier_survival;
                self.state.microbe.nitrite_oxidizer_biomass_g *= nitrifier_survival;
                self.state.microbe.comammox_biomass_g *= nitrifier_survival;
                self.push_event(
                    EventSeverity::Warning,
                    EventKind::FilterCleaningSetback,
                    vec![EventCause::FilterMaintenance],
                    format!("Filter cleaned at intensity {intensity:.2}"),
                );
            }
            PlayerAction::AddShrimp { count } => {
                self.state.animal.adults_count =
                    self.state.animal.adults_count.saturating_add(count);
            }
            PlayerAction::RemoveShrimp { count } => {
                self.state.animal.adults_count =
                    self.state.animal.adults_count.saturating_sub(count);
            }
            PlayerAction::ChangePhotoperiod { hours } => {
                self.state.hardware.light.photoperiod_hours = hours;
            }
            PlayerAction::ChangeLightIntensity { intensity_index } => {
                self.state.hardware.light.intensity_index = intensity_index;
            }
            PlayerAction::ChangeHeaterSetpoint { setpoint_c } => {
                self.state.hardware.heater.setpoint_c = setpoint_c;
            }
            PlayerAction::ChangeAmbientTemperature { target_c } => {
                self.state.environment.ambient_temp_c = target_c;
            }
            PlayerAction::ChangeAeration { enabled, intensity } => {
                self.state.hardware.aeration.enabled = enabled;
                self.state.hardware.aeration.intensity = intensity;
            }
        }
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
        let clock = &self.state.environment;
        if clock.day == MAX_SIMULATION_DAY && clock.hour_of_day == 23 {
            return Err(SimError::ClockExhausted);
        }
        let pending = *self.pending.as_ref().map_err(Clone::clone)?;
        let projected = pending.after(&self.state, &action)?;
        if projected.particulate_g > pending.particulate_g
            && projected.particulate_g > *POOL_G.end()
        {
            return Err(SimError::QueuedFeedExceedsCapacity {
                max_grams: *POOL_G.end(),
            });
        }
        self.pending = Ok(projected);
        self.queued_actions.push_back(action);
        Ok(())
    }

    fn step_hours(&mut self, hours: u32) -> Result<(), SimError> {
        let mut next = self.clone();
        next.advance_hours(hours)?;
        *self = next;
        Ok(())
    }

    fn snapshot(&self) -> TankSnapshot {
        TankSnapshot::from_state(&self.state)
    }

    fn full_state(&self) -> &TankState {
        &self.state
    }
}

fn validate_action(state: &TankState, action: &PlayerAction, adults: u32) -> Result<u32, SimError> {
    action.validate()?;
    match action {
        PlayerAction::AddShrimp { count } => {
            let adults = adults.saturating_add(*count);
            if adults.saturating_add(state.animal.juveniles_count) > MAX_SHRIMP {
                return Err(SimError::ShrimpCapacityExceeded);
            }
            Ok(adults)
        }
        PlayerAction::RemoveShrimp { count } => {
            adults
                .checked_sub(*count)
                .ok_or(SimError::ShrimpRemovalExceedsAvailable {
                    requested: *count,
                    available: adults,
                })
        }
        PlayerAction::WaterChangePercent {
            source_profile_id, ..
        } => {
            systems::water_change::validate_source_profile(state, source_profile_id)?;
            Ok(adults)
        }
        _ => Ok(adults),
    }
}
