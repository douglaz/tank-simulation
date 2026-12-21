use tank_core::PlayerAction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Feed,
    WaterChange,
    TrimAndRemove,
    TrimAndLeave,
    Siphon,
    CleanFilter,
    AddShrimp,
    RemoveShrimp,
    Photoperiod,
    LightIntensity,
    Heater,
    Ambient,
    Aeration,
}

impl ActionKind {
    pub const ALL: [Self; 13] = [
        Self::Feed,
        Self::WaterChange,
        Self::TrimAndRemove,
        Self::TrimAndLeave,
        Self::Siphon,
        Self::CleanFilter,
        Self::AddShrimp,
        Self::RemoveShrimp,
        Self::Photoperiod,
        Self::LightIntensity,
        Self::Heater,
        Self::Ambient,
        Self::Aeration,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Feed => "Feed",
            Self::WaterChange => "Water change",
            Self::TrimAndRemove => "Trim & remove",
            Self::TrimAndLeave => "Trim & leave",
            Self::Siphon => "Siphon detritus",
            Self::CleanFilter => "Clean filter",
            Self::AddShrimp => "Add shrimp",
            Self::RemoveShrimp => "Remove shrimp",
            Self::Photoperiod => "Photoperiod",
            Self::LightIntensity => "Light intensity",
            Self::Heater => "Heater setpoint",
            Self::Ambient => "Ambient temp",
            Self::Aeration => "Aeration",
        }
    }

    /// Field caption, initial value, and range hint. The engine owns validation.
    pub fn field(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Feed => ("Grams", "0.20", "0–100 g"),
            Self::WaterChange => ("Percent", "25.0", "0–100%"),
            Self::TrimAndRemove => ("Fraction", "0.25", "0–1, exported"),
            Self::TrimAndLeave => ("Fraction", "0.25", "0–1, to detritus"),
            Self::Siphon => ("Fraction", "0.30", "0–1"),
            Self::CleanFilter => ("Intensity", "0.50", "0–1"),
            Self::AddShrimp => ("Count", "5", "Whole number, 0–10,000"),
            Self::RemoveShrimp => ("Count", "2", "Whole number, up to available stock"),
            Self::Photoperiod => ("Hours", "8.0", "0–24 h"),
            Self::LightIntensity => ("Intensity", "0.70", "0–1"),
            Self::Heater => ("Setpoint (°C)", "24.0", "Above 0, up to 40 °C"),
            Self::Ambient => ("Target (°C)", "24.0", "Above 0, up to 40 °C"),
            Self::Aeration => ("Intensity", "0.40", "0–1"),
        }
    }

    pub fn build(self, input: &str, source: &str, enabled: bool) -> Result<PlayerAction, String> {
        let label = self.field().0;
        let number = || {
            input
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("{label} must be a number"))
        };
        let count = || {
            input
                .trim()
                .parse::<u32>()
                .map_err(|_| format!("{label} must be a whole number"))
        };
        let action = match self {
            Self::Feed => PlayerAction::Feed { grams: number()? },
            Self::WaterChange => PlayerAction::WaterChangePercent {
                percent: number()?,
                source_profile_id: source.into(),
            },
            Self::TrimAndRemove => PlayerAction::TrimPlantsAndRemove {
                fraction: number()?,
            },
            Self::TrimAndLeave => PlayerAction::TrimPlantsAndLeaveCuttings {
                fraction: number()?,
            },
            Self::Siphon => PlayerAction::SiphonDetritus {
                fraction: number()?,
            },
            Self::CleanFilter => PlayerAction::CleanFilter {
                intensity: number()?,
            },
            Self::AddShrimp => PlayerAction::AddShrimp { count: count()? },
            Self::RemoveShrimp => PlayerAction::RemoveShrimp { count: count()? },
            Self::Photoperiod => PlayerAction::ChangePhotoperiod { hours: number()? },
            Self::LightIntensity => PlayerAction::ChangeLightIntensity {
                intensity_index: number()?,
            },
            Self::Heater => PlayerAction::ChangeHeaterSetpoint {
                setpoint_c: number()?,
            },
            Self::Ambient => PlayerAction::ChangeAmbientTemperature {
                target_c: number()?,
            },
            Self::Aeration => PlayerAction::ChangeAeration {
                enabled,
                intensity: number()?,
            },
        };
        action.validate().map_err(|error| error.to_string())?;
        Ok(action)
    }
}
