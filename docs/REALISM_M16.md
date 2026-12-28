# Plant survival in the starting tanks

Plant health now follows the ratio of realized growth to tissue turnover.
Growth pays for its carbon, and since [M33](REALISM_M33.md#the-term) it follows the nitrogen and phosphorus that the tissue holds. The health index
moves toward the resulting growth-to-turnover ratio at the same response
rate in both directions, 0.06 per day by default. Each hour compares growth
with 1/24 of daily turnover, including hours in the dark and days when the
schedule changes. Growth above replacement can offset weak hours, and the
index stays between zero and one. A plant that steadily replaces 80% of its
daily turnover approaches a health index near 0.8 while it slowly loses mass.
A rosette can still display as healthy while losing a little mass late in a
run. In the routine-care run with seed 42, the Medium Planted rosette went
from 6.0914 g on day 90 to 6.0742 g on day 180 and ended at 0.9170 health, before [M33](REALISM_M33.md).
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
  store runs down. Uptake draws from tracked inventories. [Madsen and Cedergreen (2002)](https://doi.org/10.1046/j.1365-2427.2002.00802.x)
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

With the feed that the page gives, 0.02 g per day or [less for small species](REALISM_M32.md#the-ration), and a weekly 25% water change using the setup water,
all six starting guilds retain their biomass through day 180. The table spans
seeds 42, 7 and 1001, last measured with [M33](REALISM_M33.md). Relative growth uses `ln(final mass / initial mass) / days`.

| Tank and guild | Initial g | Day 90 g | Day 180 g | Lowest health from day 60 | Relative growth per day |
|---|---:|---:|---:|---:|---:|
| Nano Cycle stem | 1.80 | 2.18 | 2.25 | 0.96 | 0.00125 |
| Medium Planted stem | 5.40 | 8.63–8.64 | 10.83–10.85 | 0.97 | 0.00387–0.00388 |
| Medium Planted rosette | 5.40 | 6.16 | 6.55 | 0.97 | 0.00108 |
| Warm Room stem | 3.24 | 4.87–4.88 | 5.83–5.96 | 0.96 | 0.00327–0.00338 |
| Bee Tank rosette | 7.29 | 8.11 | 8.88 | 0.97 | 0.00110 |
| Sulawesi Tank stem | 0.91 | 2.00 | 3.29–3.31 | 0.96 | 0.00713–0.00716 |

Rates over 180 days in the starting tanks are below the short-term rates
reported for *Elodea canadensis* (0.009–0.049 per day) and the rooted rosette
*Eriocaulon aquaticum* (0.006–0.019 per day). The aquarium runs include
resource and crowding limits over a longer period. [Pagano and Titus (2004)](https://www.sciencedirect.com/science/article/abs/pii/S0304377004000129)

The Sulawesi Tank [stands on aged planted soil](REALISM_M32.md#the-bed-of-the-sulawesi-tank) since M32. Its stems [live on gravel too](REALISM_M33.md) since M33. A shorter run of the usual suite holds every guild of the starting tanks, and those stems, to their mass over a year.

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
