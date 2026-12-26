//! One-tap care for the Overview, and the light and air settings it toggles.

use tank_core::{GlassPane, GlassPart, PlayerAction, TankState};

pub(crate) const HOUR_S: f64 = 3_600.0;
const DAY_S: f64 = 24.0 * HOUR_S;
const FEED_G: f64 = 0.02;
const SHRIMP: u32 = 5;
const WATER_PERCENT: f64 = 25.0;
const DEFAULT_PHOTOPERIOD_H: f64 = 8.0;
const DEFAULT_LIGHT: f64 = 0.70;
const DEFAULT_AIR: f64 = 0.40;
/// When a tank without light opens.
const DARK_OPENING_HOUR: u8 = 8;

/// The source water to select for a tank that offers `sources`: `preferred`
/// when it is among them, else `moderate`, else the first.
pub fn preferred_source<'a>(
    preferred: Option<&str>,
    sources: impl Iterator<Item = &'a str>,
) -> &'a str {
    let sources: Vec<&str> = sources.collect();
    let offered = |wanted| sources.iter().find(|id| **id == wanted);
    preferred
        .and_then(offered)
        .or_else(|| offered("moderate"))
        .or(sources.first())
        .copied()
        .unwrap_or_default()
}

/// A level that is off at zero and comes back on at its last positive value.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    now: f64,
    last_on: f64,
}

impl Level {
    fn new(now: f64, last_on: f64) -> Self {
        let last_on = if now > 0.0 { now } else { last_on };
        Self { now, last_on }
    }

    fn set(&mut self, now: f64) {
        *self = Self::new(now, self.last_on);
    }

    fn is_on(self) -> bool {
        self.now > 0.0
    }
}

/// A tank's light and air settings, with what each returns to when switched on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equipment {
    /// Whether the light works at all. Only a save can hold one that does not,
    /// and no care action changes it.
    has_light: bool,
    photoperiod_h: Level,
    light: Level,
    air: Level,
}

impl Equipment {
    pub(crate) fn new(state: &TankState) -> Self {
        let hardware = &state.hardware;
        let mut equipment = Self {
            has_light: hardware.light.enabled,
            photoperiod_h: Level::new(hardware.light.photoperiod_hours, DEFAULT_PHOTOPERIOD_H),
            light: Level::new(hardware.light.intensity_index, DEFAULT_LIGHT),
            air: Level::new(0.0, DEFAULT_AIR),
        };
        equipment.set_air(hardware.aeration.enabled, hardware.aeration.intensity);
        equipment
    }

    pub(crate) fn apply(&mut self, action: &PlayerAction) {
        match *action {
            PlayerAction::ChangePhotoperiod { hours } => self.photoperiod_h.set(hours),
            PlayerAction::ChangeLightIntensity { intensity_index } => {
                self.light.set(intensity_index)
            }
            PlayerAction::ChangeAeration { enabled, intensity } => self.set_air(enabled, intensity),
            _ => {}
        }
    }

    /// An intensity sent with aeration disabled is still remembered.
    fn set_air(&mut self, enabled: bool, intensity: f64) {
        self.air.set(intensity);
        if !enabled {
            self.air.now = 0.0;
        }
    }

    pub fn light_on(&self) -> bool {
        self.has_light && self.photoperiod_h.is_on() && self.light.is_on()
    }

    /// Whether the lamp shines at `clock_s`, in seconds since day 0, 00:00.
    pub fn lit_at(&self, clock_s: f64) -> bool {
        self.lit_hours()
            .is_some_and(|[on, off]| (on * HOUR_S..off * HOUR_S).contains(&(clock_s % DAY_S)))
    }

    /// When the lamp next goes on or off after `clock_s`, if it ever does.
    pub fn next_switch(&self, clock_s: f64) -> Option<f64> {
        let [on, off] = self.lit_hours().filter(|[on, _]| *on > 0.0)?;
        let midnight = clock_s - clock_s % DAY_S;
        [on, off, on + 24.0]
            .map(|hour| midnight + hour * HOUR_S)
            .into_iter()
            .find(|&at| at > clock_s)
    }

    /// When the light goes on and off, in hours of the day, if it does. As the
    /// engine has it: centred on noon.
    pub fn lit_hours(&self) -> Option<[f64; 2]> {
        let half = self.photoperiod_h.now.min(24.0) / 2.0;
        self.light_on().then_some([12.0 - half, 12.0 + half])
    }

    /// The hour at which a new tank opens: its first lit one.
    pub fn opening_hour(&self) -> u8 {
        (0..24)
            .find(|&hour| self.lit_at(f64::from(hour) * HOUR_S))
            .unwrap_or(DARK_OPENING_HOUR)
    }

    pub(crate) fn light_intensity(&self) -> f64 {
        self.light.now
    }

    pub fn air_on(&self) -> bool {
        self.air.is_on()
    }

    pub(crate) fn air_intensity(&self) -> f64 {
        self.air.now
    }

