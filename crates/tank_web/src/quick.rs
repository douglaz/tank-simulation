//! One-tap care for the Overview, and the light and air settings it toggles.

use std::mem::discriminant;

use tank_core::{GlassPane, GlassPart, PlayerAction, TankGeometry, TankState};
use tank_scenarios::{usual_feed_g, FILTER_FLOW_TURNOVERS_PER_HOUR};

use crate::action::ActionKind;

pub(crate) const HOUR_S: f64 = 3_600.0;
const DAY_S: f64 = 24.0 * HOUR_S;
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

/// Outflow of the filter. The surface of a tank of 60 cm lies nearly still with the gentle one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Gentle,
    Normal,
    Strong,
}

impl Flow {
    pub const ALL: [Self; 3] = [Self::Gentle, Self::Normal, Self::Strong];

    /// In tank volumes an hour: as keepers of shrimp run a sponge filter, as every new tank starts, and half as much
    /// again.
    fn turnovers_per_hour(self) -> f64 {
        match self {
            Self::Gentle => 0.2 * FILTER_FLOW_TURNOVERS_PER_HOUR,
            Self::Normal => FILTER_FLOW_TURNOVERS_PER_HOUR,
            Self::Strong => 1.5 * FILTER_FLOW_TURNOVERS_PER_HOUR,
        }
    }

    /// The one that moves so much, if any does. A file, a rule or the form may set another flow.
    fn of(turnovers_per_hour: f64) -> Option<Self> {
        let same =
            |flow: &Self| (turnovers_per_hour / flow.turnovers_per_hour() - 1.0).abs() < 0.01;
        Self::ALL.into_iter().find(same)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Gentle => "gentle",
            Self::Normal => "normal",
            Self::Strong => "strong",
        }
    }
}

/// A tank's light, air, filter and heat settings, with what light and air return to when switched on, and the usual feed.
#[derive(Clone, Debug, PartialEq)]
pub struct Equipment {
    /// Whether the light works at all. Only a save can hold one that does not,
    /// and no care action changes it.
    has_light: bool,
    photoperiod_h: Level,
    light: Level,
    air: Level,
    /// Outflow, if there is a filter.
    filter_lph: Option<f64>,
    geometry: TankGeometry,
    heater_c: f64,
    room_c: f64,
    feed_g: f64,
}

