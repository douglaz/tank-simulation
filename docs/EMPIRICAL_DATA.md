# Empirical data and comparison

The original comparison covers nitrogen in one newly established freshwater fish
aquarium and dissolved oxygen in one instrumented goldfish recirculating
aquaculture system (RAS). [Frozen evaluation and scenario assumptions](experiments/empirical-evaluation.md)
and [generated results](experiments/empirical-comparison.md).

## Nitrogen start-up across three aquaria

The [diagnosis](NITROGEN_STARTUP.md) traces the early TAN decline and
nitrite accumulation. The [frozen split](experiments/nitrogen-startup-evaluation.md)
and [generated comparison](experiments/nitrogen-startup.md) add McKnight
aquaria 1 and 2 for calibration through week 3. Aquarium 3 was held out
of fitting. Its previous results were known. All three use the same
0.1 g/d feed proxy and low-biomass cycling fixture in 75.7 L.

| Aquarium and temperature | Stock MAE | Fitted MAE | Persistence MAE |
|---|---|---|---|
| 1, 27 °C | 0.228 / 0.345 / 0.381 | 0.150 / 0.283 / 0.619 | 0.160 / 0.465 / 0.433 |
| 2, 23 °C | 0.070 / 0.080 / 0.910 | 0.031 / 0.074 / 0.820 | 0.030 / 0.439 / 1.000 |
| 3, 24 °C | 0.709 / 0.303 / 3.110 | 0.721 / 0.357 / 3.564 | 0.626 / 0.390 / 3.650 |

Each cell gives TAN / nitrite / nitrate in mg N/L. Stock has the rates of M6.
Tanks 1 and 2 each have only one numeric follow-up for TAN and two
for nitrite. The fitted pair lowered the mean scaled calibration score
from 0.42645 to 0.34100. In aquarium 3 it reduced the maximum predicted
nitrite during weeks 1–6 from 3.330 to 1.820 mg N/L. The published
nondetects at those times have unknown limits and contribute no concentration
errors. The sampled TAN peak stayed 336 hours early and all
three numeric MAEs increased. The held-out score rose from 1.32270 to
1.43418. **The stock rates remain unchanged.**

