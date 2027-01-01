//! The choices behind a new tank, as the setup card shows them.

use serde_json::{json, Value};
use tank_core::SimSeed;
use tank_scenarios::{
    startup_defaults_for_scenario, startup_shrimp_suitability, startup_tank_for_shrimp,
    StartupHeaterPreset, StartupLightPreset, StartupMoss, StartupOverrides, StartupPlantSelection,
    StartupSubstrate,
};

use crate::{model::Tank, readings};

const NEOCARIDINA: &str = "neocaridina_davidi";
const SCENARIOS: &[&str] = &[
    "medium_planted",
    "bee_tank",
    "sulawesi_tank",
    "nano_cycle",
    "warm_room",
];
const SOURCE_WATERS: &[&str] = &[
    "soft_acidic",
    "moderate",
    "hard_shrimp",
    "ro_like",
    "bee_ro",
    "sulawesi_mineral",
];

const SIZES: [(f64, &str); 3] = [(0.8, "Compact"), (1.0, "Baseline"), (1.25, "Large")];
const FILLS: [f64; 3] = [0.75, 0.9, 1.0];
const STOCK: [u32; 5] = [0, 5, 10, 15, 20];

pub struct Setup {
    scenario: &'static str,
    pub seed: String,
    options: StartupOverrides,
    /// The choices the person made. A tank picked for a shrimp keeps those that do not decide
    /// whether it suits.
    picked: Vec<String>,
    /// Whether the person picked the tank.
    tank_picked: bool,
    /// What the last shrimp or fix changed besides the shrimp itself.
    changed: Option<String>,
}

/// Choices that decide the water a shrimp lives in.
const HABITAT: [&str; 3] = ["water", "substrate", "heater"];

/// A name for people from an ID such as `soft_acidic`.
pub fn plain(id: &str) -> String {
    match id {
        "bee_ro" => return "Bee shrimp water".into(),
        "sulawesi_mineral" => return "Sulawesi mineral water".into(),
        _ => {}
    }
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
        "bee_tank" => "Soft water that dark soil keeps acidic, 22 °C.",
        "sulawesi_tank" => "Rocks, few plants, warm hard water, 28 °C.",
        "warm_room" => "A 29 °C room, on gravel, with five shrimp.",
        _ => "",
    }
}

/// Below this KH the water holds too little carbon for stem plants to grow.
const STEM_KH_D: f64 = 0.5;

