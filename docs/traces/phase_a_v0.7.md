# v0.7 Phase A regression report

The default calibration suite at `255f6fe` reproduced all 59 observations from
`3fb5a98` exactly on this build. Six scenarios passed and two remained marginal.
No field crossed an envelope. The preset data tree stayed at
`1362cc66adfb24f4413173fe3624477ce23df98c`.

| Seed | Scenario | Observations | Base and candidate | Largest absolute change |
| --- | --- | ---: | --- | ---: |
| 7301 | Fishless cycling | 20 | Marginal | 0 |
| 7302 | Aeration | 6 | Pass | 0 |
| 7303 | Day/night pH swing | 5 | Pass | 0 |
| 7304 | Source water | 3 | Pass | 0 |
| 7305 | Shrimp breeding | 6 | Pass | 0 |
| 7306 | Algae and plants | 3 | Pass | 0 |
| 7307 | Nitrate removal | 4 | Pass | 0 |
| 7308 | Stocking density crash | 12 | Marginal | 0 |

In the cycling scenario, pH reached 8.5 at every checkpoint. Nitrite stayed near
the low end, as did TAN in weeks 2 and 4 and nitrate in week 8. In the stocking
scenario the week 4 count was zero, the lower limit of the 0–5 envelope.

## Reproduce the comparison

These commands reproduce the historical check from checkout `255f6fe` with
its locked Nix environment. The original runs used Rust 1.94.0 on x86_64
Linux. For the maintained checks, see the [validation guide](../validation_scenarios.md).

```sh
nix develop -c cargo test --locked -p tank_harness --test phase_a
nix develop -c cargo run --locked -p tank_harness --bin calibration_report
nix develop -c cargo test --locked -p tank_core --test conservation_guard
nix develop -c cargo test --locked -p tank_api
```

The Phase A gate in `crates/tank_harness/tests/phase_a.rs` at `255f6fe` compares the
[observations and envelopes](../../crates/tank_harness/tests/fixtures/phase_a/calibration_report.json)
and the entire loaded state of a schema 14 save with a saved feed N:C of 0.37.
The tolerance is the larger of 1e-9 times the larger absolute value and 1e-12
in the field's unit. The absolute term allows rounding near zero. Bounds,
counts, other integers, labels, seeds and statuses must match exactly.
The report comparison excludes only generation time, artifact paths and the
derived detail and observation summaries. Current schema 15 replay tests
require identical serialized results on the same build and runtime.

## Accounting checks

Before enabling the oxygen guard, a temporary per-tick `assert_o2_balanced`
check passed all eight validation probes and the calibration suite at 1e-6 mg.
Development builds and the validation suite now check N, C and gross oxygen
flux each tick. Set `TANK_BUDGET_GUARD=1` to opt into tracking for an ordinary
release engine. The ledger stays outside the save format.

Water and substrate phosphorus are visible. Biomass and organic P are
incomplete, so the guard leaves P open. A negative oxygen floor remainder
appears as signed mg in `clamp:do_floor_debt`. At the pH limits only the
hourly chemistry entry reports `carbonate:boundary_alk_residual_meq`,
the implied alkalinity of the resolved species minus tracked alkalinity.
Neither diagnostic contributes a physical transfer.

The [pre-change W0 observations](phase_a_w0_observations.json) preserve an
earlier set of values and classifications.
