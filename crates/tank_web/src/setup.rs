//! The choices behind a new tank, as the setup card shows them.

use serde_json::{json, Value};
use tank_core::SimSeed;
use tank_scenarios::{
    startup_defaults_for_scenario, StartupHeaterPreset, StartupLightPreset, StartupOverrides,
    StartupPlantSelection, StartupSubstratePreset,
};

use crate::model::Tank;

// The browser setup catalog is extended when the species and layout controls arrive.
const SCENARIOS: &[&str] = &["nano_cycle", "medium_planted", "warm_room"];
const SOURCE_WATERS: &[&str] = &["soft_acidic", "moderate", "hard_shrimp", "ro_like"];
const HEATERS: &[StartupHeaterPreset] = &[
    StartupHeaterPreset::Off,
    StartupHeaterPreset::Celsius24,
    StartupHeaterPreset::Celsius25,
    StartupHeaterPreset::Celsius26,
];

const SIZES: [(f64, &str); 3] = [(0.8, "Compact"), (1.0, "Baseline"), (1.25, "Large")];
const FILLS: [f64; 3] = [0.75, 0.9, 1.0];
const STOCK: [u32; 5] = [0, 5, 10, 15, 20];

pub struct Setup {
    scenario: &'static str,
    pub seed: String,
    options: StartupOverrides,
}

/// A name for people from an ID such as `soft_acidic`.
pub fn plain(id: &str) -> String {
    let mut text = id.replace('_', " ");
    if let Some(first) = text.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    text
}

fn about(scenario: &str) -> &'static str {
    match scenario {
        "nano_cycle" => "Small, on sand, no shrimp yet. Watch the filter mature.",
        "medium_planted" => "Established and planted, with ten shrimp.",
        "warm_room" => "A 29 °C room, on gravel, with five shrimp.",
        _ => "",
    }
}

fn substrate(preset: StartupSubstratePreset) -> &'static str {
    match preset {
        StartupSubstratePreset::InertSand => "Sand",
        StartupSubstratePreset::InertGravel => "Gravel",
        StartupSubstratePreset::ActivePlanted => "Planted soil",
        StartupSubstratePreset::ActivePlantedWithCoarsePorous => "Planted soil on porous rock",
    }
}

fn plants(selection: StartupPlantSelection) -> &'static str {
    match selection {
        StartupPlantSelection::FastStemOnly => "Stem plants",
        StartupPlantSelection::RootFeedingRosetteOnly => "Rosette plants",
        StartupPlantSelection::BothGuilds => "Stems and rosettes",
        StartupPlantSelection::None => "None",
    }
}

/// One choice: its options and which is selected, or none of them.
fn field(id: &str, label: &str, options: Vec<String>, selected: Option<usize>) -> Value {
    json!({ "id": id, "label": label, "options": options, "selected": selected })
}

fn preset<T: Copy + PartialEq>(
    id: &str,
    label: &str,
    all: &[T],
    value: Option<T>,
    name: impl Fn(T) -> String,
) -> Value {
    let selected = all.iter().position(|&option| Some(option) == value);
    field(id, label, all.iter().copied().map(name).collect(), selected)
}

impl Setup {
    pub fn new(seed: String) -> Result<Self, String> {
        let mut setup = Self {
            scenario: "",
            seed,
            options: StartupOverrides::default(),
        };
        setup.choose_scenario("medium_planted")?;
        Ok(setup)
    }

    /// Take `scenario` with its own starting choices.
    pub fn choose_scenario(&mut self, scenario: &str) -> Result<(), String> {
        let id = SCENARIOS
            .iter()
            .find(|id| **id == scenario)
            .ok_or("Unknown tank.")?;
        self.options = startup_defaults_for_scenario(id).map_err(|error| error.to_string())?;
        self.scenario = id;
        Ok(())
    }

    pub fn choose(&mut self, field: &str, index: usize) -> Result<(), String> {
        fn at<T: Copy>(all: &[T], index: usize) -> Result<T, String> {
            all.get(index)
                .copied()
                .ok_or_else(|| "No such option.".into())
        }
        let options = &mut self.options;
        match field {
            "water" => {
                let source = at(SOURCE_WATERS, index)?;
                options.source_water_profile_id = Some(source.into());
            }
            "size" => options.geometry.size_scale = at(&SIZES, index)?.0,
            "fill" => options.geometry.fill_ratio = at(&FILLS, index)?,
            "substrate" => {
                options.substrate_preset = Some(at(&StartupSubstratePreset::ALL, index)?);
            }
            "plants" => options.plant_selection = Some(at(&StartupPlantSelection::ALL, index)?),
            "light" => options.light_preset = Some(at(&StartupLightPreset::ALL, index)?),
            "heater" => options.heater_preset = Some(at(HEATERS, index)?),
            "stock" => options.initial_adult_shrimp_count = Some(at(&STOCK, index)?),
            "filter" => options.filter_enabled = Some(at(&[false, true], index)?),
            "aeration" => options.aeration_enabled = Some(at(&[false, true], index)?),
            _ => return Err("No such choice.".into()),
        }
        Ok(())
    }

