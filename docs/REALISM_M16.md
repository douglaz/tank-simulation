# Plant survival in the starting tanks

Plant health now follows the ratio of realized growth to tissue turnover.
Growth first pays for its nitrogen, phosphorus and carbon. The health index
moves toward the resulting growth-to-turnover ratio at 0.03 per day for
recovery and 0.04 per day for decline. During scheduled light each hour pays
its share of daily turnover. A tank without a light schedule gets one
zero-growth update each day. Growth above replacement can offset weak hours,
and the index stays between zero and one.

## Growth and turnover

- The saturating photosynthesis response uses mean light within a
  representative 30 cm foliage layer above the substrate. Deeper water
  attenuates the light before it reaches the canopy. This height is an
  aquarium plant-size approximation. The photoperiod scales growth up to
  the ten-hour reference cap. [Pedersen, Colmer and Sand-Jensen (2013)](https://doi.org/10.3389/fpls.2013.00140), [Rotala](https://tropica.com/products/rotala-rotundifolia-033), [Cryptocoryne](https://tropica.com/products/cryptocoryne-wendtii-green-109-tc)
- Rooted rosettes weight each nitrogen and phosphorus pathway by its
  nutrient availability. Leaves supply a greater fraction as the
  corresponding root store runs down. Uptake still draws from tracked
  inventories and returns any unused nutrient to its source. [Madsen and Cedergreen (2002)](https://doi.org/10.1046/j.1365-2427.2002.00802.x)
- Hourly gas fluxes represent metabolic respiration in both guilds.
  Daily losses to detritus represent detached tissue. The legacy
  `plant_respiration_fraction_per_day` key sets additional attrition of
  unanchored shoots, now 0.005 per day by default. Root habitat quality and
  the substrate uptake bias reduce rosette shoot attrition and protect
  belowground tissue. A fully rooted rosette has a 70% leaf share of
  whole-plant mass, based on dry biomass in a *Vallisneria* stand.
  The rooting, loss and health coefficients are simulator heuristics.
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
| Nano Cycle stem | 1.80 | 2.00 | 2.20 | 1.00 | 0.00112 |
| Medium Planted stem | 5.40 | 7.82–7.84 | 9.59–9.63 | 0.99 | 0.00319–0.00322 |
| Medium Planted rosette | 5.40 | 5.95–5.96 | 5.95–5.96 | 0.92 | 0.00054–0.00055 |
| Warm Room stem | 3.24 | 4.55–4.56 | 5.70–5.71 | 1.00 | 0.00314–0.00315 |

Rates over 180 days in the starting tanks are below the short-term rates
reported for *Elodea canadensis* (0.009–0.049 per day) and the rooted rosette
*Eriocaulon aquaticum* (0.006–0.019 per day). The aquarium runs include
resource and crowding limits over a longer period. [Pagano and Titus (2004)](https://www.sciencedirect.com/science/article/abs/pii/S0304377004000129)

To repeat the full matrix, including alternate waters, unattended starts and
recovery from saved zero health, run the extended plant survival test.

```sh
nix develop -c cargo test --release --locked -p tank_harness --test plant_survival -- --include-ignored --nocapture
```
