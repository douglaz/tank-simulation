use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{GlassCells, GlassPane, GlassPart, MAX_SIMULATION_DAY};

pub const MAX_SHRIMP: u32 = 10_000;
pub const MAX_FEED_GRAMS: f64 = 100.0;
/// Actions that may wait for the next hour. A keeper gives a few in an hour, and one rubbing of a pane is one action.
pub const MAX_QUEUED_ACTIONS: usize = 1000;
pub(crate) const MAX_INPUT_TEMP_C: f64 = 40.0;
/// Outflow that a filter can be set to, in tank volumes an hour. Twice the usual guideline of 5 to 10.
pub const MAX_FILTER_TURNOVERS_PER_HOUR: f64 = 20.0;
pub(crate) const MAX_FILTER_FLOW_LPH: f64 = 1.0e7;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum PlayerAction {
    Feed {
        grams: f64,
    },
    WaterChangePercent {
        percent: f64,
        source_profile_id: String,
    },
    TrimPlantsAndRemove {
        fraction: f64,
    },
    TrimPlantsAndLeaveCuttings {
        fraction: f64,
    },
    SiphonDetritus {
        fraction: f64,
    },
    CleanFilter {
        intensity: f64,
    },
    /// Turn the outflow of a running filter up or down, in volumes of the filled tank, its ground included.
    ChangeFilterFlow {
        turnovers_per_hour: f64,
    },
    /// Scrape algae and biofilm off a pane. They settle as fine detritus.
    CleanGlass {
        pane: GlassPane,
        fraction: f64,
        /// All of the pane if it is left out.
        #[serde(default, skip_serializing_if = "GlassPart::is_whole")]
        part: GlassPart,
    },
    AddShrimp {
        count: u32,
    },
    RemoveShrimp {
        count: u32,
    },
    ChangePhotoperiod {
        hours: f64,
    },
    ChangeLightIntensity {
        intensity_index: f64,
    },
    ChangeHeaterSetpoint {
        setpoint_c: f64,
    },
    ChangeAmbientTemperature {
        target_c: f64,
    },
    ChangeAeration {
        enabled: bool,
        intensity: f64,
    },
}

#[derive(Debug, Clone, Error, PartialEq)]
pub enum SimError {
    #[error("field `{field}` must be finite, got {value}")]
    NonFiniteValue { field: &'static str, value: f64 },
    #[error("field `{field}` must be non-negative, got {value}")]
    NegativeValue { field: &'static str, value: f64 },
    #[error("field `{field}` must be in the range 0.0..=1.0, got {value}")]
    FractionOutOfRange { field: &'static str, value: f64 },
    #[error("field `{field}` must be in the range 0.0..=100.0, got {value}")]
    PercentOutOfRange { field: &'static str, value: f64 },
    #[error("field `{field}` must be in the range 0.0..=24.0, got {value}")]
    HoursOutOfRange { field: &'static str, value: f64 },
    #[error("field `{field}` must be above 0.0 C, got {value}")]
    TemperatureTooLow { field: &'static str, value: f64 },
    #[error("{action}.{field} must be at most {MAX_INPUT_TEMP_C} C, got {value}")]
    TemperatureTooHigh {
        action: &'static str,
        field: &'static str,
        value: f64,
    },
    #[error("ChangeFilterFlow must be at most {MAX_FILTER_TURNOVERS_PER_HOUR} turnovers an hour, got {0}")]
    FilterFlowTooLarge(f64),
    #[error("Feed must be at most {MAX_FEED_GRAMS} g, got {0}")]
    FeedTooLarge(f64),
    #[error("pending Feed actions would exceed the {max_grams} g particulate organics limit")]
    QueuedFeedExceedsCapacity { max_grams: f64 },
    #[error("pending trims and wipes would exceed the {max_grams} g fine detritus limit")]
    QueuedCrumbsExceedCapacity { max_grams: f64 },
    #[error("at most {MAX_QUEUED_ACTIONS} actions may wait for the next hour")]
    QueueFull,
    #[error("total shrimp count must be at most {MAX_SHRIMP}, including queued AddShrimp actions")]
    ShrimpCapacityExceeded,
    #[error("simulation clock ends at day {MAX_SIMULATION_DAY}, hour 23")]
    ClockExhausted,
    #[error("CleanGlass.part has no cell of the pane")]
    EmptyGlassPart,
    #[error("source profile id must not be empty")]
    EmptySourceProfileId,
    #[error("invariant violation for `{field}` with value {value}")]
    InvariantViolation { field: &'static str, value: f64 },
    #[error("`{field}` has a length of {length} and may have at most {max}")]
    TooLong {
        field: &'static str,
        length: usize,
        max: usize,
    },
    #[error("`{lower_field}` ({lower_value}) must be less than `{upper_field}` ({upper_value})")]
    OrderingViolation {
        lower_field: &'static str,
        lower_value: f64,
        upper_field: &'static str,
        upper_value: f64,
    },
    #[error("unknown source water profile: `{id}`")]
    UnknownSourceProfile { id: String },
    #[error("invalid source water profile `{id}`: field `{field}` has invalid value {value}")]
    InvalidSourceProfile {
        id: String,
        field: &'static str,
        value: f64,
    },
    #[error(
        "save file version {actual} is newer than supported version {max_supported}; \
         upgrade the application to load this save"
    )]
    SchemaVersionTooNew { actual: u32, max_supported: u32 },
    #[error(
        "save file version {actual} is too old; \
         minimum supported version is {min_supported}; \
         re-create this save with a newer version of the application"
    )]
    SchemaVersionTooOld { actual: u32, min_supported: u32 },
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("deserialization error: {0}")]
    Deserialization(String),
    #[error("cannot remove {requested} shrimp, only {available} available")]
    ShrimpRemovalExceedsAvailable { requested: u32, available: u32 },
    #[error(
        "budget tracking detected unexplained {element} drift of {delta_mg} mg at tick {tick_index} (day {day}, hour {hour})"
    )]
    BudgetImbalance {
        element: &'static str,
        delta_mg: f64,
        tick_index: usize,
        day: u32,
        hour: u32,
    },
}