    pub fn start(&self) -> Result<Tank, String> {
        let seed = self
            .seed()
            .ok_or("Seed must be a whole number from 0 to 18446744073709551615.")?;
        Tank::start(self.scenario, seed, self.options.clone())
    }

    /// The tank these choices make, whatever the seed field holds, for the
    /// picture behind the setup card.
    pub fn preview(&self) -> Result<Tank, String> {
        let seed = self.seed().unwrap_or(SimSeed(0));
        Tank::start(self.scenario, seed, self.options.clone())
    }

    fn seed(&self) -> Option<SimSeed> {
        self.seed.trim().parse().ok().map(SimSeed)
    }

    pub fn view(&self) -> Value {
        let options = &self.options;
        let on_off = || vec!["Off".into(), "On".into()];
        json!({
            "seed": self.seed,
            "scenarios": SCENARIOS
                .iter()
                .map(|id| json!({
                    "id": id,
                    "name": plain(id),
                    "about": about(id),
                    "selected": *id == self.scenario,
                }))
                .collect::<Vec<_>>(),
            "fields": [
                preset("size", "Tank size", &SIZES.map(|(scale, _)| scale),
                    Some(options.geometry.size_scale), |scale| {
                        let name = SIZES.iter().find(|(size, _)| *size == scale);
                        name.map_or("", |(_, name)| name).into()
                    }),
                preset("fill", "Water level", &FILLS, Some(options.geometry.fill_ratio),
                    |ratio| format!("{:.0}%", ratio * 100.0)),
                preset("water", "Source water", SOURCE_WATERS,
                    options.source_water_profile_id.as_deref(), plain),
                preset("substrate", "Substrate", &StartupSubstratePreset::ALL,
                    options.substrate_preset, |preset| substrate(preset).into()),
                preset("plants", "Plants", &StartupPlantSelection::ALL,
                    options.plant_selection, |selection| plants(selection).into()),
                preset("stock", "Adult shrimp", &STOCK,
                    options.initial_adult_shrimp_count, |count| count.to_string()),
                preset("light", "Light each day", &StartupLightPreset::ALL,
                    options.light_preset, |light| format!("{} hours", light.hours())),
                preset("heater", "Heater", HEATERS,
                    options.heater_preset, |heater| match heater.setpoint_c() {
                        Some(celsius) => format!("{celsius} °C"),
                        None => "Off".into(),
                    }),
            ],
            "switches": [
                field("filter", "Filter", on_off(), options.filter_enabled.map(usize::from)),
                field("aeration", "Air pump", on_off(), options.aeration_enabled.map(usize::from)),
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_starts_a_tank_and_shows_as_selected() {
        let mut setup = Setup::new("42".into()).unwrap();
        for scenario in SCENARIOS {
            setup.choose_scenario(scenario).unwrap();
            let view = setup.view();
            let choices = [&view["fields"], &view["switches"]].map(|v| v.as_array().unwrap());
            for choice in choices.into_iter().flatten() {
                assert!(choice["selected"].is_u64(), "{scenario}: {choice}");
                let id = choice["id"].as_str().unwrap();
                for index in 0..choice["options"].as_array().unwrap().len() {
                    setup.choose(id, index).unwrap();
                    setup.start().unwrap();
                    let view = setup.view();
                    let mut now = [&view["fields"], &view["switches"]]
                        .into_iter()
                        .flat_map(|v| v.as_array().unwrap());
                    let now = now.find(|c| c["id"] == id).unwrap();
                    assert_eq!(now["selected"], index, "{id}");
                }
                assert!(setup.choose(id, 99).is_err());
            }
        }
        for seed in ["", "-1", "1.5", "18446744073709551616"] {
            setup.seed = seed.into();
            assert!(setup.start().is_err(), "{seed}");
            assert!(setup.preview().is_ok());
        }
    }
}