/// From here up, moss that is lit for six hours a day loses ground within a year in the two tanks
/// named in `thins`. In the others some moss gains at every heater and light on offer.
const MOSS_WARM_C: f64 = 28.0;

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
            picked: Vec::new(),
            tank_picked: false,
            changed: None,
        };
        setup.take("medium_planted")?;
        setup.options.shrimp_profile_id = Some(NEOCARIDINA.into());
        Ok(setup)
    }

    fn take(&mut self, scenario: &str) -> Result<(), String> {
        let id = SCENARIOS
            .iter()
            .find(|id| **id == scenario)
            .ok_or("Unknown tank.")?;
        self.options = startup_defaults_for_scenario(id).map_err(|error| error.to_string())?;
        self.scenario = id;
        Ok(())
    }

    /// Take `scenario` with its own starting choices. The shrimp stays.
    pub fn choose_scenario(&mut self, scenario: &str) -> Result<(), String> {
        let shrimp = self.options.shrimp_profile_id.clone();
        self.take(scenario)?;
        self.options.shrimp_profile_id = shrimp;
        self.tank_picked = true;
        self.picked.clear();
        self.changed = None;
        Ok(())
    }

    fn shrimp(&self) -> &str {
        self.options
            .shrimp_profile_id
            .as_deref()
            .unwrap_or(NEOCARIDINA)
    }

    fn reasons(&self) -> Result<Vec<String>, String> {
        startup_shrimp_suitability(self.scenario, self.options.clone())
            .map_err(|error| error.to_string())
    }

    /// Put `species` in the tank. While the person has not chosen a tank or its water, the one
    /// that suits the species comes with it; otherwise the tank stays and the page offers it.
    pub fn choose_shrimp(&mut self, species: &str) -> Result<(), String> {
        if !tank_data::shrimp_ids().contains(&species) {
            return Err("Unknown shrimp.".into());
        }
        self.options.shrimp_profile_id = Some(species.into());
        self.changed = None;
        let decided = self.tank_picked || HABITAT.iter().any(|id| self.picked(id));
        if !decided && !self.reasons()?.is_empty() {
            self.fit()?;
        }
        Ok(())
    }

    fn picked(&self, field: &str) -> bool {
        self.picked.iter().any(|id| id == field)
    }

    /// Switch to the tank that suits the shrimp, with its water, bed and heater. Every other
    /// choice the person made stays.
    pub fn fit(&mut self) -> Result<(), String> {
        let (fitted, changes) = self.fitted()?;
        *self = fitted;
        self.changed = Some(changes);
        Ok(())
    }

    /// The setup after [`Self::fit`], and what that changes.
    fn fitted(&self) -> Result<(Self, String), String> {
        let id = startup_tank_for_shrimp(self.shrimp())
            .map_err(|error| error.to_string())?
            .ok_or("No starting tank suits this shrimp.")?;
        let mut fitted = Self {
            scenario: self.scenario,
            seed: self.seed.clone(),
            options: StartupOverrides::default(),
            picked: self.picked.clone(),
            tank_picked: false,
            changed: None,
        };
        fitted.take(id)?;
        fitted.options.shrimp_profile_id = Some(self.shrimp().into());
        fitted
            .picked
            .retain(|field| !HABITAT.contains(&field.as_str()));
        let before = self.choices();
        for choice in &before {
            let field = choice["id"].as_str().unwrap_or_default();
            if let (true, Some(index)) = (fitted.picked(field), choice["selected"].as_u64()) {
                fitted.set(field, index as usize)?;
            }
        }
        let shown = |choice: &Value| {
            let index = choice["selected"].as_u64().unwrap_or(0) as usize;
            choice["options"][index].as_str().unwrap_or("").to_owned()
        };
        let mut changes: Vec<String> = before
            .iter()
            .zip(fitted.choices())
            .filter(|(old, new)| old["selected"] != new["selected"])
            .map(|(_, new)| {
                let label = new["label"].as_str().unwrap_or("");
                format!("{}: {}", label, shown(&new))
            })
            .collect();
        if id != self.scenario {
            changes.insert(0, format!("Tank: {}", plain(id)));
        }
        Ok((fitted, changes.join(" · ")))
    }

    /// Take the person's choice for one field.
    pub fn choose(&mut self, field: &str, index: usize) -> Result<(), String> {
        self.set(field, index)?;
        if !self.picked(field) {
            self.picked.push(field.into());
        }
        self.changed = None;
        Ok(())
    }

    fn set(&mut self, field: &str, index: usize) -> Result<(), String> {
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
            "substrate" => at(&StartupSubstrate::ALL, index)?.apply(options),
            "plants" => options.plant_selection = Some(at(&StartupPlantSelection::ALL, index)?),
            "moss" => options.moss = Some(at(&StartupMoss::ALL, index)?),
            "light" => options.light_preset = Some(at(&StartupLightPreset::ALL, index)?),
            "heater" => options.heater_preset = Some(at(&StartupHeaterPreset::ALL, index)?),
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
        Tank::open(self.scenario, seed, self.options.clone())
    }

    /// The tank these choices make, whatever the seed field holds, for the
    /// picture behind the setup card.
    pub fn preview(&self) -> Result<Tank, String> {
        let seed = self.seed().unwrap_or(SimSeed(0));
        Tank::open(self.scenario, seed, self.options.clone())
    }

    fn seed(&self) -> Option<SimSeed> {
        self.seed.trim().parse().ok().map(SimSeed)
    }

    /// The shrimp's needs, and what to do when these choices do not meet them. `preview` is the
    /// tank they make.
    pub fn view(&self, preview: &Tank) -> Value {
        let reasons = self.reasons().unwrap_or_default();
        let mismatch = (!reasons.is_empty()).then(|| {
            let fix = self.fitted().ok();
            json!({
                "reasons": reasons,
                "fix": fix.map(|(fitted, changes)| json!({
                    "label": if fitted.scenario == self.scenario {
                        "Put its water and equipment right".into()
                    } else {
                        format!("Use the {} instead", plain(fitted.scenario).to_lowercase())
                    },
                    "changes": changes,
                })),
            })
        });
        let stems = matches!(
            self.options.plant_selection,
            Some(StartupPlantSelection::FastStemOnly | StartupPlantSelection::BothGuilds)
        );
        let starved = stems && preview.snapshot().kh_d < STEM_KH_D;
        let notes = [
            (
                starved,
                "Stem plants may shrink in water this soft. Rosettes cope better.",
            ),
            (
                self.thins(preview),
                "Moss may thin out: this water, heat and light feed less of it.",
            ),
        ];
        let notes: Vec<_> = notes.iter().filter(|(on, _)| *on).map(|n| n.1).collect();
        let mut choices = self.choices();
        let switches = choices.split_off(choices.len() - 2);
        json!({
            "seed": self.seed,
            "shrimp": readings::species(preview),
            "mismatch": mismatch,
            "changed": self.changed,
            "scenarios": SCENARIOS
                .iter()
                .map(|id| json!({
                    "id": id,
                    "name": plain(id),
                    "about": about(id),
                    "selected": *id == self.scenario,
                }))
                .collect::<Vec<_>>(),
            "fields": choices,
            "plant_note": (!notes.is_empty()).then(|| notes.join(" ")),
            "switches": switches,
        })
    }

    /// Whether the moss weighs less after a year of the usual care. A grown cover does in every tank.
    fn thins(&self, preview: &Tank) -> bool {
        let now = preview.snapshot();
        let warm = now.ambient_temp_c >= MOSS_WARM_C
            || (now.heater_enabled && now.heater_setpoint_c >= MOSS_WARM_C);
        match self.options.moss {
            Some(StartupMoss::Plenty) => true,
            Some(StartupMoss::Some) => {
                warm && now.photoperiod_hours <= 6.0
                    && matches!(self.scenario, "nano_cycle" | "warm_room")
            }
            _ => false,
        }
    }

    /// Every field, then the two switches.
    fn choices(&self) -> Vec<Value> {
        let options = &self.options;
        let on_off = || vec!["Off".into(), "On".into()];
        vec![
            preset(
                "size",
                "Tank size",
                &SIZES.map(|(scale, _)| scale),
                Some(options.geometry.size_scale),
                |scale| {
                    let name = SIZES.iter().find(|(size, _)| *size == scale);
                    name.map_or("", |(_, name)| name).into()
                },
            ),
            preset(
                "fill",
                "Water level",
                &FILLS,
                Some(options.geometry.fill_ratio),
                |ratio| format!("{:.0}%", ratio * 100.0),
            ),
            preset(
                "water",
                "Source water",
                SOURCE_WATERS,
                options.source_water_profile_id.as_deref(),
                plain,
            ),
            preset(
                "substrate",
                "Substrate",
                &StartupSubstrate::ALL,
                StartupSubstrate::of(options),
                |bed| bed.name().into(),
            ),
            preset(
                "plants",
                "Plants",
                &StartupPlantSelection::ALL,
                options.plant_selection,
                |selection| plants(selection).into(),
            ),
            preset("moss", "Moss", &StartupMoss::ALL, options.moss, |moss| {
                moss.label().into()
            }),
            preset(
                "stock",
                "Adult shrimp",
                &STOCK,
                options.initial_adult_shrimp_count,
                |count| count.to_string(),
            ),
            preset(
                "light",
                "Light each day",
                &StartupLightPreset::ALL,
                options.light_preset,
                |light| format!("{} hours", light.hours()),
            ),
            preset(
                "heater",
                "Heater",
                &StartupHeaterPreset::ALL,
                options.heater_preset,
                |heater| match heater.setpoint_c() {
                    Some(celsius) => format!("{celsius} °C"),
                    None => "Off".into(),
                },
            ),
            field(
                "filter",
                "Filter",
                on_off(),
                options.filter_enabled.map(usize::from),
            ),
            field(
                "aeration",
                "Air pump",
                on_off(),
                options.aeration_enabled.map(usize::from),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(setup: &Setup) -> Value {
        setup.view(&setup.preview().unwrap())
    }

    #[test]
    fn every_option_starts_a_tank_and_shows_as_selected() {
        let mut setup = Setup::new("42".into()).unwrap();
        for scenario in SCENARIOS {
            setup.choose_scenario(scenario).unwrap();
            for choice in setup.choices() {
                assert!(choice["selected"].is_u64(), "{scenario}: {choice}");
                let id = choice["id"].as_str().unwrap();
                for index in 0..choice["options"].as_array().unwrap().len() {
                    setup.choose(id, index).unwrap();
                    setup.start().unwrap();
                    let choices = setup.choices();
                    let now = choices.iter().find(|c| c["id"] == id).unwrap();
                    assert_eq!(now["selected"], index, "{id}");
                }
                assert!(setup.choose(id, 99).is_err());
            }
        }
    }

    #[test]
    fn stems_in_very_soft_water_get_a_note() {
        let mut setup = Setup::new("42".into()).unwrap();
        for scenario in SCENARIOS {
            setup.choose_scenario(scenario).unwrap();
            assert!(view(&setup)["plant_note"].is_null(), "{scenario}");
        }
        setup.choose_scenario("bee_tank").unwrap();
        for (index, selection) in StartupPlantSelection::ALL.iter().enumerate() {
            setup.choose("plants", index).unwrap();
            let stems = plants(*selection).starts_with("Stem");
            assert_eq!(view(&setup)["plant_note"].is_string(), stems);
        }
    }

    #[test]
    fn moss_that_would_thin_out_gets_a_note() {
        let mut setup = Setup::new("42".into()).unwrap();
        let note = |setup: &Setup| {
            view(setup)["plant_note"]
                .as_str()
                .is_some_and(|n| n.contains("Moss"))
        };
        for (scenario, warm) in [("nano_cycle", 5), ("warm_room", 0), ("bee_tank", 5)] {
            setup.choose_scenario(scenario).unwrap();
            for (moss, thins) in [(0, false), (1, scenario != "bee_tank"), (2, true)] {
                setup.choose("moss", moss).unwrap();
                setup.choose("heater", warm).unwrap();
                setup.choose("light", 0).unwrap();
                assert_eq!(note(&setup), thins, "{scenario} {moss}");
                setup.choose("light", 2).unwrap();
                assert_eq!(note(&setup), moss == 2, "{scenario} {moss}");
            }
        }
    }

    #[test]
    fn a_shrimp_brings_its_tank_until_the_person_has_chosen_one() {
        let mut setup = Setup::new("42".into()).unwrap();
        setup.choose("stock", 4).unwrap();
        setup.choose_shrimp("caridina_dennerli").unwrap();
        let brought = view(&setup);
        assert_eq!(setup.scenario, "sulawesi_tank");
        assert!(brought["mismatch"].is_null());
        assert!(brought["changed"]
            .as_str()
            .unwrap()
            .contains("Heater: 28 °C"));
        assert_eq!(setup.options.initial_adult_shrimp_count, Some(20));

        // A tank picked by hand stays, and one tap fixes it without losing the stock.
        setup.choose_scenario("medium_planted").unwrap();
        setup.choose("stock", 1).unwrap();
        setup.choose_shrimp("caridina_logemanni").unwrap();
        assert_eq!(setup.scenario, "medium_planted");
        let told = view(&setup);
        assert!(told["mismatch"]["reasons"][0]
            .as_str()
            .unwrap()
            .contains("suits Bee shrimp"));
        setup.fit().unwrap();
        assert!(view(&setup)["mismatch"].is_null());
        assert_eq!(setup.scenario, "bee_tank");
        assert_eq!(setup.options.initial_adult_shrimp_count, Some(5));
    }

    /// The drawings and the engine must name the same animals at the same size.
    #[test]
    fn every_species_is_drawn_and_every_drawing_has_a_species() {
        let source = include_str!("../www/tank/species.js");
        let source = &source[source.find("export const SPECIES").unwrap()..];
        let source = &source[..source.find("export const LATIN").unwrap()];
        let mut drawn = Vec::new();
        for entry in source.split("    id: '").skip(1) {
            let id = entry.split('\'').next().unwrap();
            let after = |key: &str| entry[entry.find(key).unwrap() + key.len()..].trim_start();
            let lengths = |key| -> f64 {
                let list = after(key).trim_start_matches('[');
                let list = &list[..list.find(']').unwrap()];
                list.split(',')
                    .map(|n| n.trim().parse::<f64>().unwrap())
                    .sum()
            };
            let preset = tank_data::load_shrimp(id).expect("a drawing without a species");
            // Crosses of bee and tiger shrimp are drawn by themselves and live as bee shrimp.
            let latin = after("latin: '").split('\'').next().unwrap();
            if !latin.contains('×') {
                assert_eq!(latin, preset.species);
                let mean = (lengths("female: ") + lengths("\n    male: ")) / 4.0;
                let length = tank_data::shrimp_length_cm(id).unwrap();
                assert!(
                    (mean - length).abs() < 1e-9,
                    "{id}: {mean} drawn, {length} simulated"
                );
            }
            drawn.push(id);
        }
        for id in tank_data::shrimp_ids() {
            assert!(drawn.contains(id), "{id} is not drawn");
        }
    }
}