    /// Short text such as "Light: night (8h/d) · Air: off" for the `planned`
    /// equipment, which says where the readings still lag behind it.
    pub fn status(&self, planned: &Self, clock_s: f64) -> String {
        let light = if !planned.light_on() {
            "off".into()
        } else if planned.lit_at(clock_s) {
            "on".into()
        } else {
            format!("night ({}h/d)", planned.photoperiod_h.now)
        };
        let air = if planned.air_on() { "on" } else { "off" };
        let lag = |same: bool| if same { "" } else { ", readings follow" };
        format!(
            "Light: {light}{} · Air: {air}{}",
            lag(self.light_on() == planned.light_on()),
            lag(self.air_on() == planned.air_on()),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickAction {
    Feed,
    AddShrimp,
    Light,
    WaterChange,
    Air,
    /// Scrape a pane, or a part of it, clean.
    Glass(GlassPane, GlassPart),
    /// Rub a pane clean where the pointer went.
    Rub(GlassPane),
}

/// What a tap did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickResult {
    Queued,
    /// The same tap was still waiting for the next hour and no longer is.
    TakenBack,
}

impl QuickAction {
    pub const ALL: [Self; 10] = [
        Self::Feed,
        Self::AddShrimp,
        Self::Light,
        Self::WaterChange,
        Self::Air,
        Self::Glass(GlassPane::Front, GlassPart::Whole),
        Self::Glass(GlassPane::Back, GlassPart::Whole),
        Self::Glass(GlassPane::Left, GlassPart::Whole),
        Self::Glass(GlassPane::Right, GlassPart::Whole),
        Self::Glass(GlassPane::All, GlassPart::Whole),
    ];

    /// The button text; a toggle names what a tap does to `planned`.
    pub fn label(self, planned: &Equipment) -> String {
        let text = match self {
            Self::Glass(pane, GlassPart::Whole) => return format!("Clean {pane}"),
            Self::Glass(pane, part) => return format!("Clean {part} of {pane}"),
            Self::Rub(pane) => return format!("Rub {pane}"),
            Self::Feed => "Feed 0.02 g",
            Self::AddShrimp => "+5 shrimp",
            Self::Light if planned.light_on() => "Light off",
            Self::Light => "Light on",
            Self::WaterChange => "25% water change",
            Self::Air if planned.air_on() => "Air off",
            Self::Air => "Air on",
        };
        text.into()
    }

    /// The same on `part` of the pane, if this cleans one.
    pub fn with_part(self, part: GlassPart) -> Self {
        match self {
            Self::Glass(pane, _) => Self::Glass(pane, part),
            other => other,
        }
    }

    /// Whether a second tap within the hour takes the first back.
    pub(crate) fn undoable(self) -> bool {
        matches!(self, Self::Light | Self::Air | Self::Glass(..))
    }

    /// Whether what this toggles is on in `equipment`.
    pub(crate) fn is_on(self, equipment: &Equipment) -> Option<bool> {
        match self {
            Self::Light => Some(equipment.light_on()),
            Self::Air => Some(equipment.air_on()),
            _ => None,
        }
    }

    /// The toggle for the equipment that `action` sets.
    pub(crate) fn toggle_for(action: &PlayerAction) -> Option<Self> {
        match action {
            PlayerAction::ChangePhotoperiod { .. } | PlayerAction::ChangeLightIntensity { .. } => {
                Some(Self::Light)
            }
            PlayerAction::ChangeAeration { .. } => Some(Self::Air),
            _ => None,
        }
    }

    pub fn available(self, planned: &Equipment) -> bool {
        self != Self::Light || planned.has_light
    }

    /// What a tap queues. The light goes off by its photoperiod alone, so its
    /// intensity stays in the tank.
    pub fn actions(self, planned: &Equipment, source: &str) -> Vec<PlayerAction> {
        match self {
            Self::Feed => vec![PlayerAction::Feed { grams: FEED_G }],
            Self::AddShrimp => vec![PlayerAction::AddShrimp { count: SHRIMP }],
            Self::Light if planned.light_on() => {
                vec![PlayerAction::ChangePhotoperiod { hours: 0.0 }]
            }
            Self::Light => {
                let mut actions = Vec::new();
                if !planned.photoperiod_h.is_on() {
                    actions.push(PlayerAction::ChangePhotoperiod {
                        hours: planned.photoperiod_h.last_on,
                    });
                }
                if !planned.light.is_on() {
                    actions.push(PlayerAction::ChangeLightIntensity {
                        intensity_index: planned.light.last_on,
                    });
                }
                actions
            }
            Self::WaterChange => vec![PlayerAction::WaterChangePercent {
                percent: WATER_PERCENT,
                source_profile_id: source.into(),
            }],
            Self::Air => vec![PlayerAction::ChangeAeration {
                enabled: !planned.air_on(),
                intensity: planned.air.last_on,
            }],
            Self::Glass(pane, part) => vec![PlayerAction::CleanGlass {
                pane,
                fraction: 1.0,
                part,
            }],
            // Its strokes come with [`crate::model::Tank::rub`].
            Self::Rub(_) => Vec::new(),
        }
    }
}
