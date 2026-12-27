# Realism in M11: buffered CO₂ exchange

The hourly CO₂ step is a capped Euler flux on molecular CO₂. This study
compares it with exchange that resolves carbonate speciation throughout the
hour. The resolved solution is more accurate at every transfer rate, but it
moves a calibration reading from pass to marginal: VS08 week two TAN falls
from 8.999 to 8.089 mg N/L, below the 8.7 pass edge. A
[joint refit](#joint-refit-with-the-start-up-rates) of the nitrifier start-up
rates restores that reading, but the selected refit predicts the held-out
aquarium worse. **The engine therefore keeps the capped Euler step.**
Calibration bands, coefficients and the save format are unchanged.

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

**CO₂ at the pH 9 limit.** The solver stops at pH 9. There it projects the
displayed species from alkalinity, which adds up to more carbon than the water
holds. Gas exchange and producers instead use the pH 9 fraction of tracked DIC,
0.21% at 25 °C, and the reference now does the same. This form is continuous
where the limit starts, falls to zero with the carbon and cannot release carbon
that is not there. The equation is then linear in DIC, so four more cases that
stay at the limit or leave it during the hour are checked to 10⁻⁷ mg C/L
against the exact exponential, continued by the same quadrature. At the limit
the shipped step agrees with the reference within 0.2% up to 1/h.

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
with respiration and photosynthesis acting during the exchange. Exchange left
alkalinity exactly constant. The largest hourly budget residual in the
experiment studies was 5.9 × 10⁻¹² mg.

It matches the reference from 0.1 to 5/h, at the pH 9 limit as well as below it.
In a scan of one hour without a source (DIC 0.90–1.02 mol per equivalent of
alkalinity) the largest relative difference is 7 × 10⁻⁵ when pH stays below 9,
1 × 10⁻⁴ when the hour crosses the limit and 9 × 10⁻¹² when it stays there. The
first version of this study reported 3 × 10⁻³ and 9 × 10⁻² for the last two,
because its reference took the CO₂ implied by alkalinity. The integrator was
not at fault. With a source or sink, over twelve waters, the difference stays
within 2 × 10⁻⁴ of the transfer plus 2 × 10⁻⁵ mg C/L.

The integrator limits the transfer rate to 16/h. Only extreme saves get there.
Without the limit, eight explicit steps overshoot equilibrium.

At the shipped start-up rates the trial changed 37 of 59 numeric calibration
readings and one rating.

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
none (7.99–8.10), so the change is systematic. The
[joint refit](#joint-refit-with-the-start-up-rates) repeats this with another 40
seeds.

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
with the trial, as current / trial. They date from M11. Since [M26](REALISM_M26.md#breathing) the pH at hour 24 is higher,
as shrimp no longer breathe out a day's CO₂ in that hour. Since [M28](REALISM_M28.md#the-air-of-a-room) the air holds 675 ppm
instead of 410, so that its equilibrium is 0.275 mg C/L.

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

## Joint refit with the start-up rates

The trial was run with 324 combinations of nitrifier rates under a
[protocol fixed beforehand](experiments/nitrogen-startup-evaluation.md#2026-12-23-joint-recalibration-protocol).
The [diagnosis](NITROGEN_STARTUP.md#result-rejected-on-the-held-out-aquarium)
has the full result.

- **VS08 can be restored.** 187 combinations keep every calibration rating, and
  week two TAN then passes for the calibration seed and 40 more. The table below
  includes the best scoring one, the leading point.
- **The daily pH swing cannot.** This changed with [M26](REALISM_M26.md): the tank now swings by 1.17 at most, and
  the limit is 1.2 again. Routine care requires it to stay below 1.2.
  In the nano tank stocked on day 60 it reaches 1.215–1.232 in all 324
  combinations. The [review below](#review-of-the-daily-ph-limit) found that
  published pond cycles support 1.5.
- **The held-out aquarium rejects the leading point.** Its score rises from
  1.32199 to 1.36948.

VS08 week two TAN in mg N/L, for calibration seed 7308 and seeds 7309–7348. A
pass needs at least 8.7.

| Exchange and rates | Seed 7308 | Range, 41 seeds | Passes |
|---|---:|---:|---:|
| Capped Euler, shipped rates (shipped engine) | 8.999 | 8.905–9.049 | 41 of 41 |
| Buffered, shipped rates | 8.089 | 7.993–8.147 | 0 of 41 |
| Buffered, leading point | 11.053 | 10.949–11.122 | 41 of 41 |

The leading point has an AOB maximum of 300 mg N/g/h, an AOB yield of
0.00014 g/mg N, an NOB maximum of 70 mg N/g/h, an NOB yield of 0.00015 g/mg N and a
nitrite K of 0.35 mg N/L. Compared with the shipped engine, **buffered exchange at
the leading point changes 39 of 59 calibration values and 0 ratings**. Buffered
exchange at the shipped rates changes 37 values and 1 rating, VS08 week two TAN.

| Stocked nano tank, 180 days | Seed 42 | Seed 7 | Seed 1001 |
|---|---:|---:|---:|
| Largest daily swing, capped Euler | 1.176 | 1.175 | 1.167 |
| Largest daily swing, trial with current rates | 1.227 | 1.217 | 1.216 |
| Lowest pH that day, capped Euler / trial | 7.609 / 7.558 | 7.607 / 7.572 | 7.617 / 7.573 |
| Highest pH that day, capped Euler / trial | 8.784 / 8.786 | 8.782 / 8.790 | 8.784 / 8.790 |
| Days at or above 1.2, trial | 15 | 9 | 11 |

The daytime peak hardly moves. At night the Euler step removes respired CO₂ too
fast, and accurate exchange keeps more of it, so the pH minimum is lower. With 64
exchange steps per hour instead of eight the swing changes by less than 10⁻⁷, so
it is not a step-size error. The first version of this study missed the
conflict because it ran the trial only against the calibration report and the
core tests.

## Review of the daily pH limit

The 1.2 limit was a heuristic set against the capped Euler step. The
[review](experiments/nitrogen-startup-evaluation.md#2026-12-23-daily-ph-limit-amendment)
replaced it, for the refit only, with 1.5: the distance from the dawn pH of
about 7.5 in ordinary ponds to the recommended maximum of 9.0. The leading point
swings by up to 1.226 and passes. The limit was recorded before the held-out run.

The routine-care test keeps 1.2, which the shipped engine meets. If a change of
the exchange step is adopted, 1.5 is the supported value, but **it is a weak
check**. With the leading point, removing gas exchange altogether raises the
largest swing only to 1.334, a quarter of the transfer rate gives 1.213, and
two or four times the background respiration gives at most 1.231. The reference
tests have to catch an exchange error.

## What would unblock the change

The leading point was run once on the held-out aquarium and
[failed on the score](NITROGEN_STARTUP.md#held-out-test). The pH limit is no longer
the obstacle. The decision is recorded with `tanksim-sc5l`:

- **Bring new measurements.** Another refit needs a start-up series that was not
  used here, ideally with measured feed and water changes. Aquarium 3 cannot
  serve again.
- **Adopt the exchange at the shipped rates.** This makes the CO₂ step accurate
  and accepts a marginal VS08 week two TAN (8.089 mg N/L). It also needs the 1.5
  pH limit, since the stocked nano tank then swings by up to 1.227.
- **Keep the capped Euler step** and its documented error.

## Evidence

1. T. E. Hoover and D. C. Berkshire (1969). Effects of hydration on carbon
   dioxide exchange across an air-water interface. Journal of Geophysical
   Research 74, 456–464.
2. R. Wanninkhof and M. Knox (1996).
   [Chemical enhancement of CO₂ exchange in natural waters](https://doi.org/10.4319/lo.1996.41.4.0689).
   Limnology and Oceanography 41, 689–697.
3. K. S. Johnson (1982). Carbon dioxide hydration and dehydration kinetics in
   seawater. Limnology and Oceanography 27, 849–855.
