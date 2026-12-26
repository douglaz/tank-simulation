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

Nitrite peak responded most to the NOB maximum rate. Lowering it by 10%
raised the peak by 0.0109 mg N/L on average. Increasing the rate had a
smaller effect in the opposite direction. Attached algae's maximum
growth had the largest normalized effect on final algae biomass, then fast-stem maximum growth.

The hatch success ceiling ranked first for population-wide survival. Raising it
by 10% lowered mean survival by 0.94 percentage points, with a paired seed
standard deviation of 0.80 percentage points. Increasing the ceiling also
changes who enters the population through hatching, so the response combines
recruitment and mortality. The 10% increase to baseline daily mortality lowered
mean survival by 0.81 percentage points, with paired spread of 0.82 points.
These are responses of the planted setup over 120 simulated days. Different
stock, feed, durations and perturbation sizes can change the rankings.
