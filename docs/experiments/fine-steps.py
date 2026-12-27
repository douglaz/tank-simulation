"""Build the reference of docs/REALISM_M28.md: the engine with plants, algae and water in 60 steps an hour of light.

    python3 docs/experiments/fine-steps.py DIR

writes the engine of f89838d, the last one before the hour was solved, to DIR and changes it there. Each step reads
light, nutrients and carbon anew. Programs built in DIR then read STEPS, the steps an hour (60), and CHEM: with 0, gas
exchange, respiration and the fixed photosynthesis stay at the end of the hour. The terms of M27 are at 618adc5.
"""

import io
import subprocess
import sys
import tarfile

REVISION = sys.argv[2] if len(sys.argv) > 2 else "f89838d"
tar = subprocess.run(["git", "archive", REVISION], check=True, capture_output=True).stdout
tarfile.open(fileobj=io.BytesIO(tar)).extractall(sys.argv[1], filter="data")
CORE = sys.argv[1] + "/crates/tank_core/src/"


def change(text, *pairs):
    for old, new in pairs:
        assert text.count(old) == 1, (text.count(old), old)
        text = text.replace(old, new)
    return text


def edit(name, *pairs):
    text = open(CORE + name).read()
    open(CORE + name, "w").write(change(text, *pairs))


edit("lib.rs", ("pub mod engine;", """/// Steps of an hour of light, and whether the chemistry of the water runs in them.
pub(crate) fn fine_steps() -> (u32, bool) {
    static K: std::sync::OnceLock<(u32, bool)> = std::sync::OnceLock::new();
    let read = |name: &str, usual: u32| {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual)
    };
    *K.get_or_init(|| (read("STEPS", 60).max(1), read("CHEM", 1) == 1))
}
pub mod engine;"""))

# Plants lose tissue by the share of the hour that a step covers.
edit("systems/plant_growth.rs",
     ("    daily: bool,\n    carbon_budget", "    daily: bool,\n    hour_share: f64,\n    carbon_budget"),
     ("        1.0 / 24.0,\n        *carbon_budget", "        hour_share / 24.0,\n        *carbon_budget"))
for name, old, new in (
    ("systems/plant_growth.rs", "&dark, false, &mut carbon", "&dark, false, 1.0, &mut carbon"),
    ("systems/chemistry.rs", "&canopy, false, carbon,", "&canopy, false, 1.0, carbon,"),
):
    text = open(CORE + name).read()
    open(CORE + name, "w").write(text.replace(old, new))

# So do gas exchange, respiration and the fixed photosynthesis.
TAKES = "    state: &mut TankState,\n    light_fraction: f64,\n) -> "
TAKES_SHARE = "    state: &mut TankState,\n    light_fraction: f64,\n    hour_share: f64,\n) -> "
STEP = "step_hourly_chemistry_with_exposure"
edit("systems/chemistry.rs",
     (TAKES + "Option<(ElementBudget", TAKES_SHARE + "Option<(ElementBudget"),
     (TAKES + "(BudgetDelta", TAKES_SHARE + "(BudgetDelta"),
     (f"fn {STEP}(state: &mut TankState, light_fraction: f64) {{\n    apply_hourly_chemistry(state, light_fraction);",
      f"fn {STEP}(state: &mut TankState, light_fraction: f64, hour_share: f64) {{\n"
      "    apply_hourly_chemistry(state, light_fraction, hour_share);"),
     (f"{STEP}(state, u8::from(light_on).into());", f"{STEP}(state, u8::from(light_on).into(), 1.0);"),
     ("apply_hourly_chemistry(state, light_fraction) else", "apply_hourly_chemistry(state, light_fraction, hour_share) else"),
     ("hourly_chemistry_budget(state, u8::from(light_on).into()).0",
      "hourly_chemistry_budget(state, u8::from(light_on).into(), 1.0).0"),
     ("    let respiration_dic_mg = state", "    let respiration_dic_mg = hour_share * state"),
     ("    let photosynthesis_dic_mg = if light_fraction > 0.0 {\n        state",
      "    let photosynthesis_dic_mg = if light_fraction > 0.0 {\n        hour_share * state"),
     ("k_la_co2.min(1.0) *", "(hour_share * k_la_co2).min(1.0) *"))

# The engine repeats growth and chemistry. Turnover of the day comes with the last step.
text = open(CORE + "engine.rs").read()
start = text.index("        let lit_share = systems::light::daily_light_share(&self.state, light_fraction);\n")
middle = text.index("        // Step 9: update DIC, alkalinity, and pH.\n")
end = text.index("        // Step 10 / 11-partial: update dissolved oxygen")
grow = change(text[start:middle],
              ("daily_light_share(&self.state, light_fraction)", "daily_light_share(&self.state, light_fraction) * part"),
              ("daily_producer_turnover,\n                &mut growth_carbon,\n                |guild",
               "daily_producer_turnover,\n                part,\n                &mut growth_carbon,\n                |guild"))
water = text[middle:end]
pass_on = "                        light_fraction,\n"
assert water.count(pass_on) == 2
water = water.replace(pass_on, pass_on + "                        chem_part,\n")
text = text[:start] + """        let (fine, with_water) = crate::fine_steps();
        let steps = if light_fraction > 0.0 { fine } else { 1 };
        let part = 1.0 / f64::from(steps);
        let last_hour = daily_producer_turnover;
        for step in 1..=steps {
        let daily_producer_turnover = last_hour && step == steps;
""" + grow + """        if !with_water && step < steps { continue; }
        let chem_part = if with_water { part } else { 1.0 };
""" + water + "        }\n" + text[end:]
open(CORE + "engine.rs", "w").write(text)
