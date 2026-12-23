# Realism in M11: buffered CO₂ exchange

The hourly CO₂ step is a capped Euler flux on molecular CO₂. This study
compares it with exchange that resolves carbonate speciation throughout the
hour. The resolved solution is more accurate at every transfer rate, but it
moves a calibration reading from pass to marginal: VS08 week two TAN falls
from 8.999 to 8.089 mg N/L, below the 8.7 pass edge. **The engine therefore
keeps the capped Euler step.** Calibration bands, coefficients and the save
format are unchanged.

## Refined reference

At fixed alkalinity and temperature, for DIC `D` and metabolic source `F`:

```text
dD/dt = kLa (Csat − CO₂(D, Alk)) + F
```

The [reference test](../crates/tank_core/tests/co2_buffered_reference.rs)
integrates this with 128 Runge–Kutta steps per hour and solves the carbonate
equilibrium at every stage. Doubling the steps changes the transfer by less
than 10⁻⁸ mg C/L. Three cases, with and without a metabolic source, are also
checked to 10⁻⁷ mg C/L against quadrature of the separated equation, which uses
no time stepping. Without a source, the unbuffered exponential misses those
values by 8–75%.

The table gives one hour of exchange at 25 °C with no metabolic source, in
mg C/L.

| Water (Alk meq/L, DIC mg C/L) | kLa, 1/h | Capped Euler | Molecular exponential | Buffered reference |
|---|---:|---:|---:|---:|
| Soft, elevated (0.5, 12) | 0.3 | −1.750 | −1.512 | −1.512 |
| | 1 | −5.833 | −3.687 | −3.688 |
| | 5 | −5.833 | −5.794 | −5.807 |
| Hard, elevated (4, 54) | 0.3 | −1.762 | −1.522 | −1.524 |
| | 1 | −5.873 | −3.712 | −3.732 |
| | 5 | −5.873 | −5.833 | −6.332 |
| Soft, depleted (0.5, 5.9) | 0.3 | 0.042 | 0.036 | 0.041 |
| | 1 | 0.140 | 0.089 | 0.121 |
| | 5 | 0.140 | 0.139 | 0.241 |
| Hard, depleted (4, 46.5) | 0.3 | 0.012 | 0.010 | 0.011 |
| | 1 | 0.038 | 0.024 | 0.037 |
| | 5 | 0.038 | 0.038 | 0.155 |

The Euler error has two parts.

- **Degassing is too fast, most of all near 1/h.** The step removes 57–58% too
  much carbon at 1/h and 16% too much at 0.3/h.
- **Uptake at high pH is too slow above 1/h.** Absorbed CO₂ turns into
  bicarbonate and keeps the gradient open. At 5/h the cap admits 58% of the
  reference uptake in soft water and 25% in hard water.

Bicarbonate resupplies little CO₂ while degassing near neutral pH. At fixed
alkalinity, bicarbonate can release CO₂ only by forming carbonate. The
buffered and unbuffered solutions separate as pH rises above 8.

## Trial integrator

The trial replaced the Euler flux with eight Runge–Kutta steps per hour,
with respiration and photosynthesis acting during the exchange. It matched
the reference within 10⁻⁴ relative from 0.1 to 5/h, with no metabolic source and
pH below the pH 9 clamp. Exchange left alkalinity exactly constant. The largest
hourly budget residual in the experiment studies was 5.9 × 10⁻¹² mg.

At the clamp the two use different CO₂ values. The trial takes the pH 9 CO₂
fraction of tracked DIC, as the engine does for exchange. The reference takes
the CO₂ implied by alkalinity. In a scan of one hour, also without a source
(DIC 0.90–1.02 mol per equivalent of alkalinity, 0.1–5/h), the relative
difference reached 3 × 10⁻³ when the hour crossed the clamp and 9 × 10⁻² when it
stayed clamped.

The trial changed 37 of 59 numeric calibration readings and one rating.

