use tank_core::{GlassPane, GlassPart, PlayerAction};

use crate::quick::Equipment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Feed,
    WaterChange,
    TrimAndRemove,
    TrimAndLeave,
    Siphon,
    CleanFilter,
    FilterFlow,
    CleanGlass,
    AddShrimp,
    RemoveShrimp,
    Photoperiod,
    LightIntensity,
    Heater,
    Ambient,
    Aeration,
}

impl ActionKind {
    pub const ALL: [Self; 15] = [
        Self::Feed,
        Self::WaterChange,
        Self::TrimAndRemove,
        Self::TrimAndLeave,
        Self::Siphon,
        Self::CleanFilter,
        Self::FilterFlow,
        Self::CleanGlass,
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
            Self::FilterFlow => "Filter flow",
            Self::CleanGlass => "Clean glass",
            Self::AddShrimp => "Add shrimp",
            Self::RemoveShrimp => "Remove shrimp",
            Self::Photoperiod => "Photoperiod",
            Self::LightIntensity => "Light intensity",
            Self::Heater => "Heater setpoint",
            Self::Ambient => "Ambient temp",
            Self::Aeration => "Aeration",
        }
    }

    /// Field caption, the usual value of all but the feed, and range hint. The engine owns validation.
    pub fn field(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Feed => ("Grams", "", "0–100 g"),
            Self::WaterChange => ("Percent", "25.0", "0–100%"),
            Self::TrimAndRemove => ("Fraction", "0.25", "0–1, exported"),
            Self::TrimAndLeave => ("Fraction", "0.25", "0–1, to detritus"),
            Self::Siphon => ("Fraction", "0.30", "0–1"),
            Self::CleanFilter => ("Intensity", "0.50", "0–1"),
            Self::FilterFlow => ("Tank volumes per hour", "10", "0–20, gentle 2"),
            Self::CleanGlass => ("Fraction", "1.0", "0–1, to detritus"),
            Self::AddShrimp => ("Count", "5", "Whole number, 0–10,000"),
            Self::RemoveShrimp => ("Count", "2", "Whole number, up to available stock"),
            Self::Photoperiod => ("Hours", "8.0", "0–24 h"),
            Self::LightIntensity => ("Intensity", "0.70", "0–1"),
            Self::Heater => ("Setpoint (°C)", "24.0", "Above 0, up to 40 °C"),
            Self::Ambient => ("Target (°C)", "24.0", "Above 0, up to 40 °C"),
            Self::Aeration => ("Intensity", "0.40", "0–1"),
        }
    }

    /// The field text to begin with: what the Feed button gives, a setting as `planned` has it, or the usual amount.
    pub fn opening(self, planned: &Equipment) -> String {
        let usual = self.field().1;
        let Some(now) = planned.setting(self) else {
            return usual.into();
        };
        // As it is, but for last digits that are left from the reckoning.
        let short = (now * 1e9).round() / 1e9;
        let near = (short - now).abs() < 1e-12 * now.abs().max(1.0);
        let text = if near { short } else { now }.to_string();
        // A file may hold a setting that no care can give.
        match self.build(&text, "", true, (GlassPane::Front, GlassPart::Whole)) {
            Ok(_) => text,
            Err(_) => usual.into(),
        }
    }

    /// The kind and field text that `build` turns back into `action`.
    pub fn split(action: &PlayerAction) -> (Self, String) {
        use PlayerAction::*;
        let (kind, value) = match action {
            Feed { grams } => (Self::Feed, *grams),
            WaterChangePercent { percent, .. } => (Self::WaterChange, *percent),
            TrimPlantsAndRemove { fraction } => (Self::TrimAndRemove, *fraction),
            TrimPlantsAndLeaveCuttings { fraction } => (Self::TrimAndLeave, *fraction),
            SiphonDetritus { fraction } => (Self::Siphon, *fraction),
            CleanFilter { intensity } => (Self::CleanFilter, *intensity),
            ChangeFilterFlow { turnovers_per_hour } => (Self::FilterFlow, *turnovers_per_hour),
            CleanGlass { fraction, .. } => (Self::CleanGlass, *fraction),
            AddShrimp { count } => return (Self::AddShrimp, count.to_string()),
            RemoveShrimp { count } => return (Self::RemoveShrimp, count.to_string()),
            ChangePhotoperiod { hours } => (Self::Photoperiod, *hours),
            ChangeLightIntensity { intensity_index } => (Self::LightIntensity, *intensity_index),
            ChangeHeaterSetpoint { setpoint_c } => (Self::Heater, *setpoint_c),
            ChangeAmbientTemperature { target_c } => (Self::Ambient, *target_c),
            ChangeAeration { intensity, .. } => (Self::Aeration, *intensity),
        };
        (kind, value.to_string())
    }

    /// Short text such as "Water change 30 % · moderate".
    pub fn describe(action: &PlayerAction) -> String {
        let (kind, value) = Self::split(action);
        let unit = match kind {
            Self::Feed => " g",
            Self::WaterChange => " %",
            Self::Photoperiod => " h",
            Self::FilterFlow => " volumes/h",
            Self::Heater | Self::Ambient => " °C",
            _ => "",
        };
        let mut text = format!("{} {value}{unit}", kind.label());
        match action {
            PlayerAction::WaterChangePercent {
                source_profile_id, ..
            } => text += &format!(" · {}", source_profile_id.replace('_', " ")),
            PlayerAction::ChangeAeration { enabled: false, .. } => text += " · off",
            PlayerAction::CleanGlass { pane, part, .. } => {
                text += &format!(" · {pane}");
                if !part.is_whole() {
                    text += &format!(", {part}");
                }
            }
            _ => {}
        }
        text
    }

    pub fn build(
        self,
        input: &str,
        source: &str,
        enabled: bool,
        (pane, part): (GlassPane, GlassPart),
    ) -> Result<PlayerAction, String> {
        let label = self.field().0;
        let input = input.trim();
        let number = || {
            input
                .parse::<f64>()
                .map_err(|_| format!("{label} must be a number"))
        };
        let count = || {
            input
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
            Self::FilterFlow => PlayerAction::ChangeFilterFlow {
                turnovers_per_hour: number()?,
            },
            Self::CleanGlass => PlayerAction::CleanGlass {
                pane,
                fraction: number()?,
                part,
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
