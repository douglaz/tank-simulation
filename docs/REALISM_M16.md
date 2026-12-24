# Plant survival in the starting tanks

Plant health now follows the ratio of realized growth to tissue turnover.
Growth first pays for its nitrogen, phosphorus and carbon. The health index
moves toward the resulting growth-to-turnover ratio at the same response
rate in both directions, 0.06 per day by default. Each hour compares growth
with 1/24 of daily turnover, including hours in the dark and days when the
schedule changes. Growth above replacement can offset weak hours, and the
index stays between zero and one. A plant that steadily replaces 80% of its
daily turnover approaches a health index near 0.8 while it slowly loses mass.
A rosette can still display as healthy while losing a little mass late in a
run. In the routine-care run with seed 1001, the Medium Planted rosette went
from 5.9605 g on day 90 to 5.9492 g on day 180 and ended at 0.9329 health.
The display marks health at or above 0.7 as healthy and below 0.4 as dying.

Outside the daily turnover hour, the plant step updates only health in
darkness. It refreshes plant habitat and crowding during lit hours and daily
turnover. Schema 21 stores one response rate. When loading schema 19 or 20,
the previous recovery value becomes that rate and the previous decline value
is discarded.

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
all six starting guilds retain their biomass through day 180. The table spans
seeds 42, 7 and 1001. Relative growth uses `ln(final mass / initial mass) / days`.

| Tank and guild | Initial g | Day 90 g | Day 180 g | Lowest health from day 60 | Relative growth per day |
|---|---:|---:|---:|---:|---:|
| Nano Cycle stem | 1.80 | 2.00 | 2.19 | 0.96 | 0.00110 |
| Medium Planted stem | 5.40 | 7.82–7.86 | 9.55–9.58 | 0.97 | 0.00317–0.00318 |
| Medium Planted rosette | 5.40 | 5.95–5.96 | 5.95–5.96 | 0.92 | 0.00054–0.00055 |
| Warm Room stem | 3.24 | 4.54–4.55 | 5.68–5.69 | 0.96 | 0.00312–0.00313 |
| Bee Tank rosette | 7.29 | 7.57–7.58 | 7.82–7.83 | 0.97 | 0.00039–0.00040 |
| Sulawesi Tank stem | 0.91 | 1.05 | 1.19 | 0.96 | 0.00146–0.00147 |

Rates over 180 days in the starting tanks are below the short-term rates
reported for *Elodea canadensis* (0.009–0.049 per day) and the rooted rosette
*Eriocaulon aquaticum* (0.006–0.019 per day). The aquarium runs include
resource and crowding limits over a longer period. [Pagano and Titus (2004)](https://www.sciencedirect.com/science/article/abs/pii/S0304377004000129)

To repeat the full matrix, including alternate waters, unattended starts and
legacy saves starting at full and zero health, run the extended plant survival test.

```sh
nix develop -c cargo test --release --locked -p tank_harness --test plant_survival -- --include-ignored --nocapture
```

## Effect on shrimp

Shrimp eat periphyton and fine detritus, which includes plant litter. Runs of 120 days with 40 seeds, 10
starting adults and a 25% weekly water change compare shrimp survival before
and after this change:

| Tank | Daily feed g | Before | After |
|---|---:|---:|---:|
| Medium Planted | 0.02 | 89.2% | 81.8% |
| Medium Planted | 0.05 | 89.4% | 88.7% |
| Warm Room | 0.02 | 87.0% | 87.0% |
| Nano Cycle | 0.02 | 59.5% | 58.9% |

The Medium Planted drop at 0.02 g is a paired change of 7.4 percentage points
with a standard error of 0.5. In a separate 12-seed run, mean fine detritus and
shrimp condition were lower in each 30-day window, while the colony grew from 10
to more than 200 animals. More feed removed most of the difference. A food limit
in a large, lightly fed colony is a plausible explanation. The runs did not
isolate the share due to plant litter. The Nano Cycle difference is within its standard error.