| Reading | Capped Euler | Trial | Rating |
|---|---:|---:|---|
| VS01 week 8 pH | 8.192 | 8.129 | pass |
| VS01 week 8 nitrate, mg N/L | 17.573 | 17.559 | pass |
| VS02 pH gap | 1.682 | 1.676 | pass |
| VS07 N₂ export, mg N | 102.751 | 102.753 | pass |
| VS08 week 2 pH | 7.618 | 7.516 | pass |
| **VS08 week 2 TAN, mg N/L** | **8.999** | **8.089** | **pass → marginal** |
| VS08 week 4 TAN, mg N/L | 7.214 | 7.220 | marginal, unchanged |

The scenario summary still reads 6 pass, 2 marginal, 0 fail, because week four
already makes VS08 marginal. Compare the checkpoint fields to see the change.

## Why VS08 moves

VS08 has no aerator, and its CO₂ transfer rate is 0.291/h. Its week two TAN
band is 3–60 mg N/L, so a pass needs at least 8.7.

1. **Euler keeps too little CO₂ in the water.** About 40% of the net carbon
   supply is already in the water when exchange starts. The Euler step removes
   it at the initial rate for the whole hour. At hour 24 molecular
   CO₂ is 0.904 mg C/L with Euler and 0.959 with the trial. A steady balance
   fitted to those two values predicts 1.008 when the whole hour's sources
   act during exchange. That run gives 1.019.
2. **More CO₂ lowers pH and speeds up nitrification.** Mean pH over two weeks
   falls from 8.061 to 8.008. The nitrifier pH factor peaks at 7.5, so growth
   rises about 1.3%. Over the nine e-folds of growth from the trace
   inoculum, ammonia oxidizer biomass ends 10% higher.
3. **Week two falls on the ammonia collapse.** TAN drops from 11.8 to
   2.0 mg N/L between hours 312 and 360. The trial brings the collapse forward
   by 4.4 hours: TAN crosses 8.7 at hour 333.0 instead of 337.4. The peak
   changes only from 12.18 to 11.97 mg N/L.

Euler passes in all 40 additional seeds tested (8.89–9.01) and the trial in
none (7.99–8.10), so the change is systematic.

### Couplings tried

Each row changes only the CO₂ calculation or its coupling. TAN is the VS08
reading at hour 336 for the calibration seed.

| Exchange | TAN, mg N/L | Rating |
|---|---:|---|
| Capped Euler, one step (shipped) | 8.999 | pass |
| Buffered Euler, 2 / 4 / 8 steps | 8.519 / 8.302 / 8.195 | marginal |
| Molecular exponential | 7.886 | marginal |
| Buffered implicit Euler, one step | 7.334 | marginal |
| Buffered reference, exchange before metabolism | 8.065 | marginal |
| Buffered reference, metabolism before exchange | 8.112 | marginal |
| Buffered reference, simultaneous metabolism (trial) | 8.089 | marginal |
| As above, 16 nitrogen steps | 7.934 | marginal |
| As above, all of the hour's carbon sources simultaneous | 7.302 | marginal |

Resolving more of the hour moves TAN further from the pass band. The Euler
rating comes from a first-order error, and no more accurate coupling in the
table keeps it.

**Diagnostic trace only, not evidence.** A probe that updated exchange and pH
after each of 4 / 16 nitrogen steps read 7.579 / 7.268 mg N/L. It did not record
its gas flux in the carbon ledger, so the hourly budget guard rejects it. These
numbers come from its hourly trace. They are not a valid coupling, and no
conclusion here depends on them.

Two ways to restore the rating were rejected.

- **Keep one Euler step at low rates and refine only above a threshold.** This
  passes if the threshold is above 0.291/h. It keeps the 16% error where the
  passive tanks sit, and transfer drops as the rate crosses the threshold.
  Going from one to two steps at 0.3/h lowers the exchanged fraction of a
  molecular surplus from 0.300 to about 0.278.
- **Raise the CO₂ transfer rate.** The trial needs about 9% more, and the fully
  coupled hour about 24%. Hydration in the surface film is a real mechanism
  that raises transfer [1, 2]. The film model with a hydration rate of
  0.037 s⁻¹ and a hydroxylation term `kOH × Kw` of 7.1 × 10⁻¹¹ mol L⁻¹ s⁻¹ [3]
  gives 8–10% here. TAN then reaches 8.691 with the trial and 7.847 with the
  fully coupled hour. Both are marginal, and 1 of 40 additional seeds passes
  with the trial. The film thickness also comes from a heuristic transfer rate.

