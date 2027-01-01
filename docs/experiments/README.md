# Shipped experiment reports

Reproduce these reports with the [experiment runner](../EXPERIMENTS.md) and
the [shipped manifests](../../experiments).

| Study | Manifest | Report |
|---|---|---|
| M5 ranking proxies | [realism-proxies.toml](../../experiments/realism-proxies.toml) | [Realism proxies](realism-proxies.md) |
| Nitrogen start-up against three aquaria | [Frozen split](nitrogen-startup-evaluation.md) | [Nitrogen start-up](nitrogen-startup.md) |
| Empirical comparison with persistence and pre-M5 | [Frozen evaluation](empirical-evaluation.md) | [Empirical comparison](empirical-comparison.md) |
| Warm tank aeration | [reaeration.toml](../../experiments/reaeration.toml) | [Reaeration](reaeration.md) |
| Continuous versus save-and-resume | [reproducibility.toml](../../experiments/reproducibility.toml) | [Reproducibility](reproducibility.md) |
| Filter area and flow, shrimp stock and feed | [biofilter-cycling.toml](../../experiments/biofilter-cycling.toml) | [Biofilter cycling](biofilter-cycling.md) |
| Water change interval and percentage | [husbandry.toml](../../experiments/husbandry.toml) | [Husbandry](husbandry.md) |
| One-at-a-time process parameter changes | [sensitivity.toml](../../experiments/sensitivity.toml) | [Sensitivity](sensitivity.md) |
| Guild-differentiated free CO₂ vs bicarbonate plant carbon use (M9) | [plant-carbon-guilds.toml](../../experiments/plant-carbon-guilds.toml) | [Plant carbon guilds](plant-carbon-guilds.md) |
| Shrimp acute osmotic shock and ionic acclimation (M9) | [osmotic-acclimation.toml](../../experiments/osmotic-acclimation.toml) | [Osmotic acclimation](osmotic-acclimation.md) |
| Active substrate CEC ammonium exchange and aquasoil leaching (M9) | [aquasoil-leaching.toml](../../experiments/aquasoil-leaching.toml) | [Aquasoil leaching](aquasoil-leaching.md) |
| Aerator strength and pH in soft and hard water (M11) | [co2-exchange.toml](../../experiments/co2-exchange.toml) | [CO₂ exchange](co2-exchange.md) |

## Reading the shipped sensitivity study

Each parameter was moved by 10% down and up. The planted tank ran 120 days on 5 seeds each time. What moves a
result most, by the tables of the [report](sensitivity.md):

| Result | Most | Then |
|---|---|---|
| `shrimp_survival_fraction` | `hatch_success_base` | `periphyton_max_growth_rate_per_day` |
| `peak_nitrite_mg_n_per_l` | `nob_vmax_mg_n_per_g_per_hour` | `aob_vmax_mg_n_per_g_per_hour` |
| `final_algae_biomass_g` | `periphyton_max_growth_rate_per_day` | `hatch_success_base` |

- **Nitrite** peaks 0.0143 mg N/L higher when the bacteria that take it are 10% slower, and 0.0112 lower when they are
  10% faster. That is about as much in percent as the change.
- **Algae** answer at nearly twice the change in their own growth. Faster stems leave less of them. Hatching stands
  second by its mean alone: algae end higher whether more or fewer eggs hatch, by little more than seeds scatter.
- **Survival has no clear order.** Its largest change is 6 of 100 shrimp, and between seeds the changes scatter by up to 7.
  Survival even rises whether algae grow slower or faster.

The setup, its stock, food and time, and the size of the changes all decide the order. A test compares the names in
this table with the report.