A second fit on aquaria 1 and 2 varied nitrifier rates jointly with buffered CO₂
exchange. The full 324-point grid reached 0.32478 at a point that failed the
calibration and 41-seed VS08 filters; among the 187 points passing those two
filters, the best score was 0.39198. That point was run once on aquarium 3 and
[rejected](NITROGEN_STARTUP.md#held-out-test): its MAEs are 0.702 / 0.334 / 3.332
and its score 1.36948, above the 1.32198 that stock had then. The errors above describe
the present engine. Aquarium 3 is no longer available as held-out data.

## Original empirical comparison

| Condition and series | Variable | Engine MAE | Pre-M5 MAE | Persistence MAE |
|---|---|---:|---:|---:|
| McKnight aquarium 3, 24 °C, weeks 1–12 | TAN, mg N/L | 0.709 | 0.715 | 0.626 |
| Same aquarium, week 7 only | Nitrite, mg N/L | 0.303 | 0.310 | 0.390 |
| Same aquarium, weeks 1–12 | Nitrate, mg N/L | 3.110 | 3.114 | 3.650 |
| Ortega Fernández goldfish RAS, first 38.5 h of manual experiment observations | DO, mg/L | 2.517 | 2.509 | 2.382 |

Under the specified feed proxy, the engine put the sampled TAN peak two
weeks early. It predicted 0.087 mg N/L nitrite at week 7, the only scored
nitrite observation (0.390 mg N/L). Sampled nitrite peak timing is undefined.
Across weeks 1–6, the engine predicted 0.179 to 3.330 mg N/L nitrite while
the source reported nondetects. The frozen metrics exclude nondetects.
The source provides no numeric detection limit. The week 7 MAE
compares the models at one sample only.
The engine followed the long-term rise in nitrate and overshot the final
observation by 8.351 mg N/L. The RAS proxy settled
near 8 mg/L while measurements ranged from 4.3 to 13.1 mg/L. Neither engine
matched any of the eight scored DO changes in direction at 0.1 mg/L
resolution. Differences between engine versions were small compared with
errors against observations. The unexplained input loads, operating
conditions and measurement uncertainty limit interpretation. These two
fish systems provide no direct estimate of error for shrimp survival,
planted-tank oxygen swings or carbonate dynamics. No parameter was fitted in that comparison.

## Survey

### Freshwater aquarium start-up and nitrification

Michelle M. McKnight, Natasha Szabolcs, Alyssa Graham, and Josh D.
Neufeld (2025). *Microbial community succession of home aquarium biofilters
associated with early establishment of comammox Nitrospira*. ISME
Communications 5(1), ycaf212. [DOI 10.1093/ismeco/ycaf212](https://doi.org/10.1093/ismeco/ycaf212).

- **Imported** Aquarium 3 post-fish and weekly through week 12 from
  CC BY 4.0 Figure 1. TAN, nitrite and nitrate are in µg N/L.
  TAN used a modified ortho-phthalaldehyde assay, and nitrite and nitrate
  used Griess-based methods. Figure 1 shows technical triplicate means and
  standard deviations. The chemistry series was available as a figure.
  Sampling dates come from McKnight's thesis, Table 3.2. Nondetects,
  sample timing assumptions and digitization resolution are listed in
  the [dataset notes](../data/observations/README.md#mcknight-aquarium-3toml).
- Three nominal 20 US gal tanks used municipal freshwater with AquaClear 30
  filters and LED lids. Exact geometry, operating volume and salinity were
  unreported. Aquarium 3 ran near 24 °C with three rummy-nose tetras, three
  red-eyed tetras and one chocolate oranda goldfish, gravel and artificial
  plants. It used tropical color crisps and freeze-dried tubifex. The
  authors report water conditioner and Cycle at setup. Feed mass, dosing
  details, complete water-change history, starting DO, pH and KH are
  unavailable. The post-fish marker measured 48 h after stocking initializes
  the simulation. Figure chemistry and startup timing are relevant to the
  aquarium's nitrogen dynamics. Inputs from fish and microbial community
  succession limit transfer to shrimp aquaria.

### Recirculating aquaculture, dissolved oxygen and pH

Héctor Enrique Ortega Fernández, Jesús Flores Díaz, Pablo A. Alcaraz-Valencia,
and Laura Sanely Gaytán-Lugo (2026). *Multivariate dataset from a low-cost
IoT-instrumented recirculating aquaculture system (RAS) with synchronized
operational logbook (Carassius auratus, 2025)*. Zenodo, record 20277084.
[DOI 10.5281/zenodo.20277084](https://doi.org/10.5281/zenodo.20277084).

- **Imported** all 12 irregular experiment-phase manual DO (mg/L), pH
  and temperature (°C) readings, CC BY 4.0. Manual DO was colorimetric,
  with ±2 min timestamp precision and no concentration accuracy reported.
  Manual pH and temperature are cross-checks with unspecified precision.
  The first experiment row reads 9.2 mg/L DO, pH 7.5 and 27.2 °C.
  The automatic record has roughly 30 s cadence and measures water
  temperature with DS18B20, pH with a filtered analog probe, conductivity
  (µS/cm) with an analog TDS sensor, and relative humidity (%). It has two
  reported firmware reset gaps and no automatic DO. The pH probe has
  documented calibration artifacts. Manual observations do not reach
  the last day of the automatic record.
- One adult goldfish; manual experiment temperatures 27.2–29.9 °C. Actual
  salinity, feed details, tank volume and geometry, recirculation flow,
  alkalinity, other initial chemistry, and water exchange history are
  unavailable. The incident log includes acid/base dispenser activations
  and maintenance with incomplete quantities. Useful for comparing DO
  under a stated well-mixed proxy. Goldfish oxygen demand and the
  recirculation loop have no direct counterpart in the shrimp engine.
  The repository documents an accompanying manuscript in preparation.

Boby Siswanto, Yasi Dani, Doni Morika, and Bubun Mardiyana (2023).
*A simple dataset of water quality on aquaponic fish ponds based on an
internet of things measurement device*. Data in Brief 48, 109248.
[DOI 10.1016/j.dib.2023.109248](https://doi.org/10.1016/j.dib.2023.109248).
Dataset by Boby Siswanto (2023), Mendeley Data v2, CC BY 4.0.
[DOI 10.17632/yd36bx6f8f.2](https://doi.org/10.17632/yd36bx6f8f.2).

- Surveyed only. January–March real-time timestamped pH, temperature (°C)
  and TDS (mg/L), with probe models PH-4502C, DS18B20 and DFROBOT analog
  TDS. Instrument uncertainty and exact nominal interval were unverified.
  Publication describes complete cleaned rows and selection filtering.
  The deposit describes filtered pH 6.5–8.5, TDS ≤500 mg/L, and temperature
  24–27 °C. Starting chemistry, feed and salinity were unspecified.
- Thirty red tilapia in a roughly 700 L freshwater pond (1 × 1 × 0.7 m
  water prism) coupled to a nutrient film system, with no reported water
  changes during measurements. Outdoor conditions and associated plants
  were untracked. Pond TDS and pH give context, but the separate plant
  conveyance and unmeasured inputs leave an ambiguous carbonate balance.
  No comparable paired home-aquarium pH/KH/DIC series with time-resolved
  operating inputs was found.

### Shrimp husbandry and ecotoxicology

Carolina Tropea, Liane Stumpf, and Laura Susana López Greco (2015).
*Effect of Temperature on Biochemical Composition, Growth and Reproduction
of the Ornamental Red Cherry Shrimp Neocaridina heteropoda heteropoda
(Decapoda, Caridea)*. PLOS ONE 10(3), e0119468.
[DOI 10.1371/journal.pone.0119468](https://doi.org/10.1371/journal.pone.0119468).

- Surveyed only, article CC BY. Red cherry shrimp at 24, 28 and 32 °C
  (heater precision ±1 °C), in dechlorinated freshwater with no measured
  salinity reported. Starting stock water pH 7.5 and hardness 80 mg/L as
  CaCO₃. Broodstock tanks contained 8 L (33.5 × 25 × 19 cm); incubation
  tanks 1.8 L (18 × 12.5 × 12 cm), and grow-out tanks used the same small
  geometry with ten hatchlings per brood. Fed commercial tropical fish
  feed daily ad libitum, water fully exchanged weekly during experiments.
- Daily visual hatch checks, 30-day juvenile wet weights and survival
  through 90 days. The methods report 0.1 mg precision for brood females
  and hatchling pooled weights, with growth increment means and standard
  errors plotted. Individual time series, exact feed quantities and
  intervening water chemistry are unavailable. Relevant to shrimp
  husbandry, but its mass and fecundity endpoints need cohort-aware
  comparisons. It is already a reference in the simulator's provenance
  and would require a separate independent evaluation design.

Australian and New Zealand Water Quality Guidelines, Water Quality
Guidelines Improvement Program (2026). *Response to public submissions on
draft default guideline values for ammonia in freshwater*. Government
technical report, February 2026. [Public PDF](https://www.waterquality.gov.au/sites/default/files/documents/ammonia-fresh-dgvs-responses-to-public-comments.pdf).

- Surveyed only. No redistribution license identified in the report.
  Appendix C provides chronic freshwater endpoints in mg N/L, including
  a shrimp survival endpoint over 21 days, normalized to pH 7 and 20 °C.
  It aggregates species- and study-specific endpoints. Original sampling
  intervals, volume, geometry, feed, salinity, methods and uncertainty
  are outside the summary. The reference conditions are normalization
  targets. They do not supply initial tank chemistry. The endpoints
  support ecotoxicology context, with species and exposure extrapolation.
  No corresponding open passive tank time series was found.

## Reproduce

### Reproduce the original empirical comparison

From the repository root, extract the pre-M5 revision into a scratch
directory and add the current evaluation harness there. This compiles
the same mapping and measurements against the historical engine and
presets with that revision's lockfile. Only the harness files are copied.
Use the same platform and Nix toolchain for both runs.

```sh
set -eu
repo=$(pwd)
scratch=$(mktemp -d)
old="$scratch/pre-m5"
mkdir "$old"
revision=$(git rev-parse 8c78f4a5da5b31d9c06201b6f0e698280012e001^{commit})
git archive "$revision" | tar -x -C "$old"
cp crates/tank_harness/src/observations.rs "$old/crates/tank_harness/src/"
cp -R crates/tank_harness/src/bin/tank_observations \
  crates/tank_harness/src/bin/tank_observations.rs "$old/crates/tank_harness/src/bin/"
printf '\npub mod observations;\n' >> "$old/crates/tank_harness/src/lib.rs"
(
  cd "$old"
  nix develop -c cargo run --release --locked -p tank_harness --bin tank_observations -- \
    predict "$repo/data/observations" "$revision"
) > "$scratch/pre-m5.json"
nix develop -c cargo run --release --locked -p tank_harness --bin tank_observations -- \
  report data/observations "$scratch/pre-m5.json" > "$scratch/empirical-comparison.md"
cmp docs/experiments/empirical-comparison.md "$scratch/empirical-comparison.md"
```

`predict` records the supplied full engine commit ID in its JSON. Use the
commit from which the engine was built. `report` checks that ID against the
frozen pre-M5 revision and verifies the sampling grid and channels.

### Reproduce the nitrogen start-up comparison

Use the M6 archive and its own engine, presets and lockfile. Copy the
current observation executable sources into the archive. M6 already
contains the same version 1 loader. Separate target directories keep
the builds independent. The current report command repeats the frozen
grid, selected-pair evaluation and feed sensitivity.

```sh
set -eu
repo=$(pwd)
scratch=$(mktemp -d)
revision=d004592d996a3c277d631bc86aa4dc93f36ccf09
mkdir "$scratch/m6"
git archive "$revision" | tar -x -C "$scratch/m6"
cp -R crates/tank_harness/src/bin/tank_observations \
  crates/tank_harness/src/bin/tank_observations.rs "$scratch/m6/crates/tank_harness/src/bin/"
(
  cd "$scratch/m6"
  CARGO_TARGET_DIR="$scratch/m6-target" nix develop -c cargo run --release --locked \
    -p tank_harness --bin tank_observations -- startup-predict "$repo/data/observations" "$revision"
) > "$scratch/m6.json"
nix develop -c cargo run --release --locked -p tank_harness --bin tank_observations -- \
  startup-report data/observations "$scratch/m6.json" > "$scratch/nitrogen-startup.md"
cmp docs/experiments/nitrogen-startup.md "$scratch/nitrogen-startup.md"
```

For new, passively collected evidence, follow the
[observation protocol](OBSERVATION_PROTOCOL.md).