impl PlayerAction {
    pub fn validate(&self) -> Result<(), SimError> {
        match self {
            Self::Feed { grams } => {
                validate_non_negative("grams", *grams)?;
                if *grams > MAX_FEED_GRAMS {
                    return Err(SimError::FeedTooLarge(*grams));
                }
                Ok(())
            }
            Self::WaterChangePercent {
                percent,
                source_profile_id,
            } => {
                validate_percent("percent", *percent)?;
                if source_profile_id.trim().is_empty() {
                    Err(SimError::EmptySourceProfileId)
                } else {
                    Ok(())
                }
            }
            Self::TrimPlantsAndRemove { fraction }
            | Self::TrimPlantsAndLeaveCuttings { fraction }
            | Self::SiphonDetritus { fraction } => validate_fraction("fraction", *fraction),
            Self::CleanGlass { fraction, part, .. } => {
                validate_fraction("fraction", *fraction)?;
                if part.cells() == GlassCells::NONE {
                    return Err(SimError::EmptyGlassPart);
                }
                Ok(())
            }
            Self::CleanFilter { intensity } => validate_fraction("intensity", *intensity),
            Self::ChangeFilterFlow { turnovers_per_hour } => {
                validate_non_negative("turnovers_per_hour", *turnovers_per_hour)?;
                if *turnovers_per_hour > MAX_FILTER_TURNOVERS_PER_HOUR {
                    return Err(SimError::FilterFlowTooLarge(*turnovers_per_hour));
                }
                Ok(())
            }
            Self::AddShrimp { count } if *count > MAX_SHRIMP => {
                Err(SimError::ShrimpCapacityExceeded)
            }
            Self::AddShrimp { .. } | Self::RemoveShrimp { .. } => Ok(()),
            Self::ChangePhotoperiod { hours } => {
                validate_finite("hours", *hours)?;
                if (0.0..=24.0).contains(hours) {
                    Ok(())
                } else {
                    Err(SimError::HoursOutOfRange {
                        field: "hours",
                        value: *hours,
                    })
                }
            }
            Self::ChangeLightIntensity { intensity_index } => {
                validate_fraction("intensity_index", *intensity_index)
            }
            Self::ChangeHeaterSetpoint { setpoint_c } => {
                validate_temperature("ChangeHeaterSetpoint", "setpoint_c", *setpoint_c)
            }
            Self::ChangeAmbientTemperature { target_c } => {
                validate_temperature("ChangeAmbientTemperature", "target_c", *target_c)
            }
            Self::ChangeAeration { intensity, .. } => validate_fraction("intensity", *intensity),
        }
    }

    pub fn affects_habitat_registry(&self) -> bool {
        matches!(
            self,
            Self::TrimPlantsAndRemove { .. }
                | Self::TrimPlantsAndLeaveCuttings { .. }
                | Self::CleanFilter { .. }
                | Self::ChangeFilterFlow { .. }
                | Self::CleanGlass { .. }
                | Self::ChangeLightIntensity { .. }
                | Self::ChangeAeration { .. }
        )
    }
}

fn validate_non_negative(field: &'static str, value: f64) -> Result<(), SimError> {
    validate_finite(field, value)?;
    if value < 0.0 {
        Err(SimError::NegativeValue { field, value })
    } else {
        Ok(())
    }
}

fn validate_fraction(field: &'static str, value: f64) -> Result<(), SimError> {
    validate_finite(field, value)?;
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(SimError::FractionOutOfRange { field, value })
    }
}

fn validate_percent(field: &'static str, value: f64) -> Result<(), SimError> {
    validate_finite(field, value)?;
    if (0.0..=100.0).contains(&value) {
        Ok(())
    } else {
        Err(SimError::PercentOutOfRange { field, value })
    }
}

fn validate_temperature(
    action: &'static str,
    field: &'static str,
    value: f64,
) -> Result<(), SimError> {
    validate_finite(field, value)?;
    if value <= 0.0 {
        return Err(SimError::TemperatureTooLow { field, value });
    }
    if value > MAX_INPUT_TEMP_C {
        return Err(SimError::TemperatureTooHigh {
            action,
            field,
            value,
        });
    }
    Ok(())
}

fn validate_finite(field: &'static str, value: f64) -> Result<(), SimError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(SimError::NonFiniteValue { field, value })
    }
}