impl Equipment {
    pub(crate) fn new(state: &TankState) -> Self {
        let hardware = &state.hardware;
        let mut equipment = Self {
            has_light: hardware.light.enabled,
            photoperiod_h: Level::new(hardware.light.photoperiod_hours, DEFAULT_PHOTOPERIOD_H),
            light: Level::new(hardware.light.intensity_index, DEFAULT_LIGHT),
            air: Level::new(0.0, DEFAULT_AIR),
            filter_lph: (hardware.filter.enabled).then_some(hardware.filter.flow_lph),
            geometry: state.geometry.clone(),
            heater_c: hardware.heater.setpoint_c,
            room_c: state.environment.ambient_temp_c,
            feed_g: usual_feed_g(&state.shrimp_params),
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
            PlayerAction::ChangeFilterFlow { turnovers_per_hour } => {
                let lph = self.geometry.filter_flow_lph(turnovers_per_hour);
                self.filter_lph = self.filter_lph.map(|_| lph);
            }
            PlayerAction::ChangeHeaterSetpoint { setpoint_c } => self.heater_c = setpoint_c,
            PlayerAction::ChangeAmbientTemperature { target_c } => self.room_c = target_c,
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

    /// What this has for `kind`, or gives by the Feed button. None for an amount that no tank sets, and without a filter.
    pub(crate) fn setting(&self, kind: ActionKind) -> Option<f64> {
        match kind {
            ActionKind::Feed => Some(self.feed_g),
            ActionKind::FilterFlow => self.turnovers_per_hour(),
            ActionKind::Photoperiod => Some(self.photoperiod_h.now),
            ActionKind::LightIntensity => Some(self.light.now),
            ActionKind::Heater => Some(self.heater_c),
            ActionKind::Ambient => Some(self.room_c),
            // Air that is off keeps what it comes back on at.
            ActionKind::Aeration => Some(self.air.last_on),
            _ => None,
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

    /// Tank volumes that a filter moves in an hour, if there is one.
    pub(crate) fn turnovers_per_hour(&self) -> Option<f64> {
        let volume_l = self.geometry.gross_water_volume_l();
        self.filter_lph.map(|lph| lph / volume_l)
    }

    pub fn flow(&self) -> Option<Flow> {
        self.turnovers_per_hour().and_then(Flow::of)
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
    Flow(Flow),
}

/// What a tap did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickResult {
    Queued,
    /// The same tap was still waiting for the next hour and no longer is.
    TakenBack,
}

impl QuickAction {
    pub const ALL: [Self; 13] = [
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
        Self::Flow(Flow::Gentle),
        Self::Flow(Flow::Normal),
        Self::Flow(Flow::Strong),
    ];

    /// The button text; a toggle names what a tap does to `planned`.
    pub fn label(self, planned: &Equipment) -> String {
        let text = match self {
            Self::Glass(pane, GlassPart::Whole) => return format!("Clean {pane}"),
            Self::Glass(pane, part) => return format!("Clean {part} of {pane}"),
            Self::Rub(pane) => return format!("Rub {pane}"),
            Self::Flow(flow) => return format!("Filter flow {}", flow.name()),
            Self::Feed => return format!("Feed {} g", planned.feed_g),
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
        matches!(
            self,
            Self::Light | Self::Air | Self::Glass(..) | Self::Flow(_)
        )
    }

    /// Whether this and `other` set the same thing, so that only the later one counts.
    pub(crate) fn replaces(self, other: Self) -> bool {
        self == other || matches!((self, other), (Self::Flow(_), Self::Flow(_)))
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
            // Whichever it is, since each replaces the others.
            PlayerAction::ChangeFilterFlow { .. } => Some(Self::Flow(Flow::Normal)),
            _ => None,
        }
    }

    /// The tap that would have queued `care` alone, as `planned` stood before it. A light that came on by two settings
    /// may have got the first of them in the Care tab, so only the second is sure to be of a tap.
    pub(crate) fn that_queued(care: &PlayerAction, planned: &Equipment) -> Option<Self> {
        let quick = match care {
            PlayerAction::CleanGlass { pane, part, .. } => match part {
                GlassPart::Cells(_) => return Some(Self::Rub(*pane)),
                _ => Self::Glass(*pane, *part),
            },
            PlayerAction::ChangeFilterFlow { turnovers_per_hour } => {
                Self::Flow(Flow::of(*turnovers_per_hour)?)
            }
            action => Self::toggle_for(action)?,
        };
        let does = quick.actions(planned, "");
        let [does] = does.as_slice() else {
            return None;
        };
        let was_tapped = if quick == Self::Light && !planned.light_on() {
            // A save does not hold what a light that is off returns to, so what counts is that the care switches it on.
            let mut after = planned.clone();
            after.apply(care);
            discriminant(care) == discriminant(does) && after.light_on()
        } else {
            care == does
        };
        was_tapped.then_some(quick)
    }

    pub fn available(self, planned: &Equipment) -> bool {
        match self {
            Self::Light => planned.has_light,
            Self::Flow(_) => planned.filter_lph.is_some(),
            _ => true,
        }
    }

    /// What a tap queues. The light goes off by its photoperiod alone, so its
    /// intensity stays in the tank.
    pub fn actions(self, planned: &Equipment, source: &str) -> Vec<PlayerAction> {
        match self {
            Self::Feed => vec![PlayerAction::Feed {
                grams: planned.feed_g,
            }],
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
            Self::Flow(flow) => vec![PlayerAction::ChangeFilterFlow {
                turnovers_per_hour: flow.turnovers_per_hour(),
            }],
            // Its strokes come with [`crate::model::Tank::rub`].
            Self::Rub(_) => Vec::new(),
        }
    }
}