## High aeration pH and molecular CO₂

The [CO₂ exchange study](experiments/co2-exchange.md) runs a fed nano tank for
three days over five aerator boosts in soft and hard water
([manifest](../experiments/co2-exchange.toml)). The shipped report uses the
current engine and pairs the lowest, highest and final pH with the highest,
lowest and final molecular CO₂. Its hourly CSVs hold both series in the `ph` and
`co2_mg_c_per_l` columns. The tables below compare the hourly values for seed 42
with the trial, as current / trial.

pH:

| Water | Boost, 1/h | Hour 1 | Hour 2 | Hour 6 | Hour 24 | Largest gap, all seeds |
|---|---:|---:|---:|---:|---:|---:|
| `ro_like` | 0.0 | 6.276 / 6.274 | 6.304 / 6.300 | 6.349 / 6.340 | 6.158 / 6.147 | 0.034 |
| | 0.4 | 6.460 / 6.396 | 6.592 / 6.509 | 6.687 / 6.644 | 6.427 / 6.386 | 0.128 |
| | 1.0 | 6.735 / 6.536 | 6.737 / 6.670 | 6.753 / 6.725 | 6.493 / 6.459 | 0.241 |
| `hard_shrimp` | 0.0 | 7.692 / 7.689 | 7.737 / 7.731 | 7.877 / 7.863 | 8.087 / 8.077 | 0.027 |
| | 0.4 | 7.934 / 7.849 | 8.136 / 8.021 | 8.418 / 8.353 | 8.272 / 8.262 | 0.115 |
| | 1.0 | 8.276 / 8.052 | 8.416 / 8.290 | 8.543 / 8.531 | 8.332 / 8.337 | 0.224 |

Molecular CO₂ over the same hours, in mg C/L. Air equilibrium is 0.167 at 25 °C.
Both runs start at 0.568 in `ro_like` and 1.786 in `hard_shrimp`.

| Water | Boost, 1/h | Hour 1 | Hour 2 | Hour 6 | Hour 24 | Largest gap, all seeds |
|---|---:|---:|---:|---:|---:|---:|
| `ro_like` | 0.0 | 0.526 / 0.529 | 0.493 / 0.498 | 0.459 / 0.468 | 1.019 / 1.045 | 0.066 |
| | 0.4 | 0.345 / 0.400 | 0.254 / 0.308 | 0.210 / 0.232 | 0.540 / 0.595 | 0.123 |
| | 1.0 | 0.183 / 0.289 | 0.182 / 0.213 | 0.181 / 0.193 | 0.462 / 0.501 | 0.136 |
| `hard_shrimp` | 0.0 | 1.597 / 1.608 | 1.436 / 1.456 | 1.033 / 1.067 | 0.634 / 0.649 | 0.049 |
| | 0.4 | 0.912 / 1.108 | 0.568 / 0.743 | 0.293 / 0.341 | 0.412 / 0.422 | 0.196 |
| | 1.0 | 0.410 / 0.692 | 0.295 / 0.396 | 0.218 / 0.224 | 0.358 / 0.354 | 0.282 |

With strong aeration the current engine strips CO₂ too fast in the first hours
after a disturbance. Over all ten configurations its pH runs up to 0.27 too
high and its molecular CO₂ up to 0.39 mg C/L too low. The readings mostly
converge within a day.

## What would unblock the change

Adopting the resolved exchange needs one of these decisions, recorded with
`tanksim-sc5l`:

- accept a marginal VS08 week two TAN as the more accurate reading, or
- refit the nitrifier start-up rates together with the exchange, against
  measured cycling data rather than the VS08 band.

## Evidence

1. T. E. Hoover and D. C. Berkshire (1969). Effects of hydration on carbon
   dioxide exchange across an air-water interface. Journal of Geophysical
   Research 74, 456–464.
2. R. Wanninkhof and M. Knox (1996).
   [Chemical enhancement of CO₂ exchange in natural waters](https://doi.org/10.4319/lo.1996.41.4.0689).
   Limnology and Oceanography 41, 689–697.
3. K. S. Johnson (1982). Carbon dioxide hydration and dehydration kinetics in
   seawater. Limnology and Oceanography 27, 849–855.
