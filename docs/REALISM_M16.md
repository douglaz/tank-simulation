# Plant survival in the starting tanks

Plant health now follows the ratio of realized growth to tissue turnover.
Growth first pays for its nitrogen, phosphorus and carbon. The health index
moves toward the resulting growth-to-turnover ratio. Recovery and decline
both default to 0.06 per day, so the same response weights growth in the
light and deficits in the dark. Each hour compares growth with 1/24
of daily turnover, including hours in the dark and days when the schedule
changes. Growth above replacement can offset weak hours, and the index stays
between zero and one. A plant that steadily replaces 80% of its daily turnover
approaches a health index near 0.8 while it slowly loses mass. The display
marks health at or above 0.7 as healthy and health below 0.4 as dying.

## Growth and turnover

- The saturating photosynthesis response uses mean light within a foliage
  layer up to 30 cm tall above the substrate, capped at the water depth.
  Water above the canopy attenuates the light before it reaches the leaves.
  The 30 cm ceiling is a heuristic screened against the starting-tank targets.
  Published sizes support its scale. The photoperiod scales growth up to
  the ten-hour reference cap. [Pedersen, Colmer and Sand-Jensen (2013)](https://doi.org/10.3389/fpls.2013.00140), [Rotala](https://tropica.com/products/rotala-rotundifolia-033), [Cryptocoryne](https://tropica.com/products/cryptocoryne-wendtii-green-109-tc)
- Foliar uptake is documented in submerged freshwater macrophytes. The exact
  split of nitrogen and phosphorus between leaves and roots is a heuristic
  screened against the starting-tank targets. It weights each pathway by
  nutrient availability, so leaves supply a greater fraction as the root
  store runs down. Uptake draws from tracked inventories and returns unused
  nutrients to their sources. [Madsen and Cedergreen (2002)](https://doi.org/10.1046/j.1365-2427.2002.00802.x)
- Hourly gas fluxes represent metabolic respiration in both guilds.
  Both daily losses already routed detached tissue to detritus before M16.
  The default shoot attrition rate under the legacy
  `plant_respiration_fraction_per_day` key was halved from 0.01 to 0.005
  per day after screening against the starting-tank targets. The rooting
  formula and its 0.65 divisor are also screened heuristics. The formula
  combines the normalized substrate uptake bias and habitat quality, with
  depth support increasing from zero on a bare bottom to full support at
  3 cm, the shallowest packaged bed. Fully rooted rosettes use a 70% leaf
  share drawn from the dry biomass of one *Vallisneria* stand.
  [Caraco and Cole (2002), Table 1](https://www.caryinstitute.org/sites/default/files/public/reprints/trapa_vs_vall.pdf#page=3)

The [M9 carbon uptake distinction](REALISM_M9.md#experiment-and-sensitivity-plant-carbon-guilds)
still applies. Sediment CO₂ can substantially support some rooted rosettes,
and that mechanism would need a tracked sediment carbon supply. [Winkel and Borum (2009)](https://pubmed.ncbi.nlm.nih.gov/19218581/)

## Starting tanks under routine care

With 0.02 g feed per day and a weekly 25% water change using the setup water,
all four starting guilds retain their biomass through day 180. The table spans
seeds 42, 7 and 1001. Relative growth uses `ln(final mass / initial mass) / days`.

| Tank and guild | Initial g | Day 90 g | Day 180 g | Lowest health from day 60 | Relative growth per day |
|---|---:|---:|---:|---:|---:|
| Nano Cycle stem | 1.80 | 2.00 | 2.19 | 0.96 | 0.00110 |
| Medium Planted stem | 5.40 | 7.81–7.84 | 9.57–9.58 | 0.97 | 0.00318–0.00319 |
| Medium Planted rosette | 5.40 | 5.95–5.96 | 5.95–5.96 | 0.92 | 0.00054–0.00055 |
| Warm Room stem | 3.24 | 4.54–4.55 | 5.68–5.69 | 0.96 | 0.00312–0.00313 |

Rates over 180 days in the starting tanks are below the short-term rates
reported for *Elodea canadensis* (0.009–0.049 per day) and the rooted rosette
*Eriocaulon aquaticum* (0.006–0.019 per day). The aquarium runs include
resource and crowding limits over a longer period. [Pagano and Titus (2004)](https://www.sciencedirect.com/science/article/abs/pii/S0304377004000129)

To repeat the full matrix, including alternate waters, unattended starts and
recovery from saved zero health, run the extended plant survival test.

```sh
nix develop -c cargo test --release --locked -p tank_harness --test plant_survival -- --include-ignored --nocapture
```
