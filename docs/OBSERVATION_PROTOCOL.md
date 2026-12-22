# Passive home aquarium observations

Record a tank during routine care for four to twelve weeks. Use one sampling
spot and depth in the mixed water, and record local date, time and UTC
offset. Keep the owner's normal feeding, stocking and maintenance schedule.
Do not deliberately increase waste, stop filtration or aeration, withhold
care or expose animals to harmful conditions. Use published ethical data for
crashes and toxicity.

1. Record the starting setup before the first planned observation. Include
   net water volume and how it was estimated, dimensions, fill and substrate
   depths, lid, filter type and media, flow if known, light and heater
   schedule, aeration, source water, conditioning, water temperature, initial
   chemistry and stocking by species and life stage.
2. At a consistent time each day, preferably before feeding, record water
   temperature, pH and dissolved oxygen (DO) with the lights and pump states.
   If feasible, take a second reading near the end of the lit period on
   the same days each week. Take water samples away from the filter outlet.
   Follow instrument calibration and temperature compensation instructions.
3. At least weekly, during routine testing, record TAN, nitrite, nitrate,
   phosphate, KH and GH. Record the kit or instrument, calibration,
   expiration, detection limit, unit basis and resolution. Where feasible,
   repeat one aliquot to estimate measurement repeatability. Retain both
   readings and describe any averaging used in the import. Leave missed
   observations absent. Use the nondetect marker for results reported
   below detection, with the detection limit when available.
4. Log feeding and maintenance at the time they occur. Record feed type
   and dry mass in grams, water change liters or percent and source-water
   measurements, dose identity and quantity, top-offs, light or pump
   changes and livestock events. Record visible population counts weekly
   using the same time and counting method, with life stages and an estimate
   of visibility. Keep each species and life stage in the husbandry log.
   A population observation in the series is a count with scope recorded in
   the notes. Use `unknown` in the log when details are unavailable.
5. Keep originals with a separate timestamped care and methods log (for
   example CSV columns `time,event,amount,unit,notes`). Before sharing,
   link the measurement series to this log by its absolute start timestamp
   and document the terms for sharing. Include censoring, kit changes,
   rounding and any conversion factors. The measurement loader reads
   the TOML series. The care log supplies inputs for an explicit scenario.

## Observation file

Use one version 1 TOML file per tank series. `minute` is a nonnegative
32-bit integer counting elapsed whole minutes from the first sample, with
zero first and subsequent timestamps strictly increasing. Merge separate
measurements from the same sampling minute into one row. At least one
reading is required in each row. Omit missing individual fields and
use numeric zero for a measured zero. Use `{ nondetect = {} }` for a
nondetect with an unknown limit or `{ nondetect = { limit = 0.01 } }`
for a known limit in the variable's declared unit. Limits must be finite
and within the variable's supported range. Reports display nondetects
as “n.d.” and exclude them from numeric scoring. The loader rejects
unknown fields, incompatible units, missing unit declarations, nonfinite
readings and invalid ranges.

Version 1 permits both numeric readings and nondetect tables. Current
readers accept the original numeric-only version 1 files. Readers from
before nondetect support reject files containing nondetect tables,
including the bundled McKnight series.

```toml
version = 1

[units]
temperature = "deg C"
ph = "pH"
do = "mg/L"
tan = "mg N/L"
nitrite = "mg N/L"
nitrate = "mg N/L"
phosphate = "mg P/L"
kh = "dKH"
gh = "dGH"
population = "count"

[[samples]]
minute = 0
values = { temperature = 24.2, ph = 7.4, do = 7.8, tan = 0.07, nitrite = 0.03, nitrate = 2.1, phosphate = 0.1, kh = 3, gh = 6, population = 12 }

[[samples]]
minute = 1440
values = { temperature = 24.3, ph = 7.4, do = 7.9, tan = { nondetect = {} }, nitrite = { nondetect = { limit = 0.01 } } }
```

Nitrogen species accept `mg N/L` or `ug N/L` per variable. The loader
divides µg N/L readings and detection limits by 1000 for comparison. Use
the manufacturer's stated basis before converting kit values. If a
documented ion-mass reading needs
conversion, multiply by the ratio of elemental to ion molar masses and
retain the original result and factor in the log. TAN includes both
ionized and unionized ammonia. Phosphate uses elemental P. Degrees of KH
and GH correspond to 17.848 mg/L as CaCO₃ per degree. DO concentration uses
mg/L. If an instrument only reports saturation, retain that reading in the
methods log with its environmental context. Temperature accepts 0–50 °C,
pH 0–14, counts nonnegative integers and the other measurements finite
nonnegative values. These are file-admission ranges.

```sh
nix develop -c cargo run --release --locked -p tank_harness --bin tank_observations -- \
  check path/to/observations.toml
```
